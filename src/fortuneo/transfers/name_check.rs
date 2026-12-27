use super::*;
use reqwest::header::ORIGIN;
use serde_json::json;
use std::time::Instant;

const UNKNOWN: ReadError = ReadError::Unavailable(
    "Name change unconfirmed. Check the beneficiary in Fortuneo before trying again.",
);

#[derive(Clone, PartialEq)]
pub(super) struct Identity {
    source: Product,
    target: Product,
    owner: String,
    iban: String,
    bic: String,
}

impl Identity {
    pub(super) fn parse(
        from: &Value,
        to: &Value,
        source: Option<&Product>,
        target: Option<&Product>,
    ) -> Option<Self> {
        let (source, target) = (source?, target?);
        if source.provider != "ACC"
            || target.provider != "BEN"
            || from["type"] != "current-account"
            || to["type"] != "external-account"
            || to["active"] != true
            || from["id"] != source.id
            || to["id"] != target.id
        {
            return None;
        }
        reports::ending(&to["maskedIban"])?;
        Some(Self {
            source: source.clone(),
            target: target.clone(),
            owner: label(&to["ownerName"])?,
            iban: label(&to["maskedIban"])?,
            bic: label(&to["bicCode"])?,
        })
    }

    fn current(&self, reader: &mut WebReader) -> std::result::Result<bool, ReadError> {
        let req = reader
            .session
            .client
            .get(format!(
                "{API}/payment-request/v1/payment-requests/products"
            ))
            .header("apikey", &reader.key)
            .query(&[("limits", false)]);
        let data = reader.session.json(req).map_err(|e| reader.error(e))?;
        let (_, pairs, _) = directory(&data, None).ok_or(STALE)?;
        Ok(pairs
            .iter()
            .flat_map(|p| p.beneficiaries.iter().flatten())
            .any(|identity| identity == self))
    }
}

pub(super) struct Correction {
    at: Instant,
    identity: Identity,
    check: String,
    suggested: String,
}

fn matches_name(check: &Value, owner: &str, status: &str) -> bool {
    let details = &check["nameOrIdentificationMatch"];
    check["activeFeature"] == true
        && check["testedName"] == owner
        && details["matchType"] == "NAME"
        && details["partyNameMatch"] == status
}

impl Correction {
    pub(super) fn offer(identity: &Identity, data: &Value) -> Option<Self> {
        let check = label(&data["id"])?;
        let suggested = label(&data["matchedName"])?;
        if !matches_name(data, &identity.owner, "CMTC")
            || suggested == identity.owner
            || data["matchedName"] != suggested
            || data["id"] != check
            || !check
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return None;
        }
        Some(Self {
            at: Instant::now(),
            identity: identity.clone(),
            check,
            suggested,
        })
    }

    pub(super) fn valid(&self) -> bool {
        self.at.elapsed() < Duration::from_secs(120)
    }

    pub(super) fn summary(&self, review: u64) -> Value {
        json!({"review":review,"previous":self.identity.owner,"suggested":self.suggested,"iban":self.identity.iban})
    }

    pub(super) fn apply(mut self, reader: &mut WebReader) -> std::result::Result<Value, ReadError> {
        if !self.identity.current(reader)? || !self.valid() {
            return Err(STALE);
        }
        let endpoint = format!(
            "{API}/payment-api/v1/beneficiary-check/{}/update-and-refresh",
            self.check
        );
        let req = reader
            .session
            .client
            .post(endpoint)
            .header("apikey", &reader.key)
            .header(ORIGIN, SITE)
            .json(&json!({
                "matchedName": self.suggested,
                "beneficiaryAccountId": self.identity.target.id
            }));
        let result = reader.session.json(req).map_err(|_| UNKNOWN)?;
        self.identity.owner = self.suggested;
        if !matches_name(&result["vopResponse"], &self.identity.owner, "MTCH")
            || !self.identity.current(reader).map_err(|_| UNKNOWN)?
        {
            return Err(UNKNOWN);
        }
        Ok(json!({"result":"Fortuneo confirmed the new beneficiary name."}))
    }
}
