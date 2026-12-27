use super::*;
use reqwest::header::ORIGIN;
use serde_json::json;
use std::time::Instant;

use super::operations::OUTCOME as UNKNOWN;

struct Phone {
    masked: String,
    encrypted: Zeroizing<String>,
}

enum Step {
    Choose(Vec<Phone>),
    Sent(String),
    Closed,
}

pub(super) struct Challenge {
    review: u64,
    created: Instant,
    step: Step,
}

fn request(
    s: &Session,
    key: &HeaderValue,
    card: bool,
    method: reqwest::Method,
    path: &str,
) -> RequestBuilder {
    if card {
        s.client.request(
            method,
            format!("{SITE}/carte-virtuelle/api/security/operation/otp{path}"),
        )
    } else {
        s.client
            .request(method, format!("{API}/security/operation/otp{path}"))
            .header("apikey", key)
    }
}

impl Challenge {
    pub(super) fn load(
        s: &mut Session,
        key: &HeaderValue,
        card: bool,
        review: u64,
    ) -> Result<Self> {
        let req = request(s, key, card, reqwest::Method::GET, "/contact-information");
        let body = s.json(req).map_err(|_| UNKNOWN)?;
        let mut phones = Vec::new();
        let other = body["telephonesFixes"].as_array().into_iter().flatten();
        for entry in [&body["portable"], &body["portablePro"]]
            .into_iter()
            .chain(other)
        {
            if entry["preferredCommunicationCanal"] != "SMS" {
                continue;
            }
            let masked = label(&entry["numeroMasque"])
                .filter(|v| v.contains(['X', '*', '•']))
                .ok_or(UNKNOWN)?
                .replace(['X', '*'], "•");
            let encrypted = entry["numeroCrypte"]
                .as_str()
                .filter(|v| !v.is_empty() && v.len() <= 4096)
                .ok_or(UNKNOWN)?;
            if phones.iter().any(|phone: &Phone| phone.masked == masked) {
                return Err(UNKNOWN);
            }
            phones.push(Phone {
                masked,
                encrypted: Zeroizing::new(encrypted.to_owned()),
            });
        }
        if phones.is_empty() {
            return Err(UNKNOWN);
        }
        Ok(Self {
            review,
            created: Instant::now(),
            step: Step::Choose(phones),
        })
    }

    pub(super) fn view(&self, summary: &str) -> Option<Value> {
        if self.created.elapsed() >= Duration::from_secs(120) {
            return None;
        }
        let mut reply = json!({"codeReview":self.review,"codeSummary":summary});
        match &self.step {
            Step::Choose(phones) => {
                reply["state"] = json!("choose_code");
                reply["phones"] = json!(phones.iter().map(|p| &p.masked).collect::<Vec<_>>());
            }
            Step::Sent(masked) => {
                reply["state"] = json!("enter_code");
                reply["phone"] = json!(masked);
            }
            Step::Closed => return None,
        }
        Some(reply)
    }

    fn check(&self, review: u64) -> Result<()> {
        if review != self.review || self.created.elapsed() >= Duration::from_secs(120) {
            return Err(UNKNOWN);
        }
        Ok(())
    }

    pub(super) fn send(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        card: bool,
        id: &str,
        review: u64,
        index: usize,
    ) -> Result<()> {
        self.check(review)?;
        let Step::Choose(phones) = &self.step else {
            return Err(UNKNOWN);
        };
        let phone = phones.get(index).ok_or(UNKNOWN)?;
        let masked = phone.masked.clone();
        let req=request(s,key,card,reqwest::Method::POST,"").header(ORIGIN,SITE).json(&json!({
            "typeMedia":"SMS","valueMedia":phone.encrypted.as_str(),"template":"FTOFROTP","operationId":id
        }));
        self.step = Step::Closed;
        let response = s.send(req).map_err(|_| UNKNOWN)?;
        if !matches!(response.status().as_u16(), 200 | 201) {
            return Err(UNKNOWN);
        }
        let data = read_limited(response, MAX_BODY).map_err(|_| UNKNOWN)?;
        let reply: Value = serde_json::from_slice(&data).map_err(|_| UNKNOWN)?;
        check_result(&reply).map_err(|_| UNKNOWN)?;
        if reply.get("operationId").is_some_and(|v| v != id) || reply == false {
            return Err(UNKNOWN);
        }
        self.created = Instant::now();
        self.step = Step::Sent(masked);
        Ok(())
    }

    pub(super) fn authorize(
        &mut self,
        review: u64,
        id: &str,
        code: &str,
        req: RequestBuilder,
    ) -> Result<RequestBuilder> {
        self.check(review)?;
        if !matches!(self.step, Step::Sent(_))
            || code.len() != 6
            || !code.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(UNKNOWN);
        }
        self.step = Step::Closed;
        let mut otp = HeaderValue::from_str(code).map_err(|_| UNKNOWN)?;
        otp.set_sensitive(true);
        Ok(req
            .header(ORIGIN, SITE)
            .header("X-Arkea-OperationId", id)
            .header("X-Arkea-SecuChannel", "SMS")
            .header("X-ARKEA-otp", otp))
    }
}
