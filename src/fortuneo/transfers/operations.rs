use super::*;
use crate::engine::Action;
use reqwest::header::ORIGIN;
use serde_json::json;
use std::time::Instant;

const PAY: &str = "payment-request/v1/payment-requests";
const UNAVAILABLE_ACTION: Failure =
    "Fortuneo could not verify these details. Reload and check the selection.";
const OUTCOME: Failure =
    "Outcome unknown. Check the original operation in Fortuneo before starting another.";
const PENDING: Failure = "Check your last operation in Approval status first.";
const EXPIRED: Failure = "Review expired. Check the details again.";

#[derive(Default)]
pub(super) struct Operations {
    version: u64,
    sources: Vec<Card>,
    draft: Option<(Instant, Draft)>,
    pending: Option<Pending>,
}

#[derive(PartialEq, Clone)]
struct Card {
    contract: String,
    description: String,
}

enum Draft {
    Transfer { body: Value, pair: Box<Pair> },
    Virtual { card: Card, minor: i64, months: u8 },
}

struct Pending {
    id: String,
    issued: Option<(String, i64)>,
    validated: bool,
}

#[derive(PartialEq)]
struct Pair {
    source: Product,
    target: Product,
    debit: String,
    recipient: String,
    owner: String,
    iban: String,
}

impl Operations {
    pub(super) fn discard(&mut self) {
        self.draft = None;
        self.sources.clear();
    }
    fn review(&mut self, draft: Draft, summary: String) -> Value {
        self.version += 1;
        self.draft = Some((Instant::now(), draft));
        json!({"summary":summary,"review":self.version})
    }
}

fn required(v: &Value) -> Result<String> {
    label(v).ok_or(UNAVAILABLE_ACTION)
}
fn segment(v: &Value) -> Result<String> {
    required(v).and_then(|id| {
        if id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            Ok(id)
        } else {
            Err(OUTCOME)
        }
    })
}
fn euros(minor: i64) -> String {
    format!("{}.{:02}", minor / 100, minor % 100)
}
fn amount(minor: i64) -> Result<Value> {
    if !(1..=999_999_999_999).contains(&minor) {
        return Err(UNAVAILABLE_ACTION);
    }
    let value: Value = serde_json::from_str(&euros(minor)).map_err(|_| UNAVAILABLE_ACTION)?;
    if cents(&value.to_string()) != Ok(minor) {
        return Err(UNAVAILABLE_ACTION);
    }
    Ok(json!({"currency":"EUR","value":value}))
}

impl WebReader<'_> {
    pub(super) fn operation(&mut self, action: Action) -> std::result::Result<Value, ReadError> {
        use Action::*;
        let ops = &mut self.operations;
        if ops.pending.is_some() && !matches!(action, Approval | Reveal | Reconciled | Discard) {
            return Err(ReadError::Unavailable(PENDING));
        }
        let result = match action {
            PrepareTransfer {
                version,
                source,
                target,
                minor,
                reference,
            } => {
                ops.discard();
                self.prepare_transfer(version, source, target, minor, reference)
            }
            CardSources => {
                ops.discard();
                ops.version += 1;
                self.cards().map(|cards| {
                    self.operations.sources = cards;
                    let choices: Vec<_> = self
                        .operations
                        .sources
                        .iter()
                        .map(|c| &c.description)
                        .collect();
                    json!({"version":self.operations.version,"cards":choices})
                })
            }
            PrepareCard {
                version,
                index,
                minor,
                months,
            } => {
                ops.draft = None;
                let card = ops
                    .sources
                    .get(index)
                    .filter(|_| {
                        ops.version == version
                            && (100..=9_999_999).contains(&minor)
                            && (1..=24).contains(&months)
                    })
                    .cloned()
                    .ok_or(ReadError::Unavailable(EXPIRED))?;
                let summary = format!(
                    "Virtual card\n{}\n{} EUR · {months} month(s)",
                    card.description,
                    euros(minor)
                );
                Ok(ops.review(
                    Draft::Virtual {
                        card,
                        minor,
                        months,
                    },
                    summary,
                ))
            }
            Submit { review } => {
                let draft = ops
                    .draft
                    .take()
                    .filter(|(at, _)| {
                        ops.version == review && at.elapsed() < Duration::from_secs(120)
                    })
                    .ok_or(ReadError::Unavailable(EXPIRED))?
                    .1;
                ops.discard();
                self.submit(draft)
            }
            Approval => self.approval(),
            Reveal => self.reveal(),
            Reconciled | Discard => {
                ops.discard();
                if matches!(action, Reconciled) {
                    ops.pending = None;
                }
                Ok(json!({}))
            }
            _ => Err(UNAVAILABLE_ACTION),
        };
        result.map_err(|e| match e {
            OUTCOME | EXPIRED | UNAVAILABLE_ACTION => ReadError::Unavailable(e),
            _ => self.error(e),
        })
    }

    fn cards(&mut self) -> Result<Vec<Card>> {
        let data = self
            .session
            .json(self.session.client.get(reports::VIRTUAL))?;
        let mut cards = Vec::new();
        for row in data.as_array().ok_or(UNAVAILABLE_ACTION)? {
            if row["state"] != "ACTIVATED" || row["cardDetailedStatus"] != "ACTIVE" {
                continue;
            }
            let suffix = reports::ending(&row["cardNumber"]).ok_or(UNAVAILABLE_ACTION)?;
            let card = Card {
                contract: segment(&row["contractId"])?,
                description: format!("{} · •••• {suffix}", required(&row["description"]["name"])?),
            };
            if cards
                .iter()
                .any(|c: &Card| c.contract == card.contract || c.description == card.description)
            {
                return Err(UNAVAILABLE_ACTION);
            }
            cards.push(card);
        }
        Ok(cards)
    }

    fn pair(&mut self, source: Product, target: Product, minor: i64) -> Result<Pair> {
        let req = self
            .session
            .client
            .get(format!("{API}/{PAY}/products"))
            .header("apikey", &self.key)
            .query(&[
                ("limits", "true"),
                ("src-product-id", &source.id),
                ("tgt-product-id", &target.id),
                ("tgt-provider", &target.provider),
                ("src-provider", &source.provider),
            ]);
        let data = self.session.json(req)?;
        let [from] = data.as_array().ok_or(UNAVAILABLE_ACTION)?.as_slice() else {
            return Err(UNAVAILABLE_ACTION);
        };
        let [to] = from["targetProductLimits"]
            .as_array()
            .ok_or(UNAVAILABLE_ACTION)?
            .as_slice()
        else {
            return Err(UNAVAILABLE_ACTION);
        };
        if product(from).as_ref() != Some(&source)
            || product(to).as_ref() != Some(&target)
            || from["type"] != "current-account"
            || to["type"] != "external-account"
            || source.provider != "ACC"
            || target.provider != "BEN"
            || to["active"] != true
            || from["balance"]["currency"] != "EUR"
            || !bound(&from["balance"])
                .flatten()
                .is_some_and(|balance| balance >= minor)
            || !limits(to).is_some_and(|list| {
                list.iter().any(|v| {
                    v.kind == "standard"
                        && !v.inactive
                        && v.minimum.is_none_or(|n| minor >= n)
                        && v.maximum.is_some_and(|n| minor <= n)
                })
            })
            || !to["alertMessages"].as_array().is_some_and(|a| {
                a.iter()
                    .all(|v| v["type"] == "STATIC" && v["key"] == "BENEFICIARY_IBAN")
            })
        {
            return Err(UNAVAILABLE_ACTION);
        }
        let iban = required(&to["maskedIban"])?;
        reports::ending(&to["maskedIban"]).ok_or(UNAVAILABLE_ACTION)?;
        Ok(Pair {
            source,
            target,
            debit: required(&from["label"])?,
            recipient: required(&to["label"])?,
            owner: required(&to["ownerName"])?,
            iban,
        })
    }

    fn prepare_transfer(
        &mut self,
        version: u64,
        from: usize,
        to: usize,
        minor: i64,
        reference: String,
    ) -> Result<Value> {
        let value = amount(minor)?;
        if reference.trim() != reference
            || reference.is_empty()
            || reference.len() > 35
            || !reference
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" -.,'()+".contains(&c))
        {
            return Err(UNAVAILABLE_ACTION);
        }
        let row = self
            .directory
            .get(from)
            .filter(|_| self.version == version)
            .ok_or(EXPIRED)?;
        let source = row.source.clone().ok_or(EXPIRED)?;
        let target = row.targets.get(to).cloned().flatten().ok_or(EXPIRED)?;
        let pair = self.pair(source, target, minor)?;
        let req=self.session.client.post(format!("{API}/payment-api/v1/beneficiary-check")).header("apikey",&self.key).header(ORIGIN,SITE).json(&json!({
            "debitedAccountId":pair.source.id,"beneficiaryAccountId":pair.target.id,"async":false,"regulatory":true
        }));
        let check = self.session.json(req)?;
        if check["activeFeature"] != true
            || check["testedName"] != pair.owner
            || check["nameOrIdentificationMatch"]["matchType"] != "NAME"
            || check["nameOrIdentificationMatch"]["partyNameMatch"] != "MTCH"
        {
            return Err(UNAVAILABLE_ACTION);
        }
        let summary = format!(
            "Standard transfer · {} EUR\n\nFrom {}\nTo {}\n{}\n{}\n{}\n\nReference: {reference}",
            euros(minor),
            pair.debit,
            pair.recipient,
            pair.owner,
            pair.iban,
            required(&check["title"])?
        );
        let body = json!({"paymentMean":"CREDIT_ACCOUNT","fastExecution":false,"duplicateForcing":false,
            "sourceProduct":{"id":pair.source.id,"provider":pair.source.provider},
            "targetProduct":{"id":pair.target.id,"provider":pair.target.provider},
            "paymentValue":{"amount":value},"remittanceInformation":reference,"endUsage":""});
        Ok(self.operations.review(
            Draft::Transfer {
                body,
                pair: Box::new(pair),
            },
            summary,
        ))
    }

    fn created(&mut self, req: RequestBuilder) -> Result<Value> {
        let response = self.session.send(req).map_err(|_| OUTCOME)?;
        if response.status() != 201 {
            return Err(OUTCOME);
        }
        let data = read_limited(response, MAX_BODY).map_err(|_| OUTCOME)?;
        let value: Value = serde_json::from_slice(&data).map_err(|_| OUTCOME)?;
        check_result(&value).map_err(|_| OUTCOME)?;
        Ok(value)
    }

    fn submit(&mut self, draft: Draft) -> Result<Value> {
        let (challenge, issued) = match draft {
            Draft::Transfer { body, pair } => {
                let minor = bound(&body["paymentValue"]["amount"])
                    .flatten()
                    .ok_or(EXPIRED)?;
                if self.pair(pair.source.clone(), pair.target.clone(), minor)? != *pair {
                    return Err(EXPIRED);
                }
                let req = self
                    .session
                    .client
                    .post(format!("{API}/{PAY}"))
                    .header("apikey", &self.key)
                    .header(ORIGIN, SITE)
                    .json(&body);
                let created = self.created(req)?;
                let id = segment(&created["id"]).map_err(|_| OUTCOME)?;
                if created["status"] != "CREATED"
                    || created["paymentValue"]["valueType"] != "FIX AMOUNT"
                    || created["paymentValue"]["amount"]["currency"] != "EUR"
                    || bound(&created["paymentValue"]["amount"]).flatten() != Some(minor)
                    || ["sourceProduct", "targetProduct"]
                        .iter()
                        .any(|k| product(&created[*k]) != product(&body[*k]))
                    || [
                        "paymentMean",
                        "remittanceInformation",
                        "fastExecution",
                        "duplicateForcing",
                    ]
                    .iter()
                    .any(|k| created[*k] != body[*k])
                {
                    return Err(OUTCOME);
                }
                let req = self
                    .session
                    .client
                    .post(format!("{API}/{PAY}/sensitive-operation/{id}/state"))
                    .header("apikey", &self.key)
                    .header(ORIGIN, SITE)
                    .json(&json!({"type":"SUBMITTED"}));
                (self.session.json(req).map_err(|_| OUTCOME)?, None)
            }
            Draft::Virtual {
                card,
                minor,
                months,
            } => {
                if !self.cards()?.contains(&card) {
                    return Err(EXPIRED);
                }
                let req = self
                    .session
                    .client
                    .post(format!(
                        "{}/{}/virtual-cards/init",
                        reports::VIRTUAL,
                        card.contract
                    ))
                    .header(ORIGIN, SITE)
                    .json(&json!({"maxAmount":amount(minor)?,"validitySpan":months}));
                (self.created(req)?, Some((card.contract, minor)))
            }
        };
        let id = segment(&challenge["operationId"]).map_err(|_| OUTCOME)?;
        self.operations.pending = Some(Pending {
            id,
            issued,
            validated: false,
        });
        if !challenge["allowedAuthentication"]
            .as_array()
            .is_some_and(|methods| methods.iter().any(|v| v == "ENR_EB"))
        {
            return Err(OUTCOME);
        }
        Ok(json!({"state":"pending"}))
    }

    fn approval(&mut self) -> Result<Value> {
        let pending = self.operations.pending.as_mut().ok_or(OUTCOME)?;
        let card = pending.issued.is_some();
        if !pending.validated {
            let path = format!("security/pending-operations/{}/status", pending.id);
            let req = if card {
                self.session
                    .client
                    .get(format!("{SITE}/carte-virtuelle/api/{path}"))
            } else {
                self.session
                    .client
                    .get(format!("{API}/{path}"))
                    .header("apikey", &self.key)
            };
            let status = self.session.json(req).map_err(|_| OUTCOME)?;
            if !status["operationId"].is_null() && status["operationId"] != pending.id {
                return Err(OUTCOME);
            }
            match status["status"].as_str() {
                Some("VALIDATED") => pending.validated = true,
                Some("PENDING") => return Ok(json!({"state":"pending"})),
                _ => return Err(OUTCOME),
            }
        }
        Ok(json!({"state":if card{"card_approved"}else{"transfer_approved"}}))
    }

    fn reveal(&mut self) -> Result<Value> {
        let pending = self
            .operations
            .pending
            .as_ref()
            .filter(|p| p.validated)
            .ok_or(OUTCOME)?;
        let (contract, minor) = pending.issued.as_ref().ok_or(OUTCOME)?;
        let req =
            self.session
                .client
                .get(format!("{}/operations/{}", reports::VIRTUAL, pending.id));
        let data = self.session.json(req).map_err(|_| OUTCOME)?;
        let details = &data["securedDetails"];
        let digits = |key: &str, n: usize| {
            details[key]
                .as_str()
                .is_some_and(|v| v.len() == n && v.bytes().all(|b| b.is_ascii_digit()))
        };
        if data["mainCardId"] != *contract
            || data["virtual"] != true
            || !data["active"].is_boolean()
            || data["maxAmount"]["currency"] != "EUR"
            || bound(&data["maxAmount"]).flatten() != Some(*minor)
            || !(digits("cardNumber", 16) || digits("cardNumber", 19))
            || !digits("CVV", 3)
            || time::Date::parse(
                details["validityEndDate"].as_str().ok_or(OUTCOME)?,
                time::macros::format_description!("[year]-[month]-[day]"),
            )
            .is_err()
        {
            return Err(OUTCOME);
        }
        let number = details["cardNumber"].as_str().ok_or(OUTCOME)?;
        Ok(
            json!({"number":&number[..16],"code":details["CVV"],"expiry":details["validityEndDate"],"active":data["active"]}),
        )
    }
}
