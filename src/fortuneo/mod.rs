mod account;
mod auth;
#[cfg(target_os = "linux")]
mod local;
mod sms;

use crate::{
    Failure, cents,
    engine::{Connection, ReadError},
    provider::{Ask, Info, Options, Provider, Question, compare_reads},
};
use reqwest::{
    blocking::{Client, RequestBuilder, Response},
    header::{HeaderValue, REFERER},
    redirect::Policy,
};
use serde_json::Value;
#[cfg(target_os = "linux")]
use std::sync::Arc;
use std::{
    io::Read,
    time::{Duration, Instant, SystemTime},
};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    CustomerId,
    Password,
    ConfirmSms,
    SmsCode,
    Balance,
}

impl Field {
    pub fn question(self) -> Question {
        match self {
            Self::CustomerId => Question::Visible("Fortuneo customer ID (visible): "),
            Self::Password => Question::Hidden("Fortuneo password (hidden): "),
            Self::ConfirmSms => Question::Hidden(
                "Request one Fortuneo sign-in SMS? Type yes to continue (hidden): ",
            ),
            Self::SmsCode => Question::Visible("Sign-in SMS code (visible, Enter cancels): "),
            Self::Balance => Question::Hidden("Expected EUR balance (hidden): "),
        }
    }
}

pub(super) struct Fortuneo<T>(pub(super) T);

impl<T: FnMut(RequestBuilder) -> Result<Response>> Provider for Fortuneo<T> {
    fn info(&self) -> &'static Info {
        &Info {
            id: "fortuneo",
            name: "Fortuneo",
            help: "One EUR current account. Customer ID and SMS code are visible while typing. Password and balance stay hidden. Confirm at most one sign-in SMS. The optional Linux session lasts up to five minutes from sign-in.",
            #[cfg(target_os = "linux")]
            forget: Some(forget),
            #[cfg(not(target_os = "linux"))]
            forget: None,
        }
    }

    fn connect(&mut self, ask: &mut Ask<'_>) -> Result<Connection<'_>> {
        let id = self.info().id;
        let (mut session, key) = open_session(
            client().cookie_store(true),
            &mut self.0,
            false,
            &mut |field| {
                let input = ask(field.question())?;
                if input.is_empty() {
                    return Err("Cancelled.");
                }
                Ok(input)
            },
        )?;
        session.started = Some((Instant::now(), SystemTime::now()));
        Ok(Connection::new(id, move |previous| {
            session
                .account(&key, previous)
                .map_err(|error| match error {
                    EXPIRED | DENIED | CHALLENGE | SCA | SCA_SMS | REDIRECT => {
                        ReadError::SignInRequired
                    }
                    crate::DIFFERENT => ReadError::AccountChanged,
                    _ if session.retain_session => ReadError::Unavailable(error),
                    _ => ReadError::Stopped(error),
                })
        }))
    }

    fn probe(&mut self, options: Options, ask: &mut Ask<'_>) -> Result<usize> {
        let prompt = |field: Field| ask(field.question());
        if options.reuse_session {
            #[cfg(target_os = "linux")]
            return persistent(options.verify_balance, prompt, &mut self.0);
            #[cfg(not(target_os = "linux"))]
            return Err("Saved sessions require Linux.");
        }
        run(options.verify_balance, prompt, &mut self.0)
    }
}

pub fn provider() -> impl Provider {
    Fortuneo(send)
}

pub fn cancellable(cancelled: impl Fn() -> bool) -> impl Provider {
    Fortuneo(move |request| {
        if cancelled() {
            return Err("Sign-in or refresh cancelled.");
        }
        send(request)
    })
}

fn send(request: RequestBuilder) -> Result<Response> {
    request
        .send()
        .map_err(|_| "HTTPS request failed. Check connectivity and TLS. No automatic retry.")
}

type Result<T> = std::result::Result<T, Failure>;
type Prompt<'a> = dyn FnMut(Field) -> Result<Zeroizing<String>> + 'a;

const SITE: &str = "https://mabanque.fortuneo.fr";
const API: &str = "https://api.fortuneo.fr";
const CHALLENGE: &str =
    "Possible additional verification. Hoardling cannot complete it. Check Fortuneo directly.";
const SCA: &str =
    "Fortuneo requires strong customer authentication. Hoardling cannot complete this step.";
const SCA_SMS: &str =
    "Fortuneo offers SMS verification, but this challenge cannot be continued safely.";
const DENIED: &str = "Fortuneo denied the request. No verification step recognized. Check Fortuneo directly before retrying.";
const UNEXPECTED: &str = "Unexpected bank response. No further requests will be made.";
const CONFIG: &str = "The public site configuration is missing or has changed.";
const SESSION_LIMIT: Duration = Duration::from_secs(300);
const EXPIRED: &str = "The local read session expired.";
const REDIRECT: &str = "Unexpected redirect. Session expired or additional sign-in required.";
const MAX_DENIAL: u64 = 64 * 1024;
const MAX_BODY: u64 = 4 * 1024 * 1024;

struct Session<'a> {
    client: Client,
    retain_session: bool,
    started: Option<(Instant, SystemTime)>,
    exchange: &'a mut dyn FnMut(RequestBuilder) -> Result<Response>,
}

fn verification_signal(value: &Value) -> Option<Failure> {
    if value["error_code"] == "SCA_REQUESTED" {
        let sms = value["sca_medias"]
            .as_array()
            .is_some_and(|media| media.iter().any(|entry| entry["type_media"] == "SMS_MFA2"));
        return Some(if sms { SCA_SMS } else { SCA });
    }
    let signal = match &value["challenge"] {
        Value::String(text) => !text.trim().is_empty(),
        Value::Object(object) => !object.is_empty(),
        other => other == true,
    };
    (signal || value["scaRequired"] == true).then_some(CHALLENGE)
}

fn check_verification(value: &Value) -> Result<()> {
    if let Some(reason) = verification_signal(value) {
        return Err(reason);
    }
    if value.get("challenge").is_some() {
        return Err(UNEXPECTED);
    }
    Ok(())
}

fn check_result(value: &Value) -> Result<()> {
    check_verification(value)?;
    if value.get("error").is_some() {
        return Err(DENIED);
    }
    let errors = &value["errors"];
    if !value["error_code"].is_null()
        || (!errors.is_null() && !errors.as_array().is_some_and(Vec::is_empty))
        || value["success"] == false
    {
        return Err("Fortuneo reported an error. No further requests will be made.");
    }
    Ok(())
}

fn read_limited(response: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| UNEXPECTED)?;
    if bytes.len() as u64 > limit {
        return Err("Response too large.");
    }
    Ok(bytes)
}

fn denial(response: Response) -> Failure {
    let fallback = denial_fallback(&response);
    let Ok(data) = read_limited(response, MAX_DENIAL) else {
        return fallback;
    };
    denial_reason(&data, fallback)
}

fn sca_header(response: &Response) -> bool {
    response
        .headers()
        .get("x-arkea-sca")
        .is_some_and(|v| v == "1")
}

fn denial_fallback(response: &Response) -> Failure {
    if sca_header(response) || auth::verification_callback(response) {
        CHALLENGE
    } else {
        DENIED
    }
}

fn denial_reason(data: &[u8], fallback: Failure) -> Failure {
    match data.iter().find(|c| !c.is_ascii_whitespace()) {
        Some(b'{') => serde_json::from_slice(data)
            .ok()
            .as_ref()
            .and_then(verification_signal)
            .unwrap_or(fallback),
        Some(b'<') if account::verification_form(data) => CHALLENGE,
        _ => fallback,
    }
}

impl Session<'_> {
    fn send(&mut self, request: RequestBuilder) -> Result<Response> {
        let response = self.dispatch(request)?;
        Self::classify(response)
    }

    fn dispatch(&mut self, request: RequestBuilder) -> Result<Response> {
        self.retain_session = false;
        if let Some((monotonic, wall)) = self.started
            && (monotonic.elapsed() >= SESSION_LIMIT
                || !wall.elapsed().is_ok_and(|age| age < SESSION_LIMIT))
        {
            return Err(EXPIRED);
        }
        let response = (self.exchange)(request.header(REFERER, format!("{SITE}/")))?;
        self.retain_session = response.status() == 404 && !sca_header(&response);
        if !response.status().is_success() {
            eprintln!("Fortuneo HTTP status {}.", response.status().as_u16());
        }
        Ok(response)
    }

    fn classify(response: Response) -> Result<Response> {
        match response.status().as_u16() {
            401 | 403 => Err(denial(response)),
            _ if sca_header(&response) => Err(CHALLENGE),
            200..=299 | 302 | 303 => Ok(response),
            429 => Err("Fortuneo rate limit reached. Do not retry now."),
            500..=599 => Err("Fortuneo service unavailable."),
            _ => Err(UNEXPECTED),
        }
    }

    fn body(&mut self, request: RequestBuilder) -> Result<Vec<u8>> {
        let response = self.send(request)?;
        if response.status().is_redirection() {
            return Err(REDIRECT);
        }
        if !matches!(response.status().as_u16(), 200 | 204) {
            return Err(UNEXPECTED);
        }
        read_limited(response, MAX_BODY)
    }

    fn json(&mut self, request: RequestBuilder) -> Result<Value> {
        let data = self.body(request)?;
        if data.iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'<') {
            account::page(&data)?;
            return Err("Fortuneo returned a web page where JSON was expected. Stopped.");
        }
        let value: Value =
            serde_json::from_slice(&data).map_err(|_| "Expected a JSON response from Fortuneo.")?;
        check_result(&value)?;
        Ok(value)
    }

    fn configuration(&mut self) -> Result<HeaderValue> {
        let env = self.json(self.client.get(format!("{SITE}/env.json")))?;
        if env["apigeeUrl"].as_str().map(|s| s.trim_end_matches('/')) != Some(API) {
            return Err(CONFIG);
        }
        let value = env["apigeeApiKey"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or(CONFIG)?;
        let mut key = HeaderValue::from_str(value).map_err(|_| CONFIG)?;
        key.set_sensitive(true);
        Ok(key)
    }
}

#[cfg(target_os = "linux")]
fn forget() -> Result<()> {
    local::Vault::open()?.forget()
}

fn client() -> reqwest::blocking::ClientBuilder {
    Client::builder()
        .user_agent(concat!("Hoardling/", env!("CARGO_PKG_VERSION")))
        .no_proxy()
        .https_only(true)
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(25))
}

fn open_session<'a>(
    client: reqwest::blocking::ClientBuilder,
    exchange: &'a mut dyn FnMut(RequestBuilder) -> Result<Response>,
    resumed: bool,
    prompt: &mut Prompt<'_>,
) -> Result<(Session<'a>, HeaderValue)> {
    let mut session = Session {
        client: client.build().map_err(|_| "Cannot initialize HTTPS.")?,
        retain_session: false,
        started: None,
        exchange,
    };
    eprintln!("Checking Fortuneo site configuration.");
    let key = session.configuration()?;
    if resumed {
        eprintln!("Using the local Fortuneo session. No sign-in fallback.");
    } else {
        session.sign_in(&key, prompt)?;
    }
    Ok((session, key))
}

fn run(
    verify: bool,
    mut prompt: impl FnMut(Field) -> Result<Zeroizing<String>>,
    mut exchange: impl FnMut(RequestBuilder) -> Result<Response>,
) -> Result<usize> {
    let (mut session, key) = open_session(
        client().cookie_store(true),
        &mut exchange,
        false,
        &mut prompt,
    )?;
    session.compare_reads(&key, verify, &mut prompt)
}

#[cfg(target_os = "linux")]
fn persistent(
    verify: bool,
    prompt: impl FnMut(Field) -> Result<Zeroizing<String>>,
    exchange: impl FnMut(RequestBuilder) -> Result<Response>,
) -> Result<usize> {
    let vault = local::Vault::open()?;
    let cookies = Arc::new(vault.take()?);
    run_session(verify, prompt, exchange, &vault, cookies)
}

#[cfg(target_os = "linux")]
fn run_session(
    verify: bool,
    mut prompt: impl FnMut(Field) -> Result<Zeroizing<String>>,
    mut exchange: impl FnMut(RequestBuilder) -> Result<Response>,
    vault: &local::Vault,
    cookies: Arc<local::Cookies>,
) -> Result<usize> {
    let (mut session, key) = open_session(
        client().cookie_provider(cookies.clone()),
        &mut exchange,
        cookies.resumed(),
        &mut prompt,
    )?;
    let signed_in = local::now();
    let result = session.compare_reads(&key, verify, &mut prompt);
    if result.is_ok() || session.retain_session {
        vault.save(&cookies, signed_in)?;
    }
    result
}

impl Session<'_> {
    fn compare_reads(
        &mut self,
        key: &HeaderValue,
        verify: bool,
        prompt: &mut Prompt<'_>,
    ) -> Result<usize> {
        eprintln!("Checking the modern account history format.");
        let history = self.history_format()?;
        if history == account::HistoryFormat::Paged {
            eprintln!(
                "Comparing the paged card and ATM view. Other transaction types may be absent."
            );
        }
        compare_reads(
            |previous| {
                if previous.is_some() {
                    eprintln!("Repeating account and history reads in the same session.");
                }
                self.read(key, history, previous)
            },
            || verify.then(|| cents(&prompt(Field::Balance)?)).transpose(),
        )
    }
}

#[cfg(test)]
mod tests;
