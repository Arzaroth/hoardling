use super::*;
use crate::terminal::input;
use hoardling::{
    Snapshot,
    provider::{Info, Question, compare_reads},
};

struct SyntheticSavings {
    info: &'static Info,
    reads: usize,
}

const SAVINGS: Info = Info {
    id: "savings",
    name: "Synthetic Savings",
    help: "Test-only, no saved sessions.",
    forget: None,
};

impl Provider for SyntheticSavings {
    fn info(&self) -> &'static Info {
        self.info
    }

    fn connect(&mut self, _: &mut Ask<'_>) -> Result<hoardling::engine::Connection<'_>, Failure> {
        use hoardling::engine::{Account, Connection, Currency, HistoryScope, Product};
        Ok(Connection::new(self.info.id, |_| {
            self.reads += 1;
            Ok(Account {
                reference: "synthetic-savings".into(),
                product: Product::Savings,
                currency: Currency {
                    code: "JPY",
                    minor_digits: 0,
                },
                balance_minor: 20,
                scope: HistoryScope::ReturnedActivity,
                transactions: vec![],
            })
        }))
    }

    fn probe(&mut self, options: Options, ask: &mut Ask<'_>) -> Result<usize, Failure> {
        compare_reads(
            |previous| {
                self.reads += 1;
                if let Some(first) = previous {
                    first.check_account("synthetic-savings")?;
                }
                let mut entries = vec![40, -10, -10];
                if previous.is_some() {
                    entries.reverse();
                }
                Snapshot::new("synthetic-savings".into(), 20, entries)
            },
            || {
                if !options.verify_balance {
                    return Ok(None);
                }
                let text = ask(Question::Hidden("Expected minor units: "))?;
                text.parse()
                    .map(Some)
                    .map_err(|_| "Invalid expected amount.")
            },
        )
    }
}

fn args(text: &str) -> Vec<OsString> {
    text.split_whitespace().map(OsString::from).collect()
}

#[test]
fn a_second_provider_can_verify_savings_without_a_login_or_http() {
    let mut savings = SyntheticSavings {
        info: &SAVINGS,
        reads: 0,
    };
    let mut prompts = 0;
    const OTHER: Info = Info {
        id: "other",
        ..SAVINGS
    };
    let mut other = SyntheticSavings {
        info: &OTHER,
        reads: 0,
    };
    let status = execute(
        &args("--live savings --verify-balance"),
        &mut [&mut other, &mut savings],
        true,
        &mut |field| {
            assert_eq!(field, Question::Hidden("Expected minor units: "));
            prompts += 1;
            input(Ok("20".into()))
        },
    );
    assert_eq!(status, ExitCode::SUCCESS);
    assert_eq!(prompts, 1);
    assert_eq!(savings.reads, 2);
    let status = execute(
        &args("--live savings"),
        &mut [&mut savings],
        true,
        &mut |_| panic!("unexpected input"),
    );
    assert_eq!(status, ExitCode::SUCCESS);
    assert_eq!(savings.reads, 4);
    assert_eq!(other.reads, 0);
}

#[test]
fn unsupported_session_requests_stop_before_input_or_reads() {
    let mut savings = SyntheticSavings {
        info: &SAVINGS,
        reads: 0,
    };
    assert_eq!(
        execute(
            &args("--live savings --session"),
            &mut [&mut savings],
            true,
            &mut |_| panic!("unexpected input")
        ),
        ExitCode::FAILURE
    );
    assert_eq!(savings.reads, 0);
}

#[test]
fn session_cleanup_never_guesses_between_providers() {
    const A: Info = Info {
        id: "first",
        forget: Some(|| panic!("wrong provider")),
        ..SAVINGS
    };
    const B: Info = Info {
        id: "second",
        forget: Some(|| Ok(())),
        ..SAVINGS
    };
    let mut a = SyntheticSavings { info: &A, reads: 0 };
    let mut b = SyntheticSavings { info: &B, reads: 0 };
    let mut no_input = |_| panic!("unexpected input");
    for (command, code) in [
        ("--forget-session", ExitCode::from(2)),
        ("--forget-session missing", ExitCode::from(2)),
        ("--forget-session second", ExitCode::SUCCESS),
    ] {
        assert_eq!(
            execute(&args(command), &mut [&mut a, &mut b], false, &mut no_input),
            code
        );
    }
    assert_eq!(
        execute(
            &args("--forget-session"),
            &mut [&mut b],
            false,
            &mut no_input
        ),
        ExitCode::SUCCESS
    );
    assert_eq!(a.reads + b.reads, 0);
}

#[test]
fn comparison_rejects_an_account_switch_even_when_the_provider_misses_it() {
    let result = compare_reads(
        |previous| {
            let account = if previous.is_none() {
                "first"
            } else {
                "second"
            };
            Snapshot::new(account.into(), 20, vec![1])
        },
        || Ok(None),
    );
    assert!(result.unwrap_err().contains("Account changed"));
}

#[test]
fn a_savings_connection_needs_neither_euros_nor_a_sign_in_prompt() {
    let mut bank = SyntheticSavings {
        info: &SAVINGS,
        reads: 0,
    };
    let mut connection = bank.connect(&mut |_| panic!("unexpected prompt")).unwrap();
    let reading = connection.refresh().unwrap();
    assert_eq!(reading.account.currency.code, "JPY");
    assert_eq!(reading.account.currency.minor_digits, 0);
    assert!(reading.account.transactions.is_empty());
    connection.disconnect();
    assert!(connection.refresh().is_err());
    drop(connection);
    assert_eq!(bank.reads, 1);
}
