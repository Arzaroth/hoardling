use super::{API, CHALLENGE, Result, Session};
use crate::{
    Snapshot, cents,
    engine::{Account, Currency, HistoryScope, Product, Reading, Transaction, TransactionDate},
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::{blocking::RequestBuilder, header::HeaderValue};
use scraper::{Html, Selector};
use serde_json::{Value, json};
use std::collections::HashSet;
use time::{
    Date, OffsetDateTime, PrimitiveDateTime, format_description::well_known::Rfc3339,
    macros::format_description,
};
use url::Url;

const EQUIPMENT: &str = "query Equipment { equipment { banking { current { accounts { id balance { amount currency } } } } } }";
const PORTFOLIO: &str = r#"query Equipment {
    equipment {
        banking {
            current { accounts { id balance { amount currency } } }
            savings { accounts { id balance { amount currency } } }
            external { accounts { id balance { amount currency } } }
        }
        financialPortfolio {
            lifeInsurance { accounts { id balance { amount currency } } }
            retirementSavingsPlan { accounts { id balance { amount currency } } }
            shareSavingsPlan { accounts { id balance { amount currency } } }
            ordinarySecurities { accounts { id balance { amount currency } } }
            cash { accounts { id balance { amount currency } } }
            mortgages { accounts { id balance: remainingCapital { amount currency } } }
            external { accounts { id balance { amount currency } } }
        }
    }
}"#;
pub(super) const APP_MAX_PAGES: usize = 64;
pub(super) const EXPANDS: &str = concat!(
    "BOOKED_TRANSACTION,LABELS,MERCHANT_METADATA,MARKETING_METADATA,",
    "PRODUCT_CONTEXT,SCHEDULED_TRANSACTION,INITIATED_TRANSACTION",
);
const SELECTION: &str = "Expected exactly one current account in the modern account list.";
const ID: &str = "Missing or invalid current account identifier.";
const PARTIAL: &str = "Fortuneo returned incomplete account information. No comparison made.";
const CONTINUATION: &str = "Cannot compare a partial page of transaction history.";
const MAX_PAGES: usize = 16;
const BALANCE: &str = "No recognized EUR balance.";
const HISTORY: &str = "Missing transactions array in the transaction response. No comparison made.";
const MONEY: &str = "Missing or invalid amount.";

#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct Payment {
    transaction: Option<TransactionDate>,
    booking: Option<TransactionDate>,
    accounting: Option<TransactionDate>,
    value: Option<TransactionDate>,
    labels: [Option<String>; 3],
    pending: Option<bool>,
    category: Option<String>,
    kind: Option<String>,
    amount: i64,
}

fn amount(value: &Value) -> Result<i64> {
    match value {
        Value::String(s) => cents(s),
        Value::Number(n) => cents(&n.to_string()),
        _ => Err(MONEY),
    }
}

pub(super) fn valid_date(text: &str) -> bool {
    if text.len() == 10 {
        return Date::parse(text, format_description!("[year]-[month]-[day]")).is_ok();
    }
    OffsetDateTime::parse(text, &Rfc3339).is_ok()
        || PrimitiveDateTime::parse(text, format_description!(
            "[year]-[month]-[day]T[hour]:[minute][optional [:[second][optional [.[subsecond]]]]]"
        )).is_ok()
        || OffsetDateTime::parse(text, format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second][optional [.[subsecond]]][offset_hour sign:mandatory][offset_minute]"
        )).is_ok()
}

fn date(field: &Value, error: &'static str) -> Result<Option<TransactionDate>> {
    match field {
        Value::Null => Ok(None),
        Value::String(s) if s.trim().is_empty() => Ok(None),
        Value::String(s) if valid_date(s) => Ok(Some(TransactionDate::Iso(s.clone()))),
        Value::Number(n) => {
            let millis = n.as_i64().ok_or(error)?;
            OffsetDateTime::from_unix_timestamp_nanos(i128::from(millis) * 1_000_000)
                .map_err(|_| error)?;
            Ok(Some(TransactionDate::UnixMillis(millis)))
        }
        _ => Err(error),
    }
}

fn card_warning(value: &Value) -> Option<(String, String)> {
    let title = super::transfers::label(&value["title"])?;
    let message = super::transfers::label(&value["message"])?;
    Some((title, message))
}

fn payment_rows(list: &[Value]) -> Result<Vec<Payment>> {
    let mut rows = Vec::with_capacity(list.len());
    for line in list {
        if !line.is_object() {
            return Err("Expected a transaction object in the history list.");
        }
        let label = &line["label"];
        let labels = [
            label["originalLabel"].as_str(),
            label["simplifiedLabel"].as_str(),
            label["label"].as_str().or_else(|| label.as_str()),
        ]
        .map(|text| text.filter(|s| !s.trim().is_empty()).map(str::to_owned));
        if labels.iter().all(Option::is_none) {
            return Err("Transaction has no recognized nonempty label.");
        }
        let transaction = date(
            &line["transactionDate"],
            "Unsupported transactionDate format.",
        )?;
        let booking = date(&line["bookingDate"], "Unsupported bookingDate format.")?;
        let accounting = date(
            &line["accountingDate"],
            "Unsupported accountingDate format.",
        )?;
        let value = date(&line["valueDate"], "Unsupported valueDate format.")?;
        if transaction.is_none() && booking.is_none() && accounting.is_none() && value.is_none() {
            return Err("Transaction has no date in any supported field.");
        }
        if let Some(currency) = line["amount"].get("currency")
            && currency != "EUR"
        {
            return Err("Unsupported transaction currency.");
        }
        rows.push(Payment {
            transaction,
            booking,
            accounting,
            value,
            labels,
            pending: line["coming"].as_bool(),
            category: super::transfers::label(&line["metadata"]["category"]["label"]),
            kind: super::transfers::label(&line["description"]["type"]),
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

fn equipment_data(body: &Value) -> Result<&Value> {
    if body.get("hasNext").is_some_and(|flag| flag != false)
        || body.get("incremental").is_some()
        || body.get("pending").is_some()
    {
        return Err(PARTIAL);
    }
    Ok(&body["data"]["equipment"])
}

fn current_account(body: &Value) -> Result<(String, i64)> {
    let accounts = equipment_data(body)?["banking"]["current"]["accounts"]
        .as_array()
        .ok_or(SELECTION)?;
    let [account] = accounts.as_slice() else {
        return Err(SELECTION);
    };
    account_balance(account)
}

fn account_balance(account: &Value) -> Result<(String, i64)> {
    let id = account["id"].as_str().ok_or(ID)?;
    if id.is_empty()
        || id.len() > 512
        || matches!(id, "." | "..")
        || !id.bytes().all(|c| c.is_ascii_graphic())
        || id.contains(['/', '\\', '%', '?', '#'])
    {
        return Err(ID);
    }
    let balance = &account["balance"];
    if balance["currency"] != "EUR" {
        return Err(BALANCE);
    }
    Ok((id.to_owned(), amount(&balance["amount"])?))
}

fn portfolio_accounts(body: &Value) -> Result<Vec<Account>> {
    let data = equipment_data(body)?;
    let banking = &data["banking"];
    let investments = &data["financialPortfolio"];
    let mut accounts = Vec::new();
    let mut seen = HashSet::new();
    for (group, kind, product) in [
        (banking, "current", Product::Current),
        (banking, "savings", Product::Savings),
        (banking, "external", Product::External),
        (investments, "lifeInsurance", Product::LifeInsurance),
        (investments, "retirementSavingsPlan", Product::Retirement),
        (investments, "shareSavingsPlan", Product::ShareSavings),
        (investments, "ordinarySecurities", Product::Securities),
        (investments, "cash", Product::Cash),
        (investments, "mortgages", Product::Mortgage),
        (investments, "external", Product::ExternalInvestment),
    ] {
        if group[kind].is_null() {
            continue;
        }
        let list = group[kind]["accounts"].as_array().ok_or(PARTIAL)?;
        let first = accounts.len();
        for row in list {
            let (reference, balance_minor) = account_balance(row)?;
            if !seen.insert(reference.clone()) {
                return Err(PARTIAL);
            }
            accounts.push(Account {
                reference,
                product,
                currency: Currency {
                    code: "EUR",
                    minor_digits: 2,
                },
                balance_minor,
                scope: HistoryScope::BalanceOnly,
                transactions: Vec::new(),
            });
        }
        accounts[first..].sort_by(|a, b| a.reference.cmp(&b.reference));
    }
    if accounts.is_empty() {
        return Err("No supported accounts were returned.");
    }
    Ok(accounts)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum HistoryFormat {
    List,
    Paged,
}

const ACCOUNT_ID_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

impl HistoryFormat {
    fn url(self, id: &str) -> Url {
        let version = match self {
            Self::List => "v1",
            Self::Paged => "v2",
        };
        let id = utf8_percent_encode(id, ACCOUNT_ID_ENCODE_SET);
        let mut url = Url::parse(API).unwrap();
        url.set_path(&format!(
            "/fto-transaction-api/{version}/accounts/{id}/transactions"
        ));
        url.query_pairs_mut()
            .append_pair("transactionType", "CAV,PENDING")
            .append_pair("metadata", "true");
        if self == Self::Paged {
            url.query_pairs_mut()
                .append_pair("breakDownLevel", "TRANSACTIONS")
                .append_pair("state", "INITIATED,RESERVED,PENDING,PREBOOKED,BOOKED")
                .append_pair("expands", EXPANDS)
                .append_pair("family", "CARD_PAYMENT_IMM,CARD_REFUND_IMM,ATM_WITHDRAWAL");
        }
        url
    }
}

impl Session<'_> {
    fn read_json<T>(
        &mut self,
        request: RequestBuilder,
        decode: impl FnOnce(&Value) -> Result<T>,
    ) -> Result<T> {
        let body = self.json(request)?;
        decode(&body).inspect_err(|_| self.retain_session = true)
    }

    pub(super) fn history_format(&mut self) -> Result<HistoryFormat> {
        self.read_json(
            self.client
                .get(format!("{API}/flag-bff/flags/RESTIT_SOLDE_DISTRI")),
            |reply| match reply["enabled"].as_bool() {
                Some(true) => Ok(HistoryFormat::Paged),
                Some(false) => Ok(HistoryFormat::List),
                None => Err("Fortuneo did not specify a supported history format."),
            },
        )
    }

    fn payments(
        &mut self,
        key: &HeaderValue,
        id: &str,
        format: HistoryFormat,
        max_pages: usize,
    ) -> Result<Vec<Payment>> {
        eprintln!("Reading transaction history.");
        self.transaction_pages(key, format.url(id), format, max_pages, payment_rows)
    }

    pub(super) fn transaction_pages<T>(
        &mut self,
        key: &HeaderValue,
        base: Url,
        format: HistoryFormat,
        max_pages: usize,
        decode: impl Fn(&[Value]) -> Result<Vec<T>>,
    ) -> Result<Vec<T>> {
        let mut url = base.clone();
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        for _ in 0..max_pages {
            let cursor = self.read_json(self.client.get(url).header("apikey", key), |body| {
                let list = match (body, format) {
                    (Value::Array(list), HistoryFormat::List) => list,
                    _ => body["transactions"].as_array().ok_or(HISTORY)?,
                };
                rows.extend(decode(list)?);
                let cursor = match &body["nextCursor"] {
                    Value::Null => return Ok(None),
                    Value::String(value) if !value.trim().is_empty() && value.len() <= 2048 => {
                        value.clone()
                    }
                    Value::Number(n) if n.is_u64() => n.to_string(),
                    _ => return Err(CONTINUATION),
                };
                if format != HistoryFormat::Paged || list.is_empty() || !seen.insert(cursor.clone())
                {
                    return Err(CONTINUATION);
                }
                Ok(Some(cursor))
            })?;
            let Some(cursor) = cursor else {
                return Ok(rows);
            };
            url = base.clone();
            url.query_pairs_mut().append_pair("nextCursor", &cursor);
        }
        Err("History page limit reached. No comparison made.")
    }

    pub(super) fn read(
        &mut self,
        key: &HeaderValue,
        format: HistoryFormat,
        previous: Option<&Snapshot<Payment>>,
    ) -> Result<Snapshot<Payment>> {
        let (id, balance) = self.balance(key)?;
        if let Some(first) = previous {
            first.check_account(&id)?;
        }
        let rows = self.payments(key, &id, format, MAX_PAGES)?;
        Snapshot::new(id, balance, rows)
    }

    pub(super) fn portfolio(
        &mut self,
        key: &HeaderValue,
        previous: Option<&Reading>,
    ) -> Result<Vec<Account>> {
        let format = self.history_format()?;
        let mut accounts = self.equipment(key, PORTFOLIO, portfolio_accounts)?;
        if previous.is_some_and(|last| !last.matches(&accounts)) {
            return Err(crate::DIFFERENT);
        }
        for account in &mut accounts {
            if !matches!(account.product, Product::Current | Product::Savings) {
                continue;
            }
            account.scope = match format {
                HistoryFormat::List => HistoryScope::ReturnedActivity,
                HistoryFormat::Paged => HistoryScope::CardsAndAtms,
            };
            let id = &account.reference;
            account.transactions =
                self.transaction_pages(key, format.url(id), format, APP_MAX_PAGES, |list| {
                    Ok(payment_rows(list)?
                        .into_iter()
                        .zip(list)
                        .map(|(row, item)| {
                            let [original, simplified, display] = row.labels;
                            let label = display
                                .or_else(|| simplified.clone())
                                .or_else(|| original.clone())
                                .expect("validated label");
                            let other = |s: Option<String>| {
                                s.and_then(|v| super::transfers::label(&Value::String(v)))
                                    .filter(|v| v != label.trim())
                            };
                            let original_label = other(original);
                            let simplified_label =
                                other(simplified).filter(|v| Some(v) != original_label.as_ref());
                            Transaction {
                                original_label,
                                simplified_label,
                                card_warning: card_warning(&item["cardOperationWarning"]),
                                detail: detail_reference(id, item),
                                amount_minor: row.amount,
                                label,
                                pending: row.pending,
                                category: row.category,
                                kind: row.kind,
                                transaction_date: row.transaction,
                                booking_date: row.booking,
                                accounting_date: row.accounting,
                                value_date: row.value,
                            }
                        })
                        .collect())
                })?;
        }
        Ok(accounts)
    }

    fn balance(&mut self, key: &HeaderValue) -> Result<(String, i64)> {
        eprintln!("Reading the current account and balance.");
        self.equipment(key, EQUIPMENT, current_account)
    }

    fn equipment<T>(
        &mut self,
        key: &HeaderValue,
        query: &str,
        decode: impl FnOnce(&Value) -> Result<T>,
    ) -> Result<T> {
        let request = self
            .client
            .post(format!("{API}/account-items-bff/graphql"))
            .header("apikey", key)
            .json(&json!({"operationName":"Equipment", "variables":{}, "query":query}));
        self.read_json(request, decode)
    }
}

fn detail_reference(account: &str, item: &Value) -> Option<crate::engine::TransactionDetail> {
    let valid = |id: &str| {
        !id.is_empty()
            && id.len() <= 512
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    };
    let id = item["originalOperationId"].as_str()?;
    if !valid(account) || !valid(id) {
        return None;
    }
    let href = item["href"].as_str()?.strip_prefix('/')?;
    let path = match item["description"]["transactionCategory"].as_str()? {
        "CARD" => {
            let (_, date) = href.split_once("?date=")?;
            if date.len() != 10 || !valid_date(date) {
                return None;
            }
            format!("card-api/v1/accounts/{account}/cards-transactions/{id}?date={date}")
        }
        "VIRT" => format!("payment-request/v1/accounts/{account}/payments/{id}/details"),
        _ => return None,
    };
    (path == href).then_some(crate::engine::TransactionDetail(path))
}
