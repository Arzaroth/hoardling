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

pub struct TransactionDetail(pub(crate) String);

pub struct Transaction {
    pub original_label: Option<String>,
    pub simplified_label: Option<String>,
    pub card_warning: Option<(String, String)>,
    pub detail: Option<TransactionDetail>,
    pub amount_minor: i64,
    pub label: String,
    pub pending: Option<bool>,
    pub category: Option<String>,
    pub kind: Option<String>,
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

#[derive(Default, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransferTiming {
    #[default]
    Standard,
    Instant,
    Calendar {
        date: String,
        period: Option<Period>,
    },
}

#[derive(Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Period {
    Monthly,
    Quarterly,
    Biannual,
    Yearly,
}

#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    DocumentCode {
        version: u64,
        index: usize,
        challenge: u64,
        code: Option<String>,
    },
    CardPurchases {
        selection: u64,
    },
    VirtualCard {
        version: u64,
        index: usize,
        reveal: bool,
    },
    GenerateReceipt {
        review: u64,
    },
    CheckReceipt {
        ticket: u64,
    },
    TransactionDetails {
        account: usize,
        index: usize,
        received_at_ms: u64,
    },
    Debits {
        account: usize,
        creditor: Option<String>,
        mandate: Option<String>,
        minimum: u32,
        maximum: u32,
    },
    Statements {
        kind: Option<String>,
        account: usize,
        start: String,
        end: String,
    },
    Purposes,
    PrepareTransfer {
        version: u64,
        source: usize,
        target: usize,
        minor: i64,
        reference: String,
        purpose: Option<String>,
        #[serde(default)]
        timing: TransferTiming,
    },
    CardSources,
    PrepareCard {
        version: u64,
        index: usize,
        minor: i64,
        months: u8,
    },
    Submit {
        review: u64,
    },
    Discard,
    Approval,
    RequestOperationCode {
        review: u64,
        index: usize,
    },
    ConfirmOperationCode {
        review: u64,
        code: String,
    },
    WithdrawApproval {
        review: u64,
    },
    OrderStatus,
    Reveal,
    Reconciled,

    Attachment {
        version: u64,
        index: usize,
        file: usize,
    },
    Compose {
        version: u64,
        index: usize,
        input: String,
        files: Vec<(String, String)>,
    },
    Mailbox {
        page: u32,
        unread: bool,
    },
    Archive {
        account: usize,
        start: String,
        end: String,
    },
    History {
        account: usize,
        start: String,
        end: String,
        format: String,
    },
    Open {
        page: String,
        #[serde(default)]
        account: usize,
    },
    Select {
        version: u64,
        index: usize,
    },
    Review {
        version: u64,
        index: usize,
        input: String,
    },
    Confirm {
        version: u64,
    },
    ReplaceBeneficiaryName {
        review: u64,
    },
    Verify {
        version: u64,
        source: usize,
        target: usize,
    },
}

pub enum ServiceQuery {
    CardStatus {
        account: usize,
    },
    Cards,
    VirtualCards,
    VirtualActivity,
    Alerts,
    Forecast {
        account: usize,
    },
    AccountDetails,
    Messages,
    Requests,
    Directory,
    Limits {
        version: u64,
        source: usize,
        target: usize,
    },
}

#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceInfo {
    ActiveCard(bool),
    Report(Vec<ReportRow>),
    Directory {
        version: u64,
        partial: bool,
        sources: Vec<TransferSource>,
    },
    Limits(Vec<TransferLimit>),
}

#[derive(serde::Serialize)]
pub struct ReportRow {
    pub title: String,
    pub ending: Option<String>,
    pub fields: Vec<(String, String)>,
    pub amounts: Vec<(String, i64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchases: Option<u64>,
}

#[derive(PartialEq, serde::Serialize)]
pub struct TransferLimit {
    pub message: Option<String>,
    pub kind: &'static str,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
    pub inactive: bool,
}

#[derive(serde::Serialize)]
pub struct TransferSource {
    pub balance: Option<i64>,
    pub label: String,
    pub recipients: Vec<Recipient>,
}

#[derive(serde::Serialize)]
pub struct Recipient {
    pub own_account: bool,
    pub owner: Option<String>,
    pub nickname: Option<String>,
    pub bic: Option<String>,
    pub activation: Option<String>,
    pub can_check_limits: bool,
    pub active: Option<bool>,
    pub ending: Option<String>,
    pub label: String,
    pub bank: Option<String>,
}

pub(crate) trait Reader {
    fn session_minutes(&self) -> Option<u16> {
        None
    }

    fn read(&mut self, previous: Option<&Reading>) -> Result<Vec<Account>, ReadError>;

    fn action(
        &mut self,
        _action: Action,
        _reading: Option<&Reading>,
    ) -> Result<serde_json::Value, ReadError> {
        Err(ReadError::Unavailable("Service unavailable."))
    }

    fn service_info(
        &mut self,
        _query: ServiceQuery,
        _reading: Option<&Reading>,
    ) -> Result<ServiceInfo, ReadError> {
        Err(ReadError::Unavailable("Transfer accounts unavailable."))
    }
}

struct Single<F>(F);

impl<F: FnMut(Option<&str>) -> Result<Account, ReadError>> Reader for Single<F> {
    fn read(&mut self, previous: Option<&Reading>) -> Result<Vec<Account>, ReadError> {
        (self.0)(previous.map(|r| r.account.reference.as_str())).map(|account| vec![account])
    }
}

pub struct Connection<'a> {
    provider_id: &'static str,
    reader: Option<Box<dyn Reader + 'a>>,
    last: Option<Reading>,
}

impl<'a> Connection<'a> {
    pub fn new(
        provider_id: &'static str,
        read: impl FnMut(Option<&str>) -> Result<Account, ReadError> + 'a,
    ) -> Self {
        Self::portfolio(provider_id, Single(read))
    }

    pub(crate) fn portfolio(provider_id: &'static str, read: impl Reader + 'a) -> Self {
        Self {
            provider_id,
            reader: Some(Box::new(read)),
            last: None,
        }
    }

    pub fn provider_id(&self) -> &'static str {
        self.provider_id
    }

    pub fn session_minutes(&self) -> Option<u16> {
        self.reader.as_ref()?.session_minutes()
    }

    pub fn cached(&self) -> Option<&Reading> {
        self.last.as_ref()
    }

    pub fn action(&mut self, action: Action) -> Result<serde_json::Value, ReadError> {
        let result = self
            .reader
            .as_mut()
            .ok_or(ReadError::SignInRequired)?
            .action(action, self.last.as_ref());
        if matches!(
            result,
            Err(ReadError::SignInRequired | ReadError::AccountChanged | ReadError::Stopped(_))
        ) {
            self.reader = None;
        }
        result
    }

    pub fn service_info(&mut self, query: ServiceQuery) -> Result<ServiceInfo, ReadError> {
        let result = self
            .reader
            .as_mut()
            .ok_or(ReadError::SignInRequired)?
            .service_info(query, self.last.as_ref());
        if result
            .as_ref()
            .is_err_and(|e| !matches!(e, ReadError::Unavailable(_)))
        {
            self.reader = None;
        }
        result
    }

    pub fn refresh(&mut self) -> Result<&Reading, ReadError> {
        let reader = self.reader.as_mut().ok_or(ReadError::SignInRequired)?;
        let previous = self.last.as_ref();
        let mut accounts = match reader.read(previous) {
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
