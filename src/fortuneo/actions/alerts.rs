use super::*;

struct Rule {
    kind: &'static str,
    title: &'static str,
    amounts: &'static [i64],
}

const LEVELS: &[i64] = &[0, 50, 100, 150, 200, 500];
const RULES: &[Rule] = &[
    Rule {
        kind: "CARD_TRANSACTION_REJECTED",
        title: "Refus de paiement",
        amounts: &[],
    },
    Rule {
        kind: "CARD_REMOTE",
        title: "Paiements en ligne",
        amounts: LEVELS,
    },
    Rule {
        kind: "CARD_PROXIMITY",
        title: "Paiements en magasin",
        amounts: &[150, 200, 500],
    },
    Rule {
        kind: "CARD_WITHDRAWAL",
        title: "Retraits",
        amounts: LEVELS,
    },
    Rule {
        kind: "CARD_CURRENCY_CHANGE",
        title: "Détails opérations en devises étrangères",
        amounts: LEVELS,
    },
];

pub(super) struct Alert {
    rule: &'static Rule,
    original: Option<Value>,
}

fn identity(item: &Value) -> Result<&str> {
    item["id"]
        .as_str()
        .filter(|v| {
            !v.is_empty()
                && v.len() <= 128
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        })
        .ok_or(BAD)
}

fn channels(item: &Value) -> Result<Vec<&str>> {
    let mut selected = vec![];
    for media in item["media"].as_array().ok_or(BAD)? {
        let kind = media["type"].as_str().ok_or(BAD)?;
        if !matches!(kind, "PUSH" | "MAIL" | "SMS") || selected.contains(&kind) {
            return Err(BAD);
        }
        selected.push(kind);
    }
    selected.sort_unstable();
    Ok(selected)
}

fn amount(item: &Value) -> Result<i64> {
    let value = cents(item["threshold"]["value"].as_str().ok_or(BAD)?).map_err(|_| BAD)?;
    if item["threshold"]["ccy"] != "EUR" || value < 0 || value % 100 != 0 {
        return Err(BAD);
    }
    Ok(value / 100)
}

fn find<'a>(list: &'a [Value], rule: &Rule) -> Result<Option<&'a Value>> {
    let mut found = None;
    for item in list {
        if item["type"] != rule.kind {
            continue;
        }
        let contract = item["cardContractId"]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or(BAD)?;
        match item["status"].as_str() {
            Some("ACTIVATED") if contract == "ALL" => {}
            Some("SUSPENDED" | "DELETED" | "ACTIVATED") => continue,
            _ => return Err(BAD),
        }
        let id = identity(item)?;
        if found.is_some() || list.iter().filter(|a| a["id"] == id).count() != 1 {
            return Err(BAD);
        }
        found = Some(item);
    }
    Ok(found)
}

fn describe(rule: &Rule, body: &Value) -> Result<String> {
    let media = channels(body)?;
    let value = amount(body)?;
    let mut text = if media.is_empty() {
        "Delivery off".to_owned()
    } else {
        media.join(" · ")
    };
    if !rule.amounts.is_empty() {
        text.push_str(&format!(" · Above {value}\u{a0}€"));
    }
    if media.contains(&"SMS")
        && value < 200
        && matches!(
            rule.kind,
            "CARD_REMOTE" | "CARD_PROXIMITY" | "CARD_WITHDRAWAL"
        )
    {
        text.push_str("\nFortuneo charges for SMS below a 200\u{a0}€ threshold.");
    }
    Ok(text)
}

pub(super) fn extend(list: &[Value], rows: &mut Vec<Value>, choices: &mut Vec<Choice>) {
    if list.iter().any(|a| a["type"].as_str().is_none()) {
        return;
    }
    for rule in RULES {
        let row = || -> Result<_> {
            let item = find(list, rule)?;
            let (detail, level, media) = match item {
                Some(item) => (describe(rule, item)?, Some(amount(item)?), channels(item)?),
                None => ("Not set up".to_owned(), None, vec![]),
            };
            let data = json!({"title":rule.title, "edit":"cardAlert","detail":detail,
                "levels":rule.amounts,"level":level,"channels":media,
                "smsPricing":!rule.amounts.is_empty() && rule.kind!="CARD_CURRENCY_CHANGE"});
            Ok((
                data,
                Choice::CardAlert(Alert {
                    rule,
                    original: item.cloned(),
                }),
            ))
        };
        let (data, choice) = row().unwrap_or_else(|_| {
            (
                json!({"title":rule.title,"detail":"Check this alert in Fortuneo."}),
                Choice::Ambiguous,
            )
        });
        rows.push(data);
        choices.push(choice);
    }
}

pub(super) struct Update {
    rule: &'static Rule,
    original: Option<Value>,
    body: Value,
}

impl Alert {
    pub(super) fn review(&self, input: &str) -> Result<(Change, String)> {
        let rule = self.rule;
        let mut body = self.original.clone().unwrap_or_else(|| {
            json!({
                "status":"ACTIVATED","cardContractId":"ALL","type":rule.kind,
                "threshold":{"value":"0.0","ccy":"EUR"},"media":[]
            })
        });
        let before = if self.original.is_some() {
            describe(rule, &body)?
        } else {
            "Not set up".to_owned()
        };
        match input {
            "PUSH" | "MAIL" | "SMS" => {
                let media = body["media"].as_array_mut().ok_or(BAD)?;
                if let Some(i) = media.iter().position(|m| m["type"] == input) {
                    media.remove(i);
                } else {
                    media.push(json!({"type":input}));
                }
            }
            _ => {
                let level = rule
                    .amounts
                    .iter()
                    .find(|v| v.to_string() == input)
                    .ok_or(STALE)?;
                if self.original.is_some() && amount(&body)? == *level {
                    return Err(STALE);
                }
                body["threshold"] = json!({"value":input,"ccy":"EUR"});
            }
        }
        let after = describe(rule, &body)?;
        let summary = format!(
            "{} · All cards\n\nCurrent\n{before}\n\nAfter confirmation\n{after}",
            rule.title
        );
        Ok((
            Change::CardAlert(Update {
                rule,
                original: self.original.clone(),
                body,
            }),
            summary,
        ))
    }
}

impl Update {
    pub(super) fn submit(self, s: &mut Session, key: &HeaderValue) -> Result<&'static str> {
        let fresh = get(s, key, ALERTS)?;
        let list = fresh.as_array().ok_or(BAD)?;
        if list.iter().any(|a| a["type"].as_str().is_none())
            || find(list, self.rule)? != self.original.as_ref()
        {
            return Err(STALE);
        }
        let req = match &self.original {
            None => post(s, key, ALERTS),
            Some(old) => s
                .client
                .patch(endpoint(&format!("{ALERTS}/{}", identity(old)?)))
                .header("apikey", key)
                .header(ORIGIN, SITE),
        };
        let reply = s.json(req.json(&self.body)).map_err(|_| UNKNOWN)?;
        let id = identity(&reply).map_err(|_| UNKNOWN)?;
        if self
            .original
            .as_ref()
            .map_or_else(|| list.iter().any(|a| a["id"] == id), |old| old["id"] != id)
            || reply["type"] != self.rule.kind
            || reply["status"] != "ACTIVATED"
            || reply["cardContractId"] != "ALL"
            || amount(&reply) != amount(&self.body)
            || channels(&reply) != channels(&self.body)
        {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo confirmed the card alert settings.")
    }
}
