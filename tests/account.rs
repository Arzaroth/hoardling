use hoardling::{START, Snapshot, cents, trusted};

const PAGE: &str = "Compte courant N° ****1234\nSolde au 05/03/2026 : 1 234,50 €\n";
const A: &str = "05/03/2026\tCAFE\t−4,50 €\n";
const B: &str = "06/03/2026\nVIREMENT\n+ 1 200,01 EUR\n";

fn read(rows: &str) -> Snapshot {
    Snapshot::from_page(&format!("{PAGE}{rows}"), Some(123450)).unwrap()
}

#[test]
fn restricted_origin() {
    assert!(trusted(START));
    for url in [
        "http://mabanque.fortuneo.fr/",
        "https://mabanque.fortuneo.fr.evil.invalid/",
        "https://mabanque.fortuneo.fr@evil.invalid/",
        "https://evil.invalid@mabanque.fortuneo.fr/",
        "https://mabanque.fortuneo.fr:8080/",
        "about:blank",
        "invalid",
    ] {
        assert!(!trusted(url));
    }
}

#[test]
fn exact_amounts() {
    for (input, value) in [
        ("-0,01", -1),
        ("0", 0),
        ("+ 1.2", 120),
        ("1 234 567,89", 123456789),
    ] {
        assert_eq!(cents(input), Ok(value));
    }
    for bad in [
        "12,100",
        "-",
        "10 00,00",
        "1e3",
        "0000000000000000000",
        "nan",
        "2,3.4",
    ] {
        assert!(cents(bad).is_err());
    }
}

#[test]
fn repeated_payments_are_counted() {
    let first = read(&format!("{A}{A}{B}"));
    assert_eq!(first.count(), 3);
    first.compare(&read(&format!("{B}{A}{A}"))).unwrap();
    assert!(first.compare(&read(&format!("{A}{B}"))).is_err());
    assert!(
        first
            .compare(&read(&format!("{A}{A}{B}").replace("1 200", "1 201")))
            .is_err()
    );
}

#[test]
fn split_labels_and_changed_identity() {
    let second = Snapshot::from_page(
        &format!("Compte courant\nN° ****7890\nSolde comptable\n1234,50 €\n{A}"),
        None,
    )
    .unwrap();
    assert!(
        read(A)
            .compare(&second)
            .unwrap_err()
            .starts_with("Account changed")
    );
}

#[test]
fn ambiguous_or_incomplete_pages_are_inconclusive() {
    for text in [
        "Connexion".to_string(),
        PAGE.to_string(),
        format!("{PAGE}Compte courant 5678\n{A}"),
        format!("{PAGE}Solde 0 €\n{A}"),
        format!("{PAGE}{A}04/03/2026 Débit ?"),
        format!("{PAGE}{A}04/03/2026\n{B}"),
        format!("Compte courant 1234\nSolde 0 USD\n{A}"),
    ] {
        assert!(Snapshot::from_page(&text, None).is_err(), "{text}");
    }
    assert!(Snapshot::from_page(&format!("{PAGE}{A}"), Some(0)).is_err());
}

#[test]
fn separate_account_number_must_be_numeric() {
    let page = format!("Compte courant\n123456\nSolde : 1 234,50 €\n{A}");
    assert!(Snapshot::from_page(&page, None).is_ok());
    assert!(Snapshot::from_page(&page.replace("123456", "X123Y"), None).is_err());
}
