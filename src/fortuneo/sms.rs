use super::{
    API, Failure, Field, MAX_DENIAL, Prompt, Result, SITE, Session, check_verification,
    denial_fallback, denial_reason, read_limited,
};
use reqwest::{
    blocking::Response,
    header::{HeaderValue, LOCATION},
};
use serde::Deserialize;
use serde_json::{Value, json};
use zeroize::Zeroizing;

const SMS: &str = "SMS_MFA2";
const DELIVERY: &str = "Could not confirm the SMS request. Stopped without resending.";
const VERIFY: &str = "SMS verification returned an error or unexpected body. No retry.";

#[derive(Deserialize)]
struct Challenge<'a> {
    error_code: &'a str,
    sca_tmp_token: &'a str,
    #[serde(rename = "operationId")]
    operation: &'a str,
    #[serde(borrow)]
    sca_medias: Vec<Medium<'a>>,
}

#[derive(Deserialize)]
struct Medium<'a> {
    type_media: &'a str,
    numero_crypte: Option<&'a str>,
}

fn present(field: &str) -> bool {
    !field.is_empty() && field.bytes().all(|byte| byte.is_ascii_graphic())
}

impl Challenge<'_> {
    fn destination(&self) -> Option<&str> {
        if self.error_code != "SCA_REQUESTED"
            || !present(self.sca_tmp_token)
            || !present(self.operation)
        {
            return None;
        }
        let mut candidates = self.sca_medias.iter().filter(|item| item.type_media == SMS);
        let destination = candidates.next()?.numero_crypte?;
        (candidates.next().is_none() && present(destination)).then_some(destination)
    }
}

fn check_sms_reply(reply: &[u8], failure: Failure) -> Result<()> {
    if !reply.iter().all(u8::is_ascii_whitespace) {
        let value: Value = serde_json::from_slice(reply).map_err(|_| failure)?;
        check_verification(&value)?;
        if !value.is_object()
            || !value["error"].is_null()
            || !value["error_code"].is_null()
            || value["success"] == false
        {
            return Err(failure);
        }
    }
    Ok(())
}

fn missing_callback(reply: &[u8]) -> Failure {
    match reply.iter().find(|c| !c.is_ascii_whitespace()) {
        None => "SMS verification returned an empty body without an authorization callback.",
        Some(b'{') => check_sms_reply(reply, VERIFY)
            .err()
            .unwrap_or("SMS verification returned JSON without an authorization callback."),
        Some(b'<') => denial_reason(
            reply,
            "SMS verification returned markup without an authorization callback.",
        ),
        _ => "SMS verification returned an unknown response without an authorization callback.",
    }
}

impl Session<'_> {
    fn request_sign_in_sms(
        &mut self,
        response: Response,
        key: &HeaderValue,
        prompt: &mut Prompt<'_>,
    ) -> Result<Zeroizing<String>> {
        let fallback = denial_fallback(&response);
        let data = Zeroizing::new(read_limited(response, MAX_DENIAL).map_err(|_| fallback)?);
        let challenge: Challenge<'_> =
            serde_json::from_slice(&data).map_err(|_| denial_reason(&data, fallback))?;
        let destination = challenge
            .destination()
            .ok_or_else(|| denial_reason(&data, fallback))?;
        if !prompt(Field::ConfirmSms)?.eq_ignore_ascii_case("yes") {
            return Err("Cancelled. No SMS requested.");
        }

        let request = self
            .client
            .post(format!("{API}/security/operation/otp"))
            .header("apikey", key)
            .header("Origin", SITE)
            .bearer_auth(challenge.sca_tmp_token)
            .json(&json!({
                "operationId": challenge.operation,
                "valueMedia": destination,
                "typeMedia": SMS,
                "template": "FTOFROTP"
            }));
        eprintln!("Requesting one sign-in SMS.");
        let response = self.send(request)?;
        if !response.status().is_success() {
            return Err(DELIVERY);
        }
        let reply = read_limited(response, MAX_DENIAL)?;
        check_sms_reply(&reply, DELIVERY)?;
        Ok(Zeroizing::new(challenge.operation.to_owned()))
    }

    pub(super) fn verify_sign_in_sms(
        &mut self,
        challenge: Response,
        key: &HeaderValue,
        session_id: &str,
        login: &str,
        prompt: &mut Prompt<'_>,
    ) -> Result<Response> {
        let submit = {
            let operation = self.request_sign_in_sms(challenge, key, prompt)?;
            eprintln!(
                "Only continue if the SMS is for this sign-in. Cancel for any payment, recipient change or unexpected action."
            );
            let code = prompt(Field::SmsCode)?;
            if code.is_empty() || !code.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("Expected a numeric sign-in code. Nothing submitted.");
            }
            self.authorization(session_id).form(&[
                ("access_code", login),
                ("password", code.as_str()),
                ("space", "PART"),
                ("authenticationMethod", SMS),
                ("operationId", operation.as_str()),
            ])
        };
        eprintln!("Verifying the sign-in code once.");
        let mut grant = self.send(submit)?;
        if grant.status().is_success() {
            eprintln!(
                "SMS verification returned HTTP {}.",
                grant.status().as_u16()
            );
            let reply = Zeroizing::new(read_limited(&mut grant, MAX_DENIAL)?);
            if !grant.headers().contains_key(LOCATION) {
                return Err(missing_callback(&reply));
            }
            check_sms_reply(&reply, VERIFY)?;
        }
        Ok(grant)
    }
}
