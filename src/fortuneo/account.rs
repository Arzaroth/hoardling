use super::{API, CHALLENGE, Result, SITE, Session};
use hoardling::{Snapshot, cents};
use regex::Regex;
use reqwest::header::HeaderValue;
use scraper::{Html, Selector};
use serde_json::Value;
use std::sync::LazyLock;
use url::Url;

const OVERVIEW: &str = "/fr/prive/default.jsp?ANav=1";
const CURRENT: &str =
    "/fr/prive/mes-comptes/compte-courant/consulter-situation/consulter-solde.jsp";
const SELECTION: &str = "Expected exactly one current account with a balance link.";
const ID: &str = "Could not identify one account on the balance page.";
const BALANCE: &str = "No recognized EUR balance.";
const HISTORY: &str = "Unrecognized transaction response. No comparison made.";
const MONEY: &str = "Missing or invalid amount.";

#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct Payment {
    transaction: Option<String>,
    booking: Option<String>,
    accounting: Option<String>,
    value: Option<String>,
    labels: [Option<String>; 3],
    amount: i64,
}

fn amount(value: &Value) -> Result<i64> {
    match value {
        Value::String(s) => cents(s),
        Value::Number(n) => cents(&n.to_string()),
        _ => Err(MONEY),
    }
}

fn date(field: &Value) -> Result<Option<String>> {
    static ISO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").unwrap());
    match field {
        Value::Null => Ok(None),
        Value::String(s) if ISO.is_match(s) => Ok(Some(s.clone())),
        _ => Err(HISTORY),
    }
}

fn payments(body: &Value) -> Result<Vec<Payment>> {
    let list = match body {
        Value::Array(rows) => rows,
        Value::Object(_) => {
            let rows = body["transactions"].as_array().ok_or(HISTORY)?;
            if !body["nextCursor"].is_null() {
                return Err(
                    "Fortuneo returned a history continuation. Cannot compare a partial page.",
                );
            }
            rows
        }
        _ => return Err(HISTORY),
    };
    payment_rows(list)
}

fn payment_rows(list: &[Value]) -> Result<Vec<Payment>> {
    let mut rows = Vec::with_capacity(list.len());
    for line in list {
        let label = &line["label"];
        let labels = ["originalLabel", "simplifiedLabel", "label"].map(|key| {
            label[key]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
        });
        if labels.iter().all(Option::is_none) {
            return Err(HISTORY);
        }
        let transaction = date(&line["transactionDate"])?;
        let booking = date(&line["bookingDate"])?;
        let accounting = date(&line["accountingDate"])?;
        let value = date(&line["valueDate"])?;
        if transaction.is_none() && booking.is_none() && accounting.is_none() && value.is_none() {
            return Err(HISTORY);
        }
        rows.push(Payment {
            transaction,
            booking,
            accounting,
            value,
            labels,
            amount: amount(&line["amount"]["value"])?,
        });
    }
    Ok(rows)
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap()
}

fn document(bytes: &[u8]) -> Html {
    match std::str::from_utf8(bytes) {
        Ok(text) => Html::parse_document(text),
        Err(_) => Html::parse_document(&encoding_rs::WINDOWS_1252.decode(bytes).0),
    }
}

const VERIFICATION_FORM: &str = "#aidesecuforte, #div_secu_forte_otp";

pub(super) fn verification_form(bytes: &[u8]) -> bool {
    document(bytes)
        .select(&selector(VERIFICATION_FORM))
        .next()
        .is_some()
}

pub(super) fn page(bytes: &[u8]) -> Result<Html> {
    let html = document(bytes);
    if html
        .select(&selector(&format!(
            "{VERIFICATION_FORM}, #iframe_centrale, input[type=password]"
        )))
        .next()
        .is_some()
    {
        return Err(CHALLENGE);
    }
    Ok(html)
}

fn current_account(page: &Html) -> Result<Url> {
    let accounts = selector("div.compte:not(.aut):not(.gdc):not(.selected)");
    let links = selector("ul li a[id*=consulter_solde], ul li a[id*=historique]");
    let base = Url::parse(&format!("{SITE}{OVERVIEW}")).unwrap();
    let mut current = None;
    for group in page.select(&accounts) {
        for link in group.select(&links) {
            let Some(href) = link.attr("href") else {
                continue;
            };
            let url = base.join(href).map_err(|_| SELECTION)?;
            if url.path() != CURRENT {
                continue;
            }
            if url.origin() != base.origin()
                || !url.username().is_empty()
                || url.password().is_some()
                || current.is_some()
            {
                return Err(SELECTION);
            }
            current = Some(url);
        }
    }
    current.ok_or(SELECTION)
}

fn account_id(page: &Html) -> Result<String> {
    static HANDLE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?m)(?:^|[,{ \t])['"]?accountId['"]?\s*:\s*['"]([^'"\s/]{1,512})['"]"#)
            .unwrap()
    });
    let mut found = None;
    for script in page.select(&selector("script")) {
        for part in script.text() {
            for capture in HANDLE.captures_iter(part) {
                let id = &capture[1];
                if matches!(id, "." | "..") || found.as_deref().is_some_and(|other| other != id) {
                    return Err(ID);
                }
                found = Some(id.to_owned());
            }
        }
    }
    found.ok_or(ID)
}

impl Session<'_> {
    fn resource(&mut self, key: &HeaderValue, url: Url) -> Result<Value> {
        self.synchronize(
            self.client
                .get(format!("{SITE}/oauth/portal-sso"))
                .header("apikey", key),
        )?;
        self.json(self.client.get(url).header("apikey", key))
    }

    pub(super) fn read(
        &mut self,
        key: &HeaderValue,
        previous: Option<&Snapshot<Payment>>,
    ) -> Result<Snapshot<Payment>> {
        let overview = self.body(self.client.get(format!("{SITE}{OVERVIEW}")))?;
        let url = current_account(&page(&overview)?)?;
        let detail = self.body(self.client.get(url))?;
        let id = account_id(&page(&detail)?)?;
        if let Some(first) = previous {
            first.check_account(&id)?;
        }
        let mut account = Url::parse(&format!("{API}/account-api/v2/accounts")).unwrap();
        account.path_segments_mut().unwrap().push(&id);
        eprintln!("Checking account balance.");
        let body = self.resource(key, account)?;
        if body["currency"] != "EUR" {
            return Err(BALANCE);
        }
        let [entry] = body["balances"].as_array().ok_or(BALANCE)?.as_slice() else {
            return Err("Expected exactly one current account balance. Comparison stopped.");
        };
        let balance = amount(&entry["amount"]["value"])?;
        eprintln!("Reading transaction history.");
        let mut history = Url::parse(&format!("{API}/fto-transaction-api/v1/accounts")).unwrap();
        history
            .path_segments_mut()
            .unwrap()
            .extend([id.as_str(), "transactions"]);
        history
            .query_pairs_mut()
            .append_pair("transactionType", "CAV,PENDING")
            .append_pair("metadata", "true");
        let rows = payments(&self.resource(key, history)?)?;
        Snapshot::new(id, balance, rows)
    }
}
