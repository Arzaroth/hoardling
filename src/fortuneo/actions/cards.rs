use super::*;
use std::collections::HashSet;

const VIRTUAL: &str =
    "https://mabanque.fortuneo.fr/carte-virtuelle/api/virtual-card-api/v1/virtual-cards";

fn identifier(value: &Value) -> Result<String> {
    label(value)
        .filter(|v| {
            v.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        })
        .ok_or(BAD)
}

fn amount(value: &Value) -> Result<i64> {
    if value["currency"] != "EUR" {
        return Err(BAD);
    }
    let n = &value["value"];
    cents(n.as_str().unwrap_or(&n.to_string())).map_err(|_| BAD)
}

#[derive(Clone, PartialEq)]
pub(super) struct Existing {
    contract: String,
    id: String,
    suffix: String,
    created: String,
    expires: String,
    limit: i64,
    remaining: i64,
}

fn list(s: &mut Session, contract: &str) -> Result<Vec<Existing>> {
    let Some(data) = s.virtual_list(
        s.client
            .get(format!("{}/{contract}/virtual-cards", reports::VIRTUAL)),
    )?
    else {
        return Ok(Vec::new());
    };
    let items = data["activeCardsList"].as_array().ok_or(BAD)?;
    if data["activeCardsCount"] != items.len() {
        return Err(BAD);
    }
    let mut ids = HashSet::new();
    items
        .iter()
        .map(|row| {
            let id = identifier(&row["id"])?;
            if row["virtual"] != true || !ids.insert(id.clone()) {
                return Err(BAD);
            }
            Ok(Existing {
                contract: contract.into(),
                id,
                suffix: reports::virtual_ending(&row["maskedPan"]).ok_or(BAD)?,
                created: label(&row["creationDate"]).ok_or(BAD)?,
                expires: label(&row["expiryDate"]).ok_or(BAD)?,
                limit: amount(&row["maxAmount"])?,
                remaining: amount(&row["availableAmount"])?,
            })
        })
        .collect()
}

pub(super) fn open(s: &mut Session, choices: &mut Vec<Choice>) -> Result<Vec<Value>> {
    let data = s.json(s.client.get(reports::VIRTUAL))?;
    let sources = data.as_array().ok_or(BAD)?;
    if sources.len() > 32 {
        return Err(BAD);
    }
    let mut contracts = HashSet::new();
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for source in sources {
        let contract = identifier(&source["contractId"])?;
        if !contracts.insert(contract.clone()) {
            continue;
        }
        for card in list(s, &contract)? {
            if !seen.insert(card.summary()) {
                return Err(BAD);
            }
            rows.push(json!({"title":format!("Virtual card · •••• {}",card.suffix),"detail":card.description(),"edit":"virtual"}));
            choices.push(Choice::Virtual(card));
        }
    }
    Ok(rows)
}

impl Existing {
    fn description(&self) -> String {
        format!(
            "{} available of {}\nCreated {} · Expires {}",
            display::euros(self.remaining),
            display::euros(self.limit),
            display::bank_date(&self.created),
            display::bank_date(&self.expires)
        )
    }
    fn summary(&self) -> String {
        format!(
            "Virtual card · •••• {}\n{}",
            self.suffix,
            self.description()
        )
    }

    fn details(&self, s: &mut Session) -> Result<Value> {
        let data = s.json(s.client.get(format!("{VIRTUAL}/{}", self.id)))?;
        if data["id"] != self.id || data["active"] != true {
            return Err(STALE);
        }
        let details =
            transfers::virtual_details(&data, &self.contract, self.limit).map_err(|_| BAD)?;
        if reports::ending(&details["number"]).as_ref() != Some(&self.suffix)
            || details["expiry"] != self.expires
        {
            return Err(STALE);
        }
        Ok(details)
    }

    pub(super) fn view(&self, s: &mut Session, reveal: bool) -> Result<Value> {
        if reveal {
            return self.details(s);
        }
        purchases(s, &self.id)
    }

    pub(super) fn review(&self) -> (Change, String) {
        (
            Change::Delete(self.clone()),
            format!(
                "{}\n\nWait until all purchases have been debited. Deleting this virtual card is permanent.",
                self.summary()
            ),
        )
    }

    pub(super) fn delete(self, s: &mut Session) -> Result<&'static str> {
        if !list(s, &self.contract)?.contains(&self) {
            return Err(STALE);
        }
        self.details(s)?;
        let request = s
            .client
            .delete(format!("{VIRTUAL}/{}", self.id))
            .header(ORIGIN, SITE);
        let response = s.send(request).map_err(|_| UNKNOWN)?;
        if !matches!(response.status().as_u16(), 200 | 204) {
            return Err(UNKNOWN);
        }
        let body = read_limited(response, MAX_BODY).map_err(|_| UNKNOWN)?;
        if !body.is_empty() {
            let reply: Value = serde_json::from_slice(&body).map_err(|_| UNKNOWN)?;
            check_result(&reply).map_err(|_| UNKNOWN)?;
        }
        if list(s, &self.contract)
            .map_err(|_| UNKNOWN)?
            .iter()
            .any(|entry| entry.id == self.id)
        {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo removed the virtual card from the active list.")
    }
}

pub(super) fn purchases(s: &mut Session, id: &str) -> Result<Value> {
    let request = s.client.get(format!("{VIRTUAL}/{id}/transactions"));
    let Some(data) = s.virtual_list(request)? else {
        return Ok(json!({"rows":[]}));
    };
    let mut rows = Vec::new();
    let mut total = 0_i64;
    let mut initial = None;
    for row in data.as_array().ok_or(BAD)? {
        if row["card"]["contractId"] != id {
            return Err(BAD);
        }
        let minor = amount(&row["transaction"]["amount"])?;
        total = total.checked_add(minor).ok_or(BAD)?;
        let limit = &row["card"]["maxAvailableAmount"];
        if !limit.is_null() {
            let value = amount(limit)?;
            if value < 0 || initial.is_some_and(|v| v != value) {
                return Err(BAD);
            }
            initial = Some(value);
        }
        let day = label(&row["transaction"]["date"]).ok_or(BAD)?;
        rows.push(json!({"title":label(&row["merchant"]["name"]).ok_or(BAD)?,"detail":format!("{} · {}",display::bank_date(&day),display::euros(minor))}));
    }
    let mut result = json!({"rows":rows});
    if let Some(limit) = initial {
        let remaining = limit.checked_sub(total).ok_or(BAD)?.max(0);
        result["totals"] = json!({"initial":limit,"purchases":total,"remaining":remaining});
    }
    Ok(result)
}
