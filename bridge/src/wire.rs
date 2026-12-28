use hoardling::{
    Failure,
    engine::{Account, HistoryScope, Product, ReadError, Reading, Transaction, TransactionDate},
};
use serde::Serialize;
use std::time::UNIX_EPOCH;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Done,
    Session {
        minutes: u16,
    },
    Prompt(&'static str),
    Reading(Box<Snapshot>),
    Service(hoardling::engine::ServiceInfo),
    Action(serde_json::Value),
    Error {
        kind: &'static str,
        message: Failure,
    },
}

#[derive(Serialize)]
pub struct Snapshot {
    received_at_ms: u64,
    product: &'static str,
    currency: &'static str,
    minor_digits: u8,
    balance_minor: i64,
    history: &'static str,
    transactions: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    others: Vec<Snapshot>,
}

#[derive(Serialize)]
struct Row {
    #[serde(skip_serializing_if = "Option::is_none")]
    has_details: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    original_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    simplified_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    card_warning: Option<(String, String)>,
    amount_minor: i64,
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    transaction: Option<Date>,
    booking: Option<Date>,
    accounting: Option<Date>,
    value: Option<Date>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Date {
    Iso(String),
    UnixMillis(i64),
}

impl Reply {
    pub fn stopped(message: Failure) -> Self {
        ReadError::Stopped(message).into()
    }
}

impl From<ReadError> for Reply {
    fn from(error: ReadError) -> Self {
        let (kind, message) = match error {
            ReadError::SignInRequired => ("sign_in_required", "Sign in again to refresh."),
            ReadError::AccountChanged => {
                ("account_changed", "The bank returned a different account.")
            }
            ReadError::Unavailable(message) => ("unavailable", message),
            ReadError::Stopped(message) => ("stopped", message),
        };
        Self::Error { kind, message }
    }
}

impl From<Result<&Reading, ReadError>> for Reply {
    fn from(result: Result<&Reading, ReadError>) -> Self {
        match result {
            Ok(reading) => Self::Reading(Box::new(reading.into())),
            Err(error) => error.into(),
        }
    }
}

impl From<&Reading> for Snapshot {
    fn from(reading: &Reading) -> Self {
        let at = reading
            .received_at
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut snapshot = Self::account(&reading.account, at);
        snapshot.others = reading
            .others
            .iter()
            .map(|account| Self::account(account, at))
            .collect();
        snapshot
    }
}

impl Snapshot {
    fn account(account: &Account, received_at_ms: u64) -> Self {
        Self {
            received_at_ms,
            product: match account.product {
                Product::Current => "current",
                Product::Savings => "savings",
                Product::External => "external",
                Product::LifeInsurance => "life_insurance",
                Product::Retirement => "retirement",
                Product::ShareSavings => "share_savings",
                Product::Securities => "securities",
                Product::Cash => "cash",
                Product::Mortgage => "mortgage",
                Product::ExternalInvestment => "external_investment",
            },
            currency: account.currency.code,
            minor_digits: account.currency.minor_digits,
            balance_minor: account.balance_minor,
            history: match account.scope {
                HistoryScope::ReturnedActivity => "returned_activity",
                HistoryScope::CardsAndAtms => "cards_and_atms",
                HistoryScope::BalanceOnly => "balance_only",
            },
            others: Vec::new(),
            transactions: account.transactions.iter().map(Row::from).collect(),
        }
    }
}

impl From<&Transaction> for Row {
    fn from(row: &Transaction) -> Self {
        let date = |date: &Option<TransactionDate>| {
            date.as_ref().map(|date| match date {
                TransactionDate::Iso(text) => Date::Iso(text.clone()),
                TransactionDate::UnixMillis(millis) => Date::UnixMillis(*millis),
            })
        };
        Self {
            has_details: row.detail.as_ref().map(|_| true),
            original_label: row.original_label.clone(),
            simplified_label: row.simplified_label.clone(),
            card_warning: row.card_warning.clone(),
            amount_minor: row.amount_minor,
            label: row.label.clone(),
            pending: row.pending,
            category: row.category.clone(),
            kind: row.kind.clone(),
            transaction: date(&row.transaction_date),
            booking: date(&row.booking_date),
            accounting: date(&row.accounting_date),
            value: date(&row.value_date),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hoardling::engine::{Account, Currency};
    use serde_json::json;
    use std::time::Duration;

    #[test]
    fn portfolio_omits_all_references_and_marks_balance_only_products() {
        let account = |product| Account {
            reference: "hidden-id".into(),
            product,
            currency: Currency {
                code: "EUR",
                minor_digits: 2,
            },
            balance_minor: 1729,
            scope: HistoryScope::BalanceOnly,
            transactions: vec![],
        };
        let reading = Reading {
            account: account(Product::Current),
            received_at: UNIX_EPOCH + Duration::from_secs(3),
            others: [
                Product::External,
                Product::LifeInsurance,
                Product::Retirement,
                Product::ShareSavings,
                Product::Securities,
                Product::Cash,
                Product::Mortgage,
                Product::ExternalInvestment,
            ]
            .into_iter()
            .map(account)
            .collect(),
        };
        let reply = serde_json::to_value(Reply::from(Ok(&reading))).unwrap();
        assert!(!reply.to_string().contains("hidden-id"));
        let others = reply["reading"]["others"].as_array().unwrap();
        assert_eq!(others.len(), 8);
        for (row, name) in others.iter().zip([
            "external",
            "life_insurance",
            "retirement",
            "share_savings",
            "securities",
            "cash",
            "mortgage",
            "external_investment",
        ]) {
            assert_eq!(row["product"], name);
            assert_eq!(row["balance_minor"], 1729);
            assert_eq!(row["history"], "balance_only");
            assert_eq!(row["received_at_ms"], 3000);
            assert!(row.get("others").is_none());
        }
    }

    #[test]
    fn a_reading_keeps_units_order_and_every_date_form() {
        let row = |label: &str, booking_date| Transaction {
            detail: None,
            original_label: Some("Original".into()),
            simplified_label: Some("Short".into()),
            card_warning: Some(("Pending".into(), "Check later".into())),
            amount_minor: i64::MIN,
            label: label.into(),
            pending: Some(true),
            category: Some("Transport".into()),
            kind: Some("Carte".into()),
            transaction_date: None,
            booking_date,
            accounting_date: None,
            value_date: None,
        };
        let reading = Reading {
            others: Vec::new(),
            received_at: UNIX_EPOCH + Duration::from_millis(1_234),
            account: Account {
                reference: "private-reference".into(),
                product: Product::Savings,
                currency: Currency {
                    code: "JPY",
                    minor_digits: 0,
                },
                balance_minor: i64::MAX,
                scope: HistoryScope::CardsAndAtms,
                transactions: vec![
                    row("b", Some(TransactionDate::UnixMillis(-5))),
                    row("a", Some(TransactionDate::Iso("2026-12-01".into()))),
                ],
            },
        };
        let reply = serde_json::to_value(Reply::from(Ok(&reading))).unwrap();
        assert!(!reply.to_string().contains("private-reference"));
        let reading = &reply["reading"];
        assert_eq!(reading["received_at_ms"], 1_234);
        assert_eq!(reading["minor_digits"], 0);
        assert_eq!(reading["balance_minor"], i64::MAX);
        assert_eq!(reading["history"], "cards_and_atms");
        let rows = &reading["transactions"];
        assert_eq!(rows[0]["amount_minor"], i64::MIN);
        assert_eq!(rows[0]["pending"], true);
        assert_eq!(rows[0]["kind"], "Carte");
        assert_eq!(rows[0]["category"], "Transport");
        assert_eq!(rows[0]["original_label"], "Original");
        assert_eq!(rows[0]["simplified_label"], "Short");
        assert_eq!(rows[0]["card_warning"], json!(["Pending", "Check later"]));
        assert_eq!(rows[0]["booking"], json!(-5));
        assert_eq!(rows[1]["booking"], json!("2026-12-01"));
        assert_eq!(rows[1]["value"], json!(null));
    }

    #[test]
    fn session_estimate_only_discloses_the_duration() {
        let reply = serde_json::to_value(Reply::Session { minutes: 27 }).unwrap();
        assert_eq!(reply, json!({"session":{"minutes":27}}));
    }

    #[test]
    fn a_changed_account_is_reported() {
        let reply = serde_json::to_value(Reply::from(ReadError::AccountChanged)).unwrap();
        assert_eq!(reply["error"]["kind"], "account_changed");
    }
}
