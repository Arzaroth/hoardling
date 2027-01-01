use super::*;
use crate::engine::{Action, Period, TransferTiming};
use reqwest::header::ORIGIN;
use serde_json::json;
use std::time::Instant;

const INELIGIBLE: Failure = "Fortuneo did not confirm instant eligibility for this amount and recipient. Choose another transfer type.";
const CLOSE_MATCH: Failure = "Fortuneo found a similar name. Go back and choose Check beneficiary name to review the saved details.";
const BAD_DATE: Failure =
    "Choose a future execution date. A one-time order can be scheduled up to three months ahead.";
const PAY: &str = "payment-request/v1/payment-requests";
const UNAVAILABLE_ACTION: Failure =
    "Fortuneo could not verify these details. Reload and check the selection.";
pub(super) const OUTCOME: Failure =
    "Outcome unknown. Check the original operation in Fortuneo before starting another.";
const PENDING: Failure = "Check your last operation in Approval status first.";
const EXPIRED: Failure = "Review expired. Check the details again.";

#[derive(Default)]
pub(super) struct Operations {
    version: u64,
    sources: Vec<Card>,
    draft: Option<(Instant, Draft, String)>,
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
    issued: Option<(String, i64, u8)>,
    issued_id: Option<String>,
    code: Option<codes::Challenge>,
    validated: bool,
    order: Option<Order>,
    summary: String,
    withdrawal: Option<(u64, Instant)>,
    withdrawal_sent: bool,
    ended: Option<&'static str>,
}

impl Pending {
    fn waiting(&self) -> Value {
        let mut reply = json!({"state":self.ended.unwrap_or("pending"),"summary":self.order.as_ref().map(|_|self.summary.as_str())});
        if let Some((review, _)) = self.withdrawal {
            reply["withdrawReview"] = json!(review);
            reply["withdrawSummary"] = json!(self.summary);
        }
        reply
    }

    fn request(
        &self,
        s: &Session,
        key: &HeaderValue,
        method: reqwest::Method,
        suffix: &str,
    ) -> RequestBuilder {
        let path = format!("security/pending-operations/{}{suffix}", self.id);
        if self.issued.is_some() {
            s.client
                .request(method, format!("{SITE}/carte-virtuelle/api/{path}"))
        } else {
            s.client
                .request(method, format!("{API}/{path}"))
                .header("apikey", key)
        }
    }

    fn status(&self, s: &mut Session, key: &HeaderValue) -> Result<String> {
        let req = self.request(s, key, reqwest::Method::GET, "/status");
        let value = s.json(req).map_err(|_| OUTCOME)?;
        if !value["operationId"].is_null() && value["operationId"] != self.id {
            return Err(OUTCOME);
        }
        value["status"].as_str().map(str::to_owned).ok_or(OUTCOME)
    }
}

struct Order {
    id: String,
    expected: Value,
}

#[derive(PartialEq)]
struct Pair {
    source: Product,
    target: Product,
    timing: &'static str,
    limit: TransferLimit,
    debit: String,
    recipient: String,
    destination: Destination,
}

#[derive(PartialEq)]
enum Destination {
    Beneficiary { owner: String, iban: String },
    Own(own::Route),
}

impl Destination {
    fn route(&self) -> Option<own::Route> {
        match self {
            Self::Own(route) => Some(route.clone()),
            Self::Beneficiary { .. } => None,
        }
    }
}

impl Operations {
    pub(super) fn discard(&mut self) {
        self.draft = None;
        self.sources.clear();
    }
    fn review(&mut self, draft: Draft, summary: String) -> Value {
        self.version += 1;
        self.draft = Some((Instant::now(), draft, summary.clone()));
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
        if ops.pending.is_some()
            && !matches!(
                action,
                Approval
                    | RequestOperationCode { .. }
                    | ConfirmOperationCode { .. }
                    | WithdrawApproval { .. }
                    | OrderStatus
                    | Reveal
                    | Reconciled
                    | Discard
            )
        {
            return Err(ReadError::Unavailable(PENDING));
        }
        let result = match action {
            Purposes => {
                ops.discard();
                self.purposes().map(|options|json!({"purposes":options.into_iter().map(|(name,_)|name).collect::<Vec<_>>()}))
            }
            PrepareTransfer {
                version,
                source,
                target,
                minor,
                reference,
                purpose,
                timing,
            } => {
                ops.discard();
                self.prepare_transfer(version, (source, target), minor, reference, purpose, timing)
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
                    "Virtual card\n{}\n{} · {months} month(s)",
                    card.description,
                    display::euros(minor)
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
                let (_, draft, summary) = ops
                    .draft
                    .take()
                    .filter(|(at, _, _)| {
                        ops.version == review && at.elapsed() < Duration::from_secs(120)
                    })
                    .ok_or(ReadError::Unavailable(EXPIRED))?;
                ops.discard();
                self.submit(draft, summary)
            }
            Approval => self.approval(None),
            RequestOperationCode { review, index } => self.request_code(review, index),
            ConfirmOperationCode { review, code } => {
                self.confirm_code(review, Zeroizing::new(code))
            }
            WithdrawApproval { review } => self.approval(Some(review)),
            OrderStatus => self.order_status(),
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
            OUTCOME
            | EXPIRED
            | UNAVAILABLE_ACTION
            | INELIGIBLE
            | CLOSE_MATCH
            | own::UNVERIFIED
            | BAD_DATE => ReadError::Unavailable(e),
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

    fn pair(
        &mut self,
        source: Product,
        target: Product,
        minor: i64,
        timing: &'static str,
        route: Option<own::Route>,
    ) -> Result<Pair> {
        if target.provider == "ACC" && !route.as_ref().is_some_and(|r| r.allows(timing)) {
            return Err(own::UNVERIFIED);
        }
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
            || source.provider != "ACC"
            || from["balance"]["currency"] != "EUR"
            || !bound(&from["balance"])
                .flatten()
                .is_some_and(|balance| balance >= minor)
        {
            return Err(UNAVAILABLE_ACTION);
        }
        let limit = limits(to)
            .ok_or(UNAVAILABLE_ACTION)?
            .into_iter()
            .find(|v| {
                v.kind == timing
                    && !v.inactive
                    && v.minimum.is_none_or(|n| minor >= n)
                    && v.maximum.is_some_and(|n| minor <= n)
            })
            .ok_or(UNAVAILABLE_ACTION)?;
        let (debit, recipient, destination) = match (target.provider.as_str(), route) {
            ("ACC", Some(route)) if route.matches(from, to) => {
                let (debit, credit) = route.confirm(self)?;
                (debit, credit, Destination::Own(route))
            }
            ("BEN", None)
                if from["type"] == "current-account"
                    && to["type"] == "external-account"
                    && to["active"] == true
                    && to["alertMessages"].as_array().is_some_and(|a| {
                        a.iter()
                            .all(|v| v["type"] == "STATIC" && v["key"] == "BENEFICIARY_IBAN")
                    }) =>
            {
                let iban = required(&to["maskedIban"])?;
                reports::ending(&to["maskedIban"]).ok_or(UNAVAILABLE_ACTION)?;
                (
                    required(&from["label"])?,
                    required(&to["label"])?,
                    Destination::Beneficiary {
                        owner: required(&to["ownerName"])?,
                        iban,
                    },
                )
            }
            _ => return Err(UNAVAILABLE_ACTION),
        };
        Ok(Pair {
            source,
            target,
            timing,
            limit,
            debit,
            recipient,
            destination,
        })
    }

    fn purposes(&mut self) -> Result<Vec<(String, String)>> {
        let req = self
            .session
            .client
            .get(format!("{API}/payment-request/v1/end-usages"))
            .header("apikey", &self.key);
        let response = self.session.json(req)?;
        let mut options = Vec::new();
        for entry in response.as_array().ok_or(UNAVAILABLE_ACTION)? {
            let name = required(&entry["label"])?;
            let code = required(&entry["value"])?;
            if options.iter().any(|(n, c)| *n == name || *c == code) {
                return Err(UNAVAILABLE_ACTION);
            }
            options.push((name, code));
        }
        Ok(options)
    }

    fn check_beneficiary(&mut self, pair: &Pair, owner: &str) -> Result<String> {
        let req=self.session.client.post(format!("{API}/payment-api/v1/beneficiary-check")).header("apikey",&self.key).header(ORIGIN,SITE).json(&json!({
            "debitedAccountId":pair.source.id,"beneficiaryAccountId":pair.target.id,"async":false,"regulatory":true
        }));
        let check = self.session.json(req)?;
        if check["activeFeature"] != true
            || check["testedName"] != owner
            || check["nameOrIdentificationMatch"]["matchType"] != "NAME"
        {
            return Err(UNAVAILABLE_ACTION);
        }
        match check["nameOrIdentificationMatch"]["partyNameMatch"].as_str() {
            Some("MTCH") => (),
            Some("CMTC") => return Err(CLOSE_MATCH),
            _ => return Err(UNAVAILABLE_ACTION),
        }
        required(&check["title"])
    }

    fn prepare_transfer(
        &mut self,
        version: u64,
        (from, to): (usize, usize),
        minor: i64,
        reference: String,
        purpose: Option<String>,
        timing: TransferTiming,
    ) -> Result<Value> {
        let value = amount(minor)?;
        if reference.trim() != reference
            || reference.is_empty()
            || reference.len() > 140
            || !reference
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" -.,'()+/?:".contains(&c))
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
        let (kind, title, trigger) = schedule(&timing, time::OffsetDateTime::now_utc().date())?;
        let route = row.internal[to].clone();
        let pair = self.pair(source, target, minor, kind, route)?;
        let detail = match &pair.destination {
            Destination::Beneficiary { owner, iban } => {
                let title = self.check_beneficiary(&pair, owner)?;
                format!("{owner}\n{iban}\n{title}")
            }
            Destination::Own(_) => "Between your Fortuneo accounts".into(),
        };
        let mut summary = format!(
            "{title} · {}\n\nFrom {}\nTo {}\n{detail}\n\nReference: {reference}",
            display::euros(minor),
            pair.debit,
            pair.recipient
        );
        let mut body = json!({"paymentMean":"CREDIT_ACCOUNT","fastExecution":kind=="instant","duplicateForcing":false,
            "sourceProduct":{"id":pair.source.id,"provider":pair.source.provider},
            "targetProduct":{"id":pair.target.id,"provider":pair.target.provider},
            "paymentValue":{"amount":value},"remittanceInformation":reference,"endUsage":""});
        if let Some(purpose) = purpose {
            let (_, code) = self
                .purposes()?
                .into_iter()
                .find(|(name, _)| name == &purpose)
                .ok_or(EXPIRED)?;
            summary.push_str(&format!("\nDestination des fonds: {purpose}"));
            body["endUsage"] = json!(code);
        }
        if let Some(message) = &pair.limit.message {
            summary.push_str(&format!("\n\nFortuneo · {message}"));
        }
        if let Some(trigger) = trigger {
            body["trigger"] = trigger;
        }
        if kind == "instant" {
            self.reachable(&body)?;
        }
        Ok(self.operations.review(
            Draft::Transfer {
                body,
                pair: Box::new(pair),
            },
            summary,
        ))
    }

    fn reachable(&mut self, body: &Value) -> Result<()> {
        let request = self
            .session
            .client
            .post(format!("{API}/{PAY}/reachabilities"))
            .header("apikey", &self.key)
            .header(ORIGIN, SITE)
            .json(&json!({
                "paymentMean":"BANK_CHEQUE","sourceProduct":body["sourceProduct"],
                "targetProduct":body["targetProduct"],"paymentValue":body["paymentValue"]
            }));
        let response = self.session.send(request).map_err(|error| match error {
            UNEXPECTED => INELIGIBLE,
            other => other,
        })?;
        if !matches!(response.status().as_u16(), 200 | 204) {
            return Err(INELIGIBLE);
        }
        let data = read_limited(response, MAX_BODY)?;
        if !data.is_empty() {
            let reply: Value = serde_json::from_slice(&data).map_err(|_| INELIGIBLE)?;
            check_result(&reply)?;
            if reply == false || reply["reachable"] == false || reply["eligible"] == false {
                return Err(INELIGIBLE);
            }
        }
        Ok(())
    }

    fn transfer_notice(response: Response, summary: String) -> Result<Value> {
        let data = read_limited(response, MAX_DENIAL).map_err(|_| OUTCOME)?;
        let value: Value = serde_json::from_slice(&data).map_err(|_| OUTCOME)?;
        let [error] = value["errors"].as_array().ok_or(OUTCOME)?.as_slice() else {
            return Err(OUTCOME);
        };
        if value["success"] == true || !value["id"].is_null() || !value["operationId"].is_null() {
            return Err(OUTCOME);
        }
        let notice = match error["code"].as_str() {
            Some("DUPLICATE_FORCING_REQUIRED") => {
                "Fortuneo flagged a possible duplicate. Check for an existing transfer with these details."
            }
            Some("END_USAGE_MANDATORY") => {
                "Fortuneo requires a purpose. Select Destination des fonds when reviewing a new transfer."
            }
            Some("LEGAL_CAPACITY_UNAUTHORIZED") => {
                "Fortuneo reports that this customer profile cannot make transfers."
            }
            Some("AVAILABLE_BALANCE_CARD_LIMIT") => {
                "Fortuneo reports insufficient available funds in the debit account."
            }
            Some("IP_PROCESSING_NOT_ALLOWED") => {
                "Fortuneo cannot process this instant transfer. Standard execution requires a separate review."
            }
            _ => return Err(OUTCOME),
        };
        Ok(json!({"state":"transfer_notice","notice":notice,"summary":summary}))
    }

    fn created(response: Response) -> Result<Value> {
        if response.status() != 201 {
            return Err(OUTCOME);
        }
        let data = read_limited(response, MAX_BODY).map_err(|_| OUTCOME)?;
        let value: Value = serde_json::from_slice(&data).map_err(|_| OUTCOME)?;
        check_result(&value).map_err(|_| OUTCOME)?;
        Ok(value)
    }

    fn submit(&mut self, draft: Draft, summary: String) -> Result<Value> {
        let mut order = None;
        let (challenge, issued) = match draft {
            Draft::Transfer { body, pair } => {
                let minor = bound(&body["paymentValue"]["amount"])
                    .flatten()
                    .ok_or(EXPIRED)?;
                if self.pair(
                    pair.source.clone(),
                    pair.target.clone(),
                    minor,
                    pair.timing,
                    pair.destination.route(),
                )? != *pair
                {
                    return Err(EXPIRED);
                }
                if pair.timing == "instant" {
                    self.reachable(&body)?;
                }
                if pair.timing == "scheduled"
                    && execution_day(&body["trigger"])? <= time::OffsetDateTime::now_utc().date()
                {
                    return Err(EXPIRED);
                }
                let req = self
                    .session
                    .client
                    .post(format!("{API}/{PAY}"))
                    .header("apikey", &self.key)
                    .header(ORIGIN, SITE)
                    .json(&body);
                let response = self.session.dispatch(req).map_err(|_| OUTCOME)?;
                if response.status() == 400 && !sca_header(&response) {
                    return Self::transfer_notice(response, summary);
                }
                let created = Self::created(Session::classify(response).map_err(|_| OUTCOME)?)?;
                let id = segment(&created["id"]).map_err(|_| OUTCOME)?;
                if created["status"] != "CREATED"
                    || matches!(&pair.destination,Destination::Own(route) if !route.order_matches(&created))
                    || (!created["endUsage"].is_null() && created["endUsage"] != body["endUsage"])
                    || !same_trigger(&created["trigger"], &body["trigger"])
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
                order = Some(Order { id, expected: body });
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
                let response = self.session.send(req).map_err(|_| OUTCOME)?;
                (
                    Self::created(response)?,
                    Some((card.contract, minor, months)),
                )
            }
        };
        let id = segment(&challenge["operationId"]).map_err(|_| OUTCOME)?;
        let pending = self.operations.pending.insert(Pending {
            id,
            issued,
            issued_id: None,
            code: None,
            validated: false,
            order,
            summary,
            withdrawal: None,
            withdrawal_sent: false,
            ended: None,
        });
        let methods = challenge["allowedAuthentication"]
            .as_array()
            .ok_or(OUTCOME)?;
        if methods.iter().any(|v| v == "XCANAL") {
            return Ok(pending.waiting());
        }
        if methods.iter().any(|v| v == "SMS") {
            self.operations.version += 1;
            let challenge = codes::Challenge::load(
                &mut self.session,
                &self.key,
                pending.issued.is_some(),
                self.operations.version,
            )?;
            let view = challenge.view(&pending.summary).ok_or(OUTCOME)?;
            pending.code = Some(challenge);
            return Ok(view);
        }
        Err(OUTCOME)
    }

    fn request_code(&mut self, review: u64, index: usize) -> Result<Value> {
        let pending = self.operations.pending.as_mut().ok_or(OUTCOME)?;
        let code = pending.code.as_mut().ok_or(OUTCOME)?;
        code.send(
            &mut self.session,
            &self.key,
            pending.issued.is_some(),
            &pending.id,
            review,
            index,
        )?;
        code.view(&pending.summary).ok_or(OUTCOME)
    }

    fn confirm_code(&mut self, review: u64, code: Zeroizing<String>) -> Result<Value> {
        let pending = self.operations.pending.as_mut().ok_or(OUTCOME)?;
        let challenge = pending.code.as_mut().ok_or(OUTCOME)?;
        let req = match &pending.issued {
            Some((contract, minor, months)) => self
                .session
                .client
                .post(format!("{}/{contract}/virtual-cards", reports::VIRTUAL))
                .json(&json!({"maxAmount":amount(*minor)?,"validitySpan":months})),
            None => self
                .session
                .client
                .post(format!("{API}/security/pending-operations/validate"))
                .header("apikey", &self.key)
                .json(&json!({"type":"SUBMITTED"})),
        };
        let request = challenge.authorize(review, &pending.id, &code, req)?;
        drop(code);
        let response = self.session.send(request).map_err(|_| OUTCOME)?;
        if let Some((contract, minor, _)) = &pending.issued {
            if !matches!(response.status().as_u16(), 200 | 201) {
                return Err(OUTCOME);
            }
            let data = read_limited(response, MAX_BODY).map_err(|_| OUTCOME)?;
            let value: Value = serde_json::from_slice(&data).map_err(|_| OUTCOME)?;
            check_result(&value).map_err(|_| OUTCOME)?;
            virtual_details(&value, contract, *minor)?;
            pending.issued_id = Some(segment(&value["id"]).map_err(|_| OUTCOME)?);
            pending.validated = true;
        } else {
            if !matches!(response.status().as_u16(), 200 | 204) {
                return Err(OUTCOME);
            }
            let data = read_limited(response, MAX_BODY).map_err(|_| OUTCOME)?;
            if !data.is_empty() {
                let reply: Value = serde_json::from_slice(&data).map_err(|_| OUTCOME)?;
                check_result(&reply).map_err(|_| OUTCOME)?;
                if reply
                    .get("operationId")
                    .is_some_and(|id| id != pending.id.as_str())
                    || reply == false
                {
                    return Err(OUTCOME);
                }
            }
        }
        self.approval(None)
    }

    fn order_status(&mut self) -> Result<Value> {
        let order = self
            .operations
            .pending
            .as_ref()
            .filter(|p| p.validated)
            .and_then(|p| p.order.as_ref())
            .filter(|o| o.expected["fastExecution"] == false)
            .ok_or(EXPIRED)?;
        let result = order_state(&mut self.session, &self.key, &order.id)?;
        if result["id"] != order.id
            || ["paymentMean", "fastExecution", "remittanceInformation"]
                .iter()
                .any(|k| result.get(*k).is_some_and(|v| *v != order.expected[*k]))
            || ["sourceProduct", "targetProduct"].iter().any(|k| {
                result
                    .get(*k)
                    .is_some_and(|v| product(v) != product(&order.expected[*k]))
            })
            || result.get("paymentValue").is_some_and(|v| {
                v["amount"]["currency"] != "EUR"
                    || bound(&v["amount"]) != bound(&order.expected["paymentValue"]["amount"])
            })
            || result
                .get("trigger")
                .is_some_and(|t| !same_trigger(t, &order.expected["trigger"]))
        {
            return Err(OUTCOME);
        }
        let status = result["status"].as_str().ok_or(OUTCOME)?;
        if !matches!(
            status,
            "EXECUTED"
                | "CANCELLED"
                | "PENDING"
                | "ERROR"
                | "CONFIRMED"
                | "PENDING_EXECUTION"
                | "PENDING_CONFIRMATION"
                | "CONFIRMATION_KO"
        ) {
            return Err(OUTCOME);
        }
        Ok(json!({"status":status}))
    }

    fn approval(&mut self, withdraw: Option<u64>) -> Result<Value> {
        let pending = self.operations.pending.as_mut().ok_or(OUTCOME)?;
        if withdraw.is_none()
            && let Some(view) = pending
                .code
                .as_ref()
                .and_then(|code| code.view(&pending.summary))
        {
            return Ok(view);
        }
        let offer = pending.withdrawal.take();
        if let Some(review) = withdraw
            && !offer.is_some_and(|(version, at)| {
                version == review && at.elapsed() < Duration::from_secs(120)
            })
        {
            return Err(EXPIRED);
        }
        if pending.ended.is_some() {
            return Ok(pending.waiting());
        }
        if !pending.validated {
            let mut status = pending.status(&mut self.session, &self.key)?;
            if withdraw.is_some() && status == "PENDING" {
                pending.withdrawal_sent = true;
                let req = pending
                    .request(&self.session, &self.key, reqwest::Method::DELETE, "")
                    .header(ORIGIN, SITE);
                let response = self.session.send(req).map_err(|_| OUTCOME)?;
                if !response.status().is_success() {
                    return Err(OUTCOME);
                }
                status = pending.status(&mut self.session, &self.key)?;
            }
            match status.as_str() {
                "VALIDATED" => pending.validated = true,
                "PENDING" => {
                    if !pending.withdrawal_sent {
                        self.operations.version += 1;
                        pending.withdrawal = Some((self.operations.version, Instant::now()));
                    }
                    return Ok(pending.waiting());
                }
                "CANCELED" | "EXPIRED" => {
                    pending.ended = Some(if status == "CANCELED" {
                        "approval_canceled"
                    } else {
                        "approval_expired"
                    });
                    return Ok(pending.waiting());
                }
                _ => return Err(OUTCOME),
            }
        }
        if let Some(order) = &pending.order {
            let mut reply = if order.expected["fastExecution"] == true {
                instant_status(&mut self.session, &self.key, &order.id)?
            } else {
                json!({"state":"transfer_approved"})
            };
            reply["summary"] = json!(pending.summary);
            return Ok(reply);
        }
        Ok(json!({"state":"card_approved"}))
    }

    fn reveal(&mut self) -> Result<Value> {
        let pending = self
            .operations
            .pending
            .as_ref()
            .filter(|p| p.validated)
            .ok_or(OUTCOME)?;
        let (contract, minor, _) = pending.issued.as_ref().ok_or(OUTCOME)?;
        let url = match &pending.issued_id {
            Some(id) => {
                format!("{SITE}/carte-virtuelle/api/virtual-card-api/v1/virtual-cards/{id}")
            }
            None => format!("{}/operations/{}", reports::VIRTUAL, pending.id),
        };
        let data = self
            .session
            .json(self.session.client.get(url))
            .map_err(|_| OUTCOME)?;
        if let Some(id) = &pending.issued_id
            && (data["id"] != *id || data["active"] != true)
        {
            return Err(OUTCOME);
        }
        virtual_details(&data, contract, *minor)
    }
}

pub(in crate::fortuneo) fn virtual_details(
    data: &Value,
    contract: &str,
    minor: i64,
) -> Result<Value> {
    let details = &data["securedDetails"];
    let digits = |key: &str, n: usize| {
        details[key]
            .as_str()
            .is_some_and(|v| v.len() == n && v.bytes().all(|b| b.is_ascii_digit()))
    };
    if data["mainCardId"] != contract
        || data["virtual"] != true
        || !data["active"].is_boolean()
        || data["maxAmount"]["currency"] != "EUR"
        || bound(&data["maxAmount"]).flatten() != Some(minor)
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

fn schedule(
    timing: &TransferTiming,
    today: time::Date,
) -> Result<(&'static str, String, Option<Value>)> {
    match timing {
        TransferTiming::Standard => Ok(("standard", "Standard transfer".into(), None)),
        TransferTiming::Instant => Ok(("instant", "Instant transfer".into(), None)),
        TransferTiming::Calendar { date, period } => {
            let start = time::Date::parse(
                date,
                time::macros::format_description!("[year]-[month]-[day]"),
            )
            .map_err(|_| BAD_DATE)?;
            let m = today.month() as u8 + 3;
            let year = today.year() + i32::from(m > 12);
            let month = time::Month::try_from((m - 1) % 12 + 1).map_err(|_| BAD_DATE)?;
            let last =
                time::Date::from_calendar_date(year, month, today.day().min(month.length(year)))
                    .map_err(|_| BAD_DATE)?;
            if start <= today || (period.is_none() && start > last) {
                return Err(BAD_DATE);
            }
            let mut calendar = json!({});
            let cadence = match period {
                Some(p) => {
                    calendar["period"] = json!(p);
                    match p {
                        Period::Monthly => "Monthly",
                        Period::Quarterly => "Quarterly",
                        Period::Biannual => "Every six months",
                        Period::Yearly => "Yearly",
                    }
                }
                None => "Once",
            };
            let date = display::date(start);
            let title = if period.is_some() {
                format!("{cadence} from {date} · No end date")
            } else {
                format!("Once on {date}")
            };
            let trigger = json!({"type":"CALENDAR","firstExecutionDate":format!("{start}T00:00:00.000Z"),"calendar":calendar});
            Ok(("scheduled", title, Some(trigger)))
        }
    }
}

fn execution_day(trigger: &Value) -> Result<time::Date> {
    let value = time::OffsetDateTime::parse(
        trigger["firstExecutionDate"].as_str().ok_or(EXPIRED)?,
        &time::format_description::well_known::Rfc3339,
    )
    .map_err(|_| EXPIRED)?
    .to_offset(time::UtcOffset::UTC);
    if value.time() != time::Time::MIDNIGHT {
        return Err(EXPIRED);
    }
    Ok(value.date())
}

fn same_trigger(received: &Value, expected: &Value) -> bool {
    if expected.is_null() {
        return received.is_null();
    }
    received["type"] == "CALENDAR"
        && received["calendar"] == expected["calendar"]
        && execution_day(received).is_ok_and(|d| Ok(d) == execution_day(expected))
}

fn order_state(session: &mut Session, key: &HeaderValue, id: &str) -> Result<Value> {
    let request = session
        .client
        .get(format!("{API}/{PAY}/{id}/state"))
        .header("apikey", key);
    session.json(request).map_err(|_| OUTCOME)
}

fn instant_status(session: &mut Session, key: &HeaderValue, id: &str) -> Result<Value> {
    let status = order_state(session, key, id)?;
    if status.get("id").is_some_and(|v| v != id) {
        return Err(OUTCOME);
    }
    let mut payments = status["generatedPayments"]
        .as_array()
        .ok_or(OUTCOME)?
        .iter()
        .filter(|v| v["type"] == "SEPA_IP");
    let payment = payments.next().ok_or(OUTCOME)?;
    if payments.next().is_some() {
        return Err(OUTCOME);
    }
    let path = payment["statusLink"]
        .as_str()
        .and_then(|v| v.strip_prefix("/events/v1/"))
        .filter(|v| {
            v.len() <= 1024
                && v.split('/').all(|part| {
                    !part.is_empty()
                        && part
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                })
        })
        .ok_or(OUTCOME)?;
    let request = session
        .client
        .get(format!("{API}/events/v1/{path}"))
        .header("apikey", key);
    let response = session.json(request).map_err(|_| OUTCOME)?;
    let state = match response["status"].as_str() {
        Some("IP_OK") => "instant_received",
        Some("IP_PENDING") => "instant_pending",
        Some("IP_KO") => "instant_failed",
        _ => return Err(OUTCOME),
    };
    Ok(json!({"state":state}))
}
