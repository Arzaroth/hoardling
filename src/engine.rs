use crate::Failure;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Currency {
    pub code: &'static str,
    pub minor_digits: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Current,
    Savings,
    External,
    LifeInsurance,
    Retirement,
    ShareSavings,
    Securities,
    Cash,
    Mortgage,
    ExternalInvestment,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HistoryScope {
    ReturnedActivity,
    CardsAndAtms,
    BalanceOnly,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum TransactionDate {
    Iso(String),
    UnixMillis(i64),
}

pub struct Transaction {
    pub amount_minor: i64,
    pub label: String,
    pub transaction_date: Option<TransactionDate>,
    pub booking_date: Option<TransactionDate>,
    pub accounting_date: Option<TransactionDate>,
    pub value_date: Option<TransactionDate>,
}

pub struct Account {
    pub reference: String,
    pub product: Product,
    pub currency: Currency,
    pub balance_minor: i64,
    pub scope: HistoryScope,
    pub transactions: Vec<Transaction>,
}

pub struct Reading {
    pub account: Account,
    pub others: Vec<Account>,
    pub received_at: SystemTime,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    SignInRequired,
    AccountChanged,
    Unavailable(Failure),
    Stopped(Failure),
}

impl Reading {
    pub fn accounts(&self) -> impl Iterator<Item = &Account> {
        std::iter::once(&self.account).chain(&self.others)
    }

    pub(crate) fn matches(&self, accounts: &[Account]) -> bool {
        accounts.len() == 1 + self.others.len()
            && self.accounts().zip(accounts).all(|(a, b)| {
                a.reference == b.reference && a.product == b.product && a.currency == b.currency
            })
    }
}

type Reader<'a> = dyn FnMut(Option<&Reading>) -> Result<Vec<Account>, ReadError> + 'a;

pub struct Connection<'a> {
    provider_id: &'static str,
    reader: Option<Box<Reader<'a>>>,
    last: Option<Reading>,
}

impl<'a> Connection<'a> {
    pub fn new(
        provider_id: &'static str,
        mut read: impl FnMut(Option<&str>) -> Result<Account, ReadError> + 'a,
    ) -> Self {
        Self::portfolio(provider_id, move |previous| {
            read(previous.map(|r| r.account.reference.as_str())).map(|account| vec![account])
        })
    }

    pub(crate) fn portfolio(
        provider_id: &'static str,
        read: impl FnMut(Option<&Reading>) -> Result<Vec<Account>, ReadError> + 'a,
    ) -> Self {
        Self {
            provider_id,
            reader: Some(Box::new(read)),
            last: None,
        }
    }

    pub fn provider_id(&self) -> &'static str {
        self.provider_id
    }

    pub fn cached(&self) -> Option<&Reading> {
        self.last.as_ref()
    }

    pub fn refresh(&mut self) -> Result<&Reading, ReadError> {
        let reader = self.reader.as_mut().ok_or(ReadError::SignInRequired)?;
        let previous = self.last.as_ref();
        let mut accounts = match reader(previous) {
            Ok(account) => account,
            Err(error) => {
                if !matches!(error, ReadError::Unavailable(_)) {
                    self.reader = None;
                }
                return Err(error);
            }
        };
        if accounts.is_empty()
            || accounts.iter().any(|a| a.reference.trim().is_empty())
            || previous.is_some_and(|last| !last.matches(&accounts))
        {
            self.reader = None;
            return Err(ReadError::AccountChanged);
        }
        Ok(self.last.insert(Reading {
            account: accounts.remove(0),
            others: accounts,
            received_at: SystemTime::now(),
        }))
    }

    pub fn disconnect(&mut self) {
        self.reader = None;
        self.last = None;
    }
}
