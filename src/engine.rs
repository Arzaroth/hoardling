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
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HistoryScope {
    ReturnedActivity,
    CardsAndAtms,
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
    pub received_at: SystemTime,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    SignInRequired,
    AccountChanged,
    Unavailable(Failure),
    Stopped(Failure),
}

type Reader<'a> = dyn FnMut(Option<&str>) -> Result<Account, ReadError> + 'a;

pub struct Connection<'a> {
    provider_id: &'static str,
    reader: Option<Box<Reader<'a>>>,
    last: Option<Reading>,
}

impl<'a> Connection<'a> {
    pub fn new(
        provider_id: &'static str,
        read: impl FnMut(Option<&str>) -> Result<Account, ReadError> + 'a,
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
        let previous = self.last.as_ref().map(|reading| &reading.account);
        let account = match reader(previous.map(|a| a.reference.as_str())) {
            Ok(account) => account,
            Err(error) => {
                if !matches!(error, ReadError::Unavailable(_)) {
                    self.reader = None;
                }
                return Err(error);
            }
        };
        if account.reference.trim().is_empty()
            || previous.is_some_and(|a| {
                a.reference != account.reference
                    || a.currency != account.currency
                    || a.product != account.product
            })
        {
            self.reader = None;
            return Err(ReadError::AccountChanged);
        }
        Ok(self.last.insert(Reading {
            account,
            received_at: SystemTime::now(),
        }))
    }

    pub fn disconnect(&mut self) {
        self.reader = None;
        self.last = None;
    }
}
