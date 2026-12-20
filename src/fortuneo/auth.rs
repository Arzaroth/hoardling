use super::{CHALLENGE, Failure, Field, Prompt, Result, Session, UNEXPECTED};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use reqwest::{
    blocking::{RequestBuilder, Response},
    header::{HeaderValue, LOCATION},
};
use sha2::{Digest, Sha256};
use url::{Url, form_urlencoded};
use zeroize::Zeroizing;

const RETURN: &str = "https://mabanque.fortuneo.fr/mon-espace";
const AUTH: &str = "https://api.fortuneo.fr/oauth-pkce";
const CALLBACK: &str = "Unrecognized sign-in response. No redirect followed.";

fn callback(response: &Response) -> Result<Url> {
    let mut locations = response.headers().get_all(LOCATION).iter();
    let location = locations
        .next()
        .ok_or(CALLBACK)?
        .to_str()
        .map_err(|_| CALLBACK)?;
    if locations.next().is_some() {
        return Err(CALLBACK);
    }
    let url = Url::parse(location).map_err(|_| CALLBACK)?;
    if &url[..url::Position::AfterPath] != RETURN || url.query().is_some() {
        return Err(CALLBACK);
    }
    Ok(url)
}

pub(super) fn verification_callback(response: &Response) -> bool {
    callback(response).is_ok_and(|url| {
        form_urlencoded::parse(url.fragment().unwrap_or_default().as_bytes())
            .any(|(key, _)| matches!(key.as_ref(), "challenge" | "otp"))
    })
}

fn callback_error(value: &str) -> Failure {
    match value {
        "" => "Fortuneo returned an empty error field without an authorization result.",
        "invalid_request" => {
            "Fortuneo reported an invalid authorization request (invalid_request)."
        }
        "access_denied" => {
            "Fortuneo denied authorization (access_denied). Check directly with the bank."
        }
        "session_expired" => "Fortuneo reported an expired sign-in session (session_expired).",
        "password_expired" => {
            "Fortuneo reported an expired password. Check directly with the bank."
        }
        "invalid_grant" => "Fortuneo rejected the authorization grant (invalid_grant).",
        "invalid_client" | "unauthorized_client" => "Fortuneo rejected the authorization client.",
        "invalid_scope" => "Fortuneo rejected the requested scope (invalid_scope).",
        "unsupported_response_type" => "Fortuneo does not support the requested response type.",
        "server_error" | "temporarily_unavailable" => {
            "Fortuneo reported an authorization service error."
        }
        _ => "Fortuneo returned an unrecognized authorization error. Check directly with the bank.",
    }
}

fn fragment(response: &Response, name: &str) -> Result<Zeroizing<String>> {
    let url = callback(response)?;
    let mut result = None;
    let mut error = None;
    for (field, value) in form_urlencoded::parse(url.fragment().unwrap_or_default().as_bytes()) {
        match field.as_ref() {
            "error" => {
                if error.is_some() {
                    return Err("Fortuneo returned multiple authorization error fields.");
                }
                error = Some(value);
            }
            "otp" | "challenge" => return Err(CHALLENGE),
            key if key == name => {
                if result.is_some() {
                    return Err(CALLBACK);
                }
                result = Some(Zeroizing::new(value.into_owned()));
            }
            _ => (),
        }
    }
    match (result.filter(|value| !value.is_empty()), error.as_deref()) {
        (Some(_), Some("")) => Err(
            "Fortuneo returned an authorization result with an empty error field. Result unused.",
        ),
        (Some(_), Some(_)) => {
            Err("Fortuneo returned conflicting authorization and error values. Result unused.")
        }
        (None, Some(value)) => Err(callback_error(value)),
        (Some(value), None) => Ok(value),
        (None, None) => Err(CALLBACK),
    }
}

impl Session<'_> {
    pub(super) fn authorization(&self, session_id: &str) -> RequestBuilder {
        self.client
            .post(format!("{AUTH}/authorization-code"))
            .query(&[("session_id", session_id)])
    }

    pub(super) fn sign_in(&mut self, key: &HeaderValue, prompt: &mut Prompt<'_>) -> Result<()> {
        let client_id = key.to_str().map_err(|_| UNEXPECTED)?;
        let mut bytes = Zeroizing::new([0u8; 64]);
        getrandom::fill(bytes.as_mut()).map_err(|_| "System randomness unavailable.")?;
        let verifier = Zeroizing::new(URL_SAFE_NO_PAD.encode(bytes.as_slice()));
        let challenge = STANDARD.encode(Sha256::digest(verifier.as_bytes()));
        eprintln!("Starting authorization.");
        let start = self.client.get(format!("{AUTH}/authorize")).query(&[
            ("redirect_uri", RETURN),
            ("client_id", client_id),
            ("response_type", "code"),
            ("error_uri", RETURN),
            ("code_challenge_method", "S256"),
            ("code_challenge", &challenge),
        ]);
        let session_id = fragment(&self.send(start)?, "session_id")?;
        let code = {
            let login = prompt(Field::CustomerId)?;
            let submit = {
                let password = prompt(Field::Password)?;
                self.authorization(&session_id).form(&[
                    ("access_code", login.as_str()),
                    ("password", password.as_str()),
                    ("space", "PART"),
                ])
            };
            eprintln!("Submitting one sign-in request.");
            let response = self.dispatch(submit)?;
            let grant = if response.status() == 403 && !response.headers().contains_key(LOCATION) {
                self.verify_sign_in_sms(response, key, &session_id, &login, prompt)?
            } else {
                Self::classify(response)?
            };
            fragment(&grant, "code")?
        };
        eprintln!("Completing authorization.");
        let exchange = self.client.post(format!("{AUTH}/token")).form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("code_verifier", verifier.as_str()),
            ("redirect_uri", RETURN),
            ("client_id", client_id),
            ("rememberMe", "false"),
        ]);
        let token = self.json(exchange)?;
        if token.as_object().is_none_or(|fields| fields.is_empty()) {
            return Err("Fortuneo did not complete the token exchange.");
        }
        match token.get("firstAccess") {
            None => (),
            Some(flag) if flag == true || flag == "true" => {
                return Err(
                    "Fortuneo requires first-time setup. Complete it directly with the bank.",
                );
            }
            Some(flag) if flag == false || flag == "false" => (),
            _ => return Err(UNEXPECTED),
        }
        match token.get("redirection") {
            None | Some(serde_json::Value::Bool(false)) => Ok(()),
            Some(serde_json::Value::Bool(true)) => Err(
                "Fortuneo requested the legacy interface. Stopped without opening the customer portal.",
            ),
            _ => Err(UNEXPECTED),
        }
    }
}
