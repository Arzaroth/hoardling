use hoardling::{
    Failure,
    engine::{
        Account, Connection, Currency, HistoryScope, Product, ReadError, Transaction,
        TransactionDate,
    },
    provider::{Ask, Info, Options, Provider},
};
use serde::Deserialize;
use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const DELAY: Duration = Duration::from_millis(900);
const HOUR: i64 = 3_600_000;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Works,
    Unavailable,
    SignInRequired,
}

static NEXT: Mutex<Outcome> = Mutex::new(Outcome::Works);

pub fn set_next(outcome: Outcome) {
    *NEXT.lock().unwrap_or_else(PoisonError::into_inner) = outcome;
}

fn take_next() -> Outcome {
    std::mem::replace(
        &mut *NEXT.lock().unwrap_or_else(PoisonError::into_inner),
        Outcome::Works,
    )
}

#[derive(Clone)]
pub struct Demo {
    info: &'static Info,
    product: Product,
    scope: HistoryScope,
    opening_minor: i64,
    rows: &'static [(i64, i64, &'static str)],
}

pub const PROVIDERS: [Demo; 2] = [
    Demo {
        info: &Info {
            id: "demo-current",
            name: "Everyday",
            help: "Fictional current account.",
            forget: None,
        },
        product: Product::Current,
        scope: HistoryScope::ReturnedActivity,
        opening_minor: 52_310,
        rows: &[
            (3, -1_240, "Boulangerie des Halles"),
            (6, -6_785, "Marché Saint-Martin"),
            (27, -8_990, "SNCF Connect"),
            (31, -1_450, "Cinéma Le Rex"),
            (52, -4_000, "Cash withdrawal, rue Lepic"),
            (76, 245_000, "Atelier Garance, salary"),
            (80, -1_099, "Music subscription"),
            (99, -82_000, "Rent, December"),
            (101, -3_260, "Pharmacie du Canal"),
            (148, -2_390, "Librairie Ombres Blanches"),
            (171, 1_800, "Refund, Maison Verte"),
            (196, -5_475, "Bistrot Paulette"),
        ],
    },
    Demo {
        info: &Info {
            id: "demo-savings",
            name: "Savings",
            help: "Fictional savings account.",
            forget: None,
        },
        product: Product::Savings,
        scope: HistoryScope::ReturnedActivity,
        opening_minor: 810_000,
        rows: &[
            (78, 30_000, "From Everyday"),
            (820, 30_000, "From Everyday"),
            (1_300, -45_000, "Bike repair fund"),
            (1_560, 30_000, "From Everyday"),
        ],
    },
];

impl Demo {
    fn account(&self, now: SystemTime, reads: i64) -> Account {
        let now = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        let coffees = match self.product {
            Product::Current => reads - 1,
            Product::Savings => 0,
        };
        let transactions: Vec<_> = (0..coffees)
            .map(|_| (0, -280, "Café de la Gare"))
            .chain(self.rows.iter().copied())
            .map(|(hours, amount_minor, label)| Transaction {
                amount_minor,
                label: label.into(),
                transaction_date: Some(TransactionDate::UnixMillis(now - hours * HOUR)),
                booking_date: (hours > 24)
                    .then(|| TransactionDate::UnixMillis(now - (hours - 24) * HOUR)),
                accounting_date: None,
                value_date: None,
            })
            .collect();
        Account {
            reference: self.info.id.into(),
            product: self.product,
            currency: Currency {
                code: "EUR",
                minor_digits: 2,
            },
            balance_minor: self.opening_minor
                + transactions.iter().map(|row| row.amount_minor).sum::<i64>(),
            scope: self.scope,
            transactions,
        }
    }
}

impl Provider for Demo {
    fn info(&self) -> &'static Info {
        self.info
    }

    fn connect(&mut self, _: &mut Ask<'_>) -> Result<Connection<'_>, Failure> {
        let mut reads = 0;
        Ok(Connection::new(self.info.id, move |_| {
            thread::sleep(DELAY);
            match take_next() {
                Outcome::Works => {
                    reads += 1;
                    Ok(self.account(SystemTime::now(), reads))
                }
                Outcome::Unavailable => Err(ReadError::Unavailable(
                    "The bank is not answering right now.",
                )),
                Outcome::SignInRequired => Err(ReadError::SignInRequired),
            }
        }))
    }

    fn probe(&mut self, _: Options, _: &mut Ask<'_>) -> Result<usize, Failure> {
        Err("Demo accounts have nothing to verify.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_balance_follows_from_its_history() {
        for demo in PROVIDERS {
            for reads in 1..=3 {
                let account = demo.account(SystemTime::now(), reads);
                let sum: i64 = account.transactions.iter().map(|t| t.amount_minor).sum();
                assert_eq!(account.balance_minor, demo.opening_minor + sum);
            }
        }
    }

    #[test]
    fn there_is_nothing_to_probe() {
        assert!(
            PROVIDERS[0]
                .clone()
                .probe(Options::default(), &mut |_| unreachable!())
                .is_err()
        );
    }
}
