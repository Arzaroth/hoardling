use super::*;
use crate::engine::Product as AccountKind;

pub(super) const UNVERIFIED: Failure = "Fortuneo could not verify both accounts for this transfer. Refresh your accounts and review again.";

#[derive(Clone, PartialEq)]
struct Entry {
    kind: String,
    name: String,
    id: String,
}

impl Entry {
    fn select(value: &Value, reading: &Reading) -> Option<Self> {
        let kind = label(&value["type"])?;
        let expected = match kind.as_str() {
            "current-account" => AccountKind::Current,
            "a-savings-account"
            | "plus-savings-account"
            | "eco-savings-account"
            | "youth-savings-account" => AccountKind::Savings,
            _ => return None,
        };
        let id = label(&value["id"])?;
        let mut accounts = reading.accounts().filter(|a| a.reference == id);
        let account = accounts.next()?;
        if accounts.next().is_some()
            || account.product != expected
            || account.currency.code != "EUR"
            || value["provider"] != "ACC"
            || value["id"] != id
            || value["type"] != kind
            || (!value["active"].is_null() && value["active"] != true)
        {
            return None;
        }
        Some(Self {
            kind,
            name: label(&value["label"])?,
            id,
        })
    }

    fn matches(&self, value: &Value) -> bool {
        value["type"] == self.kind
            && value["id"] == self.id
            && value["provider"] == "ACC"
            && label(&value["label"]).as_ref() == Some(&self.name)
            && (value["active"].is_null() || value["active"] == true)
            && (value["alertMessages"].is_null()
                || value["alertMessages"].as_array().is_some_and(Vec::is_empty))
    }

    fn ending(&self, accounts: &[Value]) -> Option<String> {
        let mut matches = accounts.iter().filter(|a| a["id"] == self.id);
        let row = matches.next()?;
        if matches.next().is_some()
            || row["productType"] != self.kind
            || row["currency"] != "EUR"
            || row["visible"] != true
            || row["restricted"] != false
            || row["status"] != "OK"
            || row["pendingForFirstCredit"] != false
            || !row["associatedUsers"]
                .as_array()?
                .iter()
                .any(|u| u["isMe"] == true && u["role"] == "main")
        {
            return None;
        }
        reports::ending(&row["maskedAccountNumber"])
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct Route {
    debit: Entry,
    credit: Entry,
}

impl Route {
    pub(super) fn select(from: &Value, to: &Value, reading: &Reading) -> Option<Self> {
        let debit = Entry::select(from, reading)?;
        let credit = Entry::select(to, reading)?;
        (debit.id != credit.id
            && (debit.kind == "current-account" || credit.kind == "current-account"))
            .then_some(Self { debit, credit })
    }

    pub(super) fn allows(&self, timing: &str) -> bool {
        timing == "standard" || timing == "scheduled" && self.debit.kind == "current-account"
    }

    pub(super) fn matches(&self, from: &Value, to: &Value) -> bool {
        self.debit.matches(from) && self.credit.matches(to)
    }

    pub(super) fn order_matches(&self, order: &Value) -> bool {
        order["sourceProduct"]["type"] == self.debit.kind
            && order["targetProduct"]["type"] == self.credit.kind
    }

    pub(super) fn confirm(&self, reader: &mut WebReader) -> Result<(String, String)> {
        let req = reader
            .session
            .client
            .get(format!("{API}/account-api/v2/accounts"))
            .header("apikey", &reader.key);
        let data = reader.session.json(req)?;
        let accounts = data.as_array().ok_or(UNVERIFIED)?;
        let debit = self.debit.ending(accounts).ok_or(UNVERIFIED)?;
        let credit = self.credit.ending(accounts).ok_or(UNVERIFIED)?;
        if debit == credit && self.debit.name == self.credit.name {
            return Err(UNVERIFIED);
        }
        Ok((
            format!("{} · •••• {debit}", self.debit.name),
            format!("{} · •••• {credit}", self.credit.name),
        ))
    }
}
