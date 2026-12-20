use hoardling::engine::{Account, Connection, Currency, HistoryScope, Product, ReadError};

fn account() -> Account {
    Account {
        reference: "fixture".into(),
        product: Product::Savings,
        currency: Currency {
            code: "BHD",
            minor_digits: 3,
        },
        balance_minor: 125,
        scope: HistoryScope::ReturnedActivity,
        transactions: vec![],
    }
}

#[test]
fn a_connection_rejects_identity_or_unit_changes_even_if_a_provider_misses_them() {
    for different in [
        Account {
            reference: "other".into(),
            ..account()
        },
        Account {
            reference: " ".into(),
            ..account()
        },
        Account {
            product: Product::Current,
            ..account()
        },
        Account {
            currency: Currency {
                code: "EUR",
                minor_digits: 2,
            },
            ..account()
        },
        Account {
            currency: Currency {
                code: "BHD",
                minor_digits: 2,
            },
            ..account()
        },
    ] {
        let mut queue = [account(), different].into_iter();
        let mut connection = Connection::new("synthetic", |_| Ok(queue.next().unwrap()));
        assert!(connection.refresh().is_ok());
        assert!(matches!(
            connection.refresh(),
            Err(ReadError::AccountChanged)
        ));
        assert!(matches!(
            connection.refresh(),
            Err(ReadError::SignInRequired)
        ));
        let cached = &connection.cached().unwrap().account;
        assert_eq!(cached.reference, "fixture");
        assert_eq!(cached.currency.minor_digits, 3);
        assert!(cached.product == Product::Savings);
    }
}
