use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

const BASE: &str = "payment-request/v1";
pub(super) const EXPIRED: Failure = "The receipt request expired. Reopen the payment details.";

#[derive(Default)]
pub(super) struct Receipts {
    sequence: u64,
    task: Option<(Instant, Step)>,
}

enum Step {
    Generate(String),
    Check { path: String, remaining: u8 },
}

fn segment(value: &Value) -> Option<&str> {
    let text = value.as_str()?;
    (!text.is_empty()
        && text.len() <= 512
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')))
    .then_some(text)
}

fn generation_link<'a>(payment: &'a Value, account: &str) -> Option<&'a str> {
    let id = segment(&payment["id"])?;
    let link = payment["href"].as_str()?;
    let (parent, resource) = link.rsplit_once('/')?;
    if !matches!(
        resource,
        "receipt"
            | "receipts"
            | "proof"
            | "proofs"
            | "justificatif"
            | "justificatifs"
            | "transfer-receipts"
            | "payment-receipts"
            | "pdf"
    ) {
        return None;
    }
    (parent == format!("/accounts/{account}/payments/{id}")
        || parent == format!("/payments/{id}")
        || parent == format!("/payment-requests/{id}"))
    .then_some(link)
}

impl Receipts {
    pub(super) fn clear(&mut self) {
        self.task = None;
    }

    fn keep(&mut self, step: Step) -> u64 {
        self.sequence += 1;
        self.task = Some((Instant::now(), step));
        self.sequence
    }

    fn take(&mut self, token: u64) -> Result<Step> {
        self.task
            .take()
            .filter(|(at, _)| self.sequence == token && at.elapsed() < Duration::from_secs(120))
            .map(|(_, step)| step)
            .ok_or(EXPIRED)
    }

    pub(super) fn offer(&mut self, result: &mut Value, payment: &Value, account: &str) {
        if let Some(link) = generation_link(payment, account) {
            result["receiptReview"] = json!(self.keep(Step::Generate(link.into())));
        }
    }

    pub(super) fn generate(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        review: u64,
    ) -> Result<Value> {
        let Step::Generate(link) = self.take(review)? else {
            return Err(EXPIRED);
        };
        let response = s.send(post(s, key, &format!("{BASE}{link}")))?;
        if !matches!(response.status().as_u16(), 200..=202) {
            return Err(BAD);
        }
        let bytes = read_limited(response, MAX_BODY)?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
        check_result(&value)?;
        let id = segment(&value["id"]).ok_or(BAD)?;
        let ticket = self.keep(Step::Check {
            path: format!("{link}/{id}"),
            remaining: 10,
        });
        Ok(json!({"ticket":ticket}))
    }

    pub(super) fn check(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        ticket: u64,
    ) -> Result<Value> {
        let Step::Check { path, remaining } = self.take(ticket)? else {
            return Err(EXPIRED);
        };
        let status = get(s, key, &format!("{BASE}{path}"))?;
        if !status.is_object()
            || (!status["id"].is_null() && status["id"].as_str() != path.rsplit('/').next())
        {
            return Err(BAD);
        }
        if status["downloadUrl"].is_null() {
            if remaining <= 1 {
                return Err(EXPIRED);
            }
            let ticket = self.keep(Step::Check {
                path,
                remaining: remaining - 1,
            });
            return Ok(json!({"ticket":ticket}));
        }
        let link = status["downloadUrl"].as_str().ok_or(BAD)?;
        if !matches!(
            link.strip_prefix(&path),
            Some("/download" | "/pdf" | "/file" | "/content" | ".pdf")
        ) {
            return Err(BAD);
        }
        let req = s
            .client
            .get(endpoint(&format!("{BASE}{link}")))
            .header("apikey", key);
        let pdf = s.body(req)?;
        if !pdf.starts_with(b"%PDF-") || !pdf.trim_ascii_end().ends_with(b"%%EOF") {
            return Err(BAD);
        }
        Ok(json!({"archive":STANDARD.encode(pdf)}))
    }
}
