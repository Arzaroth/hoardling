use super::{transfers::label, *};
use crate::engine::{Product, Reading, ReportRow, ServiceQuery};

const BAD: Failure = "Fortuneo returned an unsupported service response.";
pub(super) const VIRTUAL: &str =
    "https://mabanque.fortuneo.fr/carte-virtuelle/api/virtual-card-api/v1/cards";

pub(super) fn ending(value: &Value) -> Option<String> {
    let s = value.as_str()?.trim_end();
    let suffix = s.get(s.len().checked_sub(4)?..)?;
    suffix
        .bytes()
        .all(|c| c.is_ascii_digit())
        .then(|| suffix.to_owned())
}

fn list(value: &Value) -> Result<&[Value]> {
    value.as_array().map(Vec::as_slice).ok_or(BAD)
}

impl ReportRow {
    fn new(title: &Value, number: &Value) -> Result<Self> {
        Ok(Self {
            title: label(title).ok_or(BAD)?,
            ending: ending(number),
            fields: vec![],
            amounts: vec![],
            purchases: None,
        })
    }
    fn field(&mut self, name: &str, value: &Value) {
        if let Some(text) = label(value) {
            self.fields.push((name.to_owned(), text));
        }
    }
    fn amount(&mut self, name: &str, amount: &Value) -> Result<()> {
        if amount["currency"] != "EUR" && !(amount["currency"].is_null() && amount["ccy"] == "EUR")
        {
            return Err(BAD);
        }
        let value = &amount["value"];
        let minor = cents(value.as_str().unwrap_or(&value.to_string())).map_err(|_| BAD)?;
        self.amounts.push((name.to_owned(), minor));
        Ok(())
    }
}

fn card(value: &Value, reading: Option<&Reading>) -> Result<ReportRow> {
    let desc = &value["description"];
    let mut row = ReportRow::new(&desc["name"], &value["cardNumber"])?;
    if let (Some(reading), Some(products)) = (reading, value["associatedProducts"].as_array()) {
        let accounts = reading
            .accounts()
            .filter(|a| a.product == Product::Current)
            .collect::<Vec<_>>();
        for (index, account) in accounts.iter().enumerate() {
            if products
                .iter()
                .any(|product| product["id"] == account.reference)
            {
                let title = if accounts.len() == 1 {
                    "Current account".to_owned()
                } else {
                    format!("Current account {}", index + 1)
                };
                row.fields.push(("Linked account".into(), title));
            }
        }
    }
    row.field("Network", &desc["network"]);
    row.field("Debit", &desc["paymentMode"]);
    row.field("Status", &value["state"]);
    row.field("Detail", &value["cardDetailedStatus"]);
    row.field("Issued", &value["creationDate"]);
    if let Some(services) = value["services"].as_array() {
        for service in services {
            if let Some(name) = label(&service["paymentServiceId"]) {
                row.field(&name, &service["state"]);
                if let Some(eligible) = service["eligible"].as_bool() {
                    row.fields.push((
                        format!("{name} eligibility"),
                        if eligible { "Eligible" } else { "Ineligible" }.into(),
                    ));
                }
            }
        }
    }
    Ok(row)
}

fn alert(value: &Value) -> Result<ReportRow> {
    let mut row = ReportRow::new(&value["type"], &Value::Null)?;
    row.field("Status", &value["status"]);
    for channel in list(&value["media"])? {
        row.field("Delivery", &channel["type"]);
    }
    if !value["threshold"].is_null() {
        row.amount("Threshold", &value["threshold"])?;
    }
    Ok(row)
}

fn details(value: &Value) -> Result<ReportRow> {
    let mut row = ReportRow::new(&value["label"]["label"], &value["maskedAccountNumber"])?;
    row.field("Product", &value["productType"]);
    row.field("Currency", &value["currency"]);
    row.field("Status", &value["status"]);
    row.field("Opened", &value["creationDate"]);
    row.field("Usage", &value["usage"]);
    if value["pendingForFirstCredit"] == true {
        row.fields.push(("First deposit".into(), "Pending".into()));
    }
    if let Some(balances) = value["balances"].as_array() {
        for balance in balances {
            let Some(name) = label(&balance["name"]) else {
                continue;
            };
            let caption = match label(&balance["status"]) {
                Some(status) if status != name => format!("{name} · {status}"),
                _ => name,
            };
            if row.amount(&caption, &balance["amount"]).is_err() {
                row.fields.push((caption, "Unavailable".into()));
            }
        }
    }
    if let Some(last) = ending(&value["maskedIban"]) {
        row.fields.push(("IBAN ending".into(), last));
    }
    Ok(row)
}

pub(super) fn virtual_ending(value: &Value) -> Option<String> {
    let s = value.as_str()?;
    if s.len() == 19 && !s.contains(char::is_whitespace) {
        return ending(&Value::from(s.get(..16)?));
    }
    ending(value)
}

fn virtual_card(value: &Value) -> Result<ReportRow> {
    let mut row = ReportRow::new(&Value::from("Virtual card"), &value["maskedPan"])?;
    row.ending = virtual_ending(&value["maskedPan"]);
    row.field("Last merchant", &value["lastTransactionMerchant"]["name"]);
    row.field("Created", &value["creationDate"]);
    row.field("Expires", &value["expiryDate"]);
    row.amount("Available", &value["availableAmount"])?;
    row.amount("Limit", &value["maxAmount"])?;
    Ok(row)
}

fn activity(value: &Value) -> Result<ReportRow> {
    let mut row = ReportRow::new(&value["merchant"]["name"], &value["card"]["maskedPan"])?;
    row.ending = virtual_ending(&value["card"]["maskedPan"]);
    row.field("Date", &value["transaction"]["date"]);
    row.field("Card expiry", &value["card"]["expirationDate"]);
    row.amount("Amount", &value["transaction"]["amount"])?;
    let limit = &value["card"]["maxAvailableAmount"];
    if !limit.is_null() && row.amount("Initial limit", limit).is_err() {
        row.fields
            .push(("Initial limit".into(), "Unavailable".into()));
    }
    Ok(row)
}

pub(super) fn segment(raw: &str) -> Result<String> {
    if raw.is_empty() || raw.len() > 512 || matches!(raw, "." | "..") {
        return Err(BAD);
    }
    Ok(percent_encoding::utf8_percent_encode(raw, percent_encoding::NON_ALPHANUMERIC).to_string())
}

fn forecast(v: &Value) -> Result<Vec<ReportRow>> {
    let mut row = ReportRow::new(&Value::from("Forecast balance"), &Value::Null)?;
    row.field("As of", &v["date"]);
    row.amount("Balance", &v["amount"])?;
    if let Some(parts) = v["familyBreakdown"].as_array() {
        for part in parts {
            row.amount(&label(&part["family"]).ok_or(BAD)?, &part["amount"])?;
        }
    }
    Ok(vec![row])
}

#[derive(Default)]
pub(super) struct PurchaseIndex {
    next: u64,
    cards: std::collections::HashMap<u64, String>,
}

impl PurchaseIndex {
    pub(super) fn clear(&mut self) {
        self.cards.clear();
    }

    fn remember(&mut self, value: &Value) -> Option<u64> {
        let id = value["card"]["contractId"].as_str()?;
        if id.is_empty()
            || id.len() > 512
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return None;
        }
        self.next += 1;
        self.cards.insert(self.next, id.to_owned());
        Some(self.next)
    }

    pub(super) fn lookup(&self, selection: u64) -> Option<&str> {
        self.cards.get(&selection).map(String::as_str)
    }
}

impl Session<'_> {
    pub(super) fn virtual_list(&mut self, request: RequestBuilder) -> Result<Option<Value>> {
        let response = self.send(request)?;
        if response.status() == 204 {
            return Ok(None);
        }
        if response.status() != 200 {
            return Err(BAD);
        }
        let bytes = read_limited(response, MAX_BODY)?;
        Self::decode_json(&bytes).map(Some)
    }

    fn correspondence(&mut self, messages: bool, key: &HeaderValue) -> Result<Vec<ReportRow>> {
        let (op, query) = if messages {
            (
                "Messages",
                r#"query Messages { cockpit { messages { list(pageNumber:1, pageSize:100, publicationType:"SYNTHESE_TC", order:"mention") { content { subject startDate isRead } } } } }"#,
            )
        } else {
            (
                "Requests",
                r#"query Requests { cockpit { requests(status:["OPEN","CANCELED","DONE","IN_PROGRESS","PENDING"]) { created description status_label } } }"#,
            )
        };
        let request = self
            .client
            .post(format!("{API}/cockpit-bff/graphql"))
            .header("apikey", key)
            .json(&serde_json::json!({"operationName":op,"query":query}));
        let body = self.json(request)?;
        let data = &body["data"]["cockpit"];
        if messages {
            list(&data["messages"]["list"]["content"])?
                .iter()
                .map(|message| {
                    let mut row = ReportRow::new(&message["subject"], &Value::Null)?;
                    row.field("Received", &message["startDate"]);
                    if let Some(read) = message["isRead"].as_bool() {
                        row.fields
                            .push(("Status".into(), if read { "Read" } else { "Unread" }.into()));
                    }
                    Ok(row)
                })
                .collect()
        } else {
            list(&data["requests"])?
                .iter()
                .map(|item| {
                    let mut row = ReportRow::new(&item["description"], &Value::Null)?;
                    row.field("Created", &item["created"]);
                    row.field("Status", &item["status_label"]);
                    Ok(row)
                })
                .collect()
        }
    }

    pub(super) fn report(
        &mut self,
        query: ServiceQuery,
        reading: Option<&Reading>,
        key: &HeaderValue,
        purchases: &mut PurchaseIndex,
    ) -> Result<Vec<ReportRow>> {
        let get = |session: &mut Self, path: &str| {
            session.json(
                session
                    .client
                    .get(format!("{API}/{path}"))
                    .header("apikey", key),
            )
        };
        let result = match query {
            ServiceQuery::Cards => get(self, "card-api/v1/cards")
                .and_then(|v| list(&v)?.iter().map(|value| card(value, reading)).collect()),
            ServiceQuery::Alerts => get(self, "customer-alert/v1/customer-alert/bank")
                .and_then(|v| list(&v)?.iter().map(alert).collect()),
            ServiceQuery::AccountDetails => get(self, "account-api/v2/accounts").and_then(|v| {
                list(&v)?
                    .iter()
                    .filter(|a| a["visible"] == true && a["restricted"] == false)
                    .map(details)
                    .collect()
            }),
            ServiceQuery::Forecast { account } => {
                let Some(account) = reading
                    .and_then(|r| r.accounts().nth(account))
                    .filter(|a| a.product == Product::Current)
                else {
                    self.retain_session = true;
                    return Err("Select a current account and refresh first.");
                };
                let id = segment(&account.reference)?;
                let path = format!(
                    "account-api/v2/accounts/{id}/forecasted-balance?breakdown=calendar,origin&forecastedAccountingTransactionBreakdown=carte_dd"
                );
                get(self, &path).and_then(|v| forecast(&v))
            }
            ServiceQuery::Messages | ServiceQuery::Requests => {
                self.correspondence(matches!(query, ServiceQuery::Messages), key)
            }
            ServiceQuery::VirtualCards | ServiceQuery::VirtualActivity => {
                self.virtual_report(matches!(query, ServiceQuery::VirtualActivity), purchases)
            }
            _ => unreachable!(),
        };
        if matches!(result, Err(BAD)) {
            self.retain_session = true;
        }
        result
    }

    fn virtual_report(
        &mut self,
        transactions: bool,
        purchases: &mut PurchaseIndex,
    ) -> Result<Vec<ReportRow>> {
        let reply = self.json(self.client.get(VIRTUAL))?;
        let cards = list(&reply)?;
        if cards.len() > 32 {
            return Err(BAD);
        }
        let mut rows = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for card in cards {
            let contract = segment(card["contractId"].as_str().ok_or(BAD)?)?;
            if !seen.insert(contract.clone()) {
                continue;
            }
            let suffix = if transactions { "/transactions" } else { "" };
            let Some(data) = self.virtual_list(
                self.client
                    .get(format!("{VIRTUAL}/{contract}/virtual-cards{suffix}")),
            )?
            else {
                continue;
            };
            let start = rows.len();
            if transactions {
                for item in list(&data)? {
                    let mut row = activity(item)?;
                    row.purchases = purchases.remember(item);
                    rows.push(row);
                }
            } else {
                for item in list(&data["activeCardsList"])? {
                    rows.push(virtual_card(item)?);
                }
            }
            if let Some(last) = ending(&card["cardNumber"])
                && cards
                    .iter()
                    .filter(|item| item["contractId"] == card["contractId"])
                    .all(|item| ending(&item["cardNumber"]).as_ref() == Some(&last))
            {
                for row in &mut rows[start..] {
                    row.fields
                        .push(("Source card".into(), format!("•••• {last}")));
                }
            }
        }
        Ok(rows)
    }
}
