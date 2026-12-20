use super::{API, Result};
use cookie_store::{Cookie, CookieDomain, CookieStore};
use linux_keyutils::{
    Key, KeyError, KeyPermissionsBuilder, KeyRing, KeyRingIdentifier, Permission,
};
use reqwest::{
    cookie::{CookieStore as Provider, Jar},
    header::HeaderValue,
};
use reqwest_cookie_store::CookieStoreMutex;
use std::{
    os::{
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use url::Url;
use zeroize::Zeroizing;

#[cfg(not(test))]
const NAME: &str = "hoardling.fortuneo.v1";
#[cfg(test)]
const NAME: &str = "hoardling.synthetic.roundtrip.v1";
const LIMIT: u64 = super::SESSION_LIMIT.as_secs();
const STORAGE: &str = "Cannot use the Linux session keyring. No file fallback.";
const INVALID: &str = "Local session expired or invalid. Removed without signing in.";
const BUSY: &str = "Cannot lock the local Fortuneo session. Check for another running probe.";

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default)]
pub(super) struct Cookies {
    fresh: Jar,
    api: CookieStoreMutex,
    deadline: Option<u64>,
}

impl Provider for Cookies {
    fn set_cookies(&self, headers: &mut dyn Iterator<Item = &HeaderValue>, url: &Url) {
        let values = headers.collect::<Vec<_>>();
        if url.origin().ascii_serialization() == API
            && (url.path() == "/oauth-pkce/token"
                || url.path().starts_with("/flag-bff/")
                || url.path().starts_with("/account-items-bff/")
                || url.path().starts_with("/fto-transaction-api/"))
        {
            self.api.set_cookies(&mut values.iter().copied(), url);
        }
        self.fresh.set_cookies(&mut values.into_iter(), url);
    }

    fn cookies(&self, url: &Url) -> Option<HeaderValue> {
        if self.resumed() && url.origin().ascii_serialization() == API {
            self.api.cookies(url)
        } else {
            self.fresh.cookies(url)
        }
    }
}

fn eligible(cookie: &Cookie<'_>) -> bool {
    cookie.secure() == Some(true)
        && cookie.http_only() == Some(true)
        && !cookie.value().is_empty()
        && &*cookie.path == "/"
        && match &cookie.domain {
            CookieDomain::HostOnly(host) => host == "api.fortuneo.fr",
            CookieDomain::Suffix(host) => {
                matches!(host.as_str(), "api.fortuneo.fr" | "fortuneo.fr")
            }
            _ => false,
        }
}

impl Cookies {
    pub(super) fn resumed(&self) -> bool {
        self.deadline.is_some()
    }

    fn decode(bytes: &[u8], now: u64) -> Result<Self> {
        let (deadline, cookies): (u64, Vec<Cookie<'static>>) =
            serde_json::from_slice(bytes).map_err(|_| INVALID)?;
        if deadline <= now
            || deadline - now > LIMIT
            || cookies.is_empty()
            || cookies.iter().any(|c| !eligible(c) || c.is_expired())
        {
            return Err(INVALID);
        }
        let store = CookieStore::from_cookies(cookies.into_iter().map(Result::Ok), false)?;
        Ok(Self {
            api: CookieStoreMutex::new(store),
            deadline: Some(deadline),
            ..Self::default()
        })
    }
}

pub(super) struct Vault {
    ring: KeyRing,
    _lock: UnixDatagram,
}

impl Vault {
    pub(super) fn open() -> Result<Self> {
        Self::lock(KeyRing::from_special_id(KeyRingIdentifier::Session, true).map_err(|_| STORAGE)?)
    }

    fn lock(ring: KeyRing) -> Result<Self> {
        let name = format!("{NAME}.{ring:?}");
        let address = SocketAddr::from_abstract_name(name).map_err(|_| BUSY)?;
        let lock = UnixDatagram::bind_addr(&address).map_err(|_| BUSY)?;
        Ok(Self { ring, _lock: lock })
    }

    fn find(&self) -> Result<Option<Key>> {
        match self.ring.search(NAME) {
            Ok(key) => Ok(Some(key)),
            Err(KeyError::KeyDoesNotExist | KeyError::KeyExpired | KeyError::KeyRevoked) => {
                Ok(None)
            }
            Err(_) => Err(STORAGE),
        }
    }

    pub(super) fn forget(&self) -> Result<()> {
        if let Some(key) = self.find()? {
            key.invalidate().map_err(|_| STORAGE)?;
        }
        Ok(())
    }

    pub(super) fn take(&self) -> Result<Cookies> {
        let Some(key) = self.find()? else {
            return Ok(Cookies::default());
        };
        let bytes = key.read_to_vec().map(Zeroizing::new);
        key.invalidate().map_err(|_| STORAGE)?;
        Cookies::decode(&bytes.map_err(|_| STORAGE)?, now())
    }

    pub(super) fn save(&self, jar: &Cookies, signed_in: u64) -> Result<()> {
        let store = jar.api.lock().map_err(|_| STORAGE)?;
        let cookies = store
            .iter_unexpired()
            .filter(|c| eligible(c))
            .collect::<Vec<_>>();
        let deadline = jar.deadline.unwrap_or(signed_in + LIMIT);
        let ttl = deadline.saturating_sub(now());
        if cookies.is_empty() || ttl == 0 {
            eprintln!("No eligible session cookies remain. Nothing saved.");
            return Ok(());
        }
        let bytes = Zeroizing::new(serde_json::to_vec(&(deadline, cookies)).map_err(|_| STORAGE)?);
        let key = self.ring.add_key(NAME, b"-").map_err(|_| STORAGE)?;
        let perms = KeyPermissionsBuilder::builder()
            .posessor(Permission::ALL & !Permission::LINK)
            .build();
        if key
            .set_perms(perms)
            .and_then(|_| key.update(&bytes))
            .and_then(|_| key.set_timeout(ttl as usize))
            .is_err()
        {
            let _ = key.invalidate();
            return Err(STORAGE);
        }
        eprintln!("Local session saved for up to {ttl} seconds. Fortuneo may expire it sooner.");
        Ok(())
    }
}
#[cfg(test)]
impl Vault {
    pub(super) fn isolated() -> Self {
        Self::lock(KeyRing::from_special_id(KeyRingIdentifier::Thread, true).unwrap()).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(jar: &Cookies, origin: &str, path: &str, raw: &str) {
        let url = Url::parse(&format!("{origin}{path}")).unwrap();
        jar.set_cookies(
            &mut [&HeaderValue::from_str(raw).unwrap()].into_iter(),
            &url,
        );
    }

    const TOKEN: &str = "/oauth-pkce/token";
    const READ: &str = "/account-items-bff/graphql";
    const COOKIE: &str = "test=synthetic; Secure; HttpOnly; Path=/";

    #[test]
    fn only_eligible_cookies_reach_the_api_after_restore() {
        let vault = Vault::isolated();
        assert!(matches!(Vault::lock(vault.ring), Err(BUSY)));
        let jar = vault.take().unwrap();
        assert!(!jar.resumed());
        set(
            &jar,
            API,
            "/oauth-pkce/authorize",
            "before=ignored; Secure; HttpOnly; Path=/",
        );
        set(
            &jar,
            API,
            "/security/operation/otp",
            "otp=ignored; Secure; HttpOnly; Path=/",
        );
        set(
            &jar,
            super::super::SITE,
            TOKEN,
            "site=ignored; Secure; HttpOnly; Path=/; Domain=fortuneo.fr",
        );
        for raw in [
            "plain=ignored; HttpOnly; Path=/",
            "script=ignored; Secure; Path=/",
            "scoped=ignored; Secure; HttpOnly; Path=/account-items-bff",
            "empty=; Secure; HttpOnly; Path=/",
            "old=ignored; Secure; HttpOnly; Path=/; Max-Age=0",
        ] {
            set(&jar, API, TOKEN, raw);
        }
        let url = Url::parse(&format!("{API}{READ}")).unwrap();
        assert!(jar.cookies(&url).is_some());
        vault.save(&jar, now()).unwrap();
        assert!(vault.find().unwrap().is_none());
        set(&jar, API, TOKEN, COOKIE);
        vault.save(&jar, now() - LIMIT).unwrap();
        assert!(vault.find().unwrap().is_none());
        let signed_in = now() - 70;
        vault.save(&jar, signed_in).unwrap();
        let jar = vault.take().unwrap();
        assert!(jar.resumed());
        assert_eq!(jar.deadline, Some(signed_in + LIMIT));
        assert_eq!(jar.cookies(&url).unwrap(), "test=synthetic");
        assert!(
            jar.cookies(&Url::parse(super::super::SITE).unwrap())
                .is_none()
        );
        set(
            &jar,
            API,
            READ,
            "test=rotated; Secure; HttpOnly; Path=/; Max-Age=30",
        );
        vault.save(&jar, now()).unwrap();
        let jar = vault.take().unwrap();
        assert_eq!(jar.deadline, Some(signed_in + LIMIT));
        assert_eq!(jar.cookies(&url).unwrap(), "test=rotated");
        set(
            &jar,
            API,
            READ,
            "test=; Secure; HttpOnly; Path=/; Max-Age=0",
        );
        vault.save(&jar, now()).unwrap();
        assert!(vault.find().unwrap().is_none());
    }

    #[test]
    fn invalid_expired_and_forgotten_entries_cannot_resume() {
        let vault = Vault::isolated();
        let jar = Cookies::default();
        set(&jar, API, TOKEN, &format!("{COOKIE}; Domain=fortuneo.fr"));
        vault.save(&jar, now()).unwrap();
        let key = vault.find().unwrap().unwrap();
        let data = key.read_to_vec().unwrap();
        assert!(Cookies::decode(&data, now() + LIMIT).is_err());
        assert!(Cookies::decode(&data, now() - LIMIT).is_err());
        assert!(Cookies::decode(&data, now()).unwrap().resumed());
        vault.forget().unwrap();
        vault.forget().unwrap();
        assert!(!vault.take().unwrap().resumed());
        vault.ring.add_key(NAME, b"broken").unwrap();
        assert!(matches!(vault.take(), Err(INVALID)));
        assert!(vault.find().unwrap().is_none());
    }
}
