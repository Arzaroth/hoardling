#![forbid(unsafe_code)]

pub mod engine;
pub mod fortuneo;
#[cfg(test)]
mod terminal;

#[path = "fortuneo/legacy.rs"]
mod legacy;
pub mod provider;

use regex::Regex;
use std::sync::LazyLock;

pub type Failure = &'static str;
const MONEY: &str = "Expected a euro amount such as 1234,56.";
const HISTORY: &str = "History returned no rows. Cannot verify repeatability.";
const DIFFERENT: &str = "Account changed. Start over to compare the same account.";
const CHANGED: &str = "Balance or returned transactions changed between reads.";

static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([+-]?)[ ]?([0-9]{1,14}|[0-9]{1,3}(?: [0-9]{3}){1,4})(?:[,.]([0-9]{1,2}))?$")
        .unwrap()
});

fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('−', "-")
}

pub fn cents(text: &str) -> Result<i64, Failure> {
    let normalized = normalize(text);
    let digits = NUMBER.captures(&normalized).ok_or(MONEY)?;
    let whole = digits[2]
        .replace(' ', "")
        .parse::<i64>()
        .map_err(|_| MONEY)?;
    let fraction = digits.get(3).map_or(0, |digits| {
        let part = digits.as_str().parse::<i64>().unwrap();
        if digits.len() == 1 { part * 10 } else { part }
    });
    let total = whole * 100 + fraction;
    Ok(if &digits[1] == "-" { -total } else { total })
}

#[derive(PartialEq, Eq)]
pub struct Snapshot<Row = (String, String, i64)> {
    account: String,
    balance: i64,
    rows: Vec<Row>,
}

impl<Row: Ord> Snapshot<Row> {
    pub fn new(account: String, balance: i64, mut rows: Vec<Row>) -> Result<Self, Failure> {
        if rows.is_empty() {
            return Err(HISTORY);
        }
        rows.sort();
        Ok(Self {
            account,
            balance,
            rows,
        })
    }

    pub fn matches_balance(&self, expected: i64) -> bool {
        self.balance == expected
    }

    pub fn count(&self) -> usize {
        self.rows.len()
    }

    pub fn check_account(&self, reference: &str) -> Result<(), Failure> {
        if self.account != reference {
            return Err(DIFFERENT);
        }
        Ok(())
    }

    pub fn compare(&self, next: &Self) -> Result<(), Failure> {
        self.check_account(&next.account)?;
        if self != next {
            return Err(CHANGED);
        }
        Ok(())
    }
}
