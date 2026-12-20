use super::{Failure, Snapshot, cents, normalize};
use regex::Regex;
use std::sync::LazyLock;

const BALANCE: &str = "No distinct EUR balance. Open one current account on Solde et historique.";
const SHAPE: &str = "Unrecognized transaction format. No comparison made.";
const ACCOUNT: &str = "Select one Compte courant with a visible account number.";

static ACCOUNT_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^compte courant(?: [^0-9]{0,40}?)? *(?:n[°ºo]|#)? *([*x•0-9]{0,20}[0-9]{4})$")
        .unwrap()
});
static BALANCE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^solde(?: (?:comptable|du compte))?(?: au [0-9/.-]+)? *:? *([+-]? *[0-9][0-9 ]*(?:[,.][0-9]{2})?) *(?:€|eur)$").unwrap()
});
static DATED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]{2}[/.-][0-9]{2}[/.-][0-9]{4})(?: (.+))?$").unwrap());
static PAYMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(.+?) ([+-]? *(?:[0-9]+|[0-9]{1,3}(?: [0-9]{3})+)[,.][0-9]{2})(?: *(?:€|eur))?$",
    )
    .unwrap()
});

impl Snapshot {
    pub fn from_page(text: &str, expected: Option<i64>) -> Result<Self, Failure> {
        let lines: Vec<_> = text
            .lines()
            .map(normalize)
            .filter(|s| !s.is_empty())
            .collect();
        let mut ids = Vec::new();
        let mut balances = Vec::new();
        let mut rows = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let pair = || format!("{} {}", line, lines.get(i + 1).map_or("", String::as_str));
            if line.to_lowercase().starts_with("compte courant") {
                let both = pair();
                if let Some(matches) = ACCOUNT_LINE.captures(line).or_else(|| {
                    lines
                        .get(i + 1)
                        .filter(|next| {
                            next.starts_with(['N', 'n', '#', '*', '•'])
                                || next.chars().all(|c| c.is_ascii_digit())
                        })
                        .and_then(|_| ACCOUNT_LINE.captures(&both))
                }) {
                    ids.push(matches[1].to_owned());
                }
            }
            if line.to_lowercase().starts_with("solde") {
                let both = pair();
                if let Some(matches) = BALANCE_LINE
                    .captures(line)
                    .or_else(|| BALANCE_LINE.captures(&both))
                {
                    balances.push(cents(&matches[1])?);
                }
            }
            if let Some(date) = DATED.captures(line) {
                let body = date.get(2).map_or("", |v| v.as_str());
                let mut fields = body.to_owned();
                for extra in lines.iter().skip(i + 1).take(2) {
                    if PAYMENT.is_match(&fields) || DATED.is_match(extra) {
                        break;
                    }
                    if !fields.is_empty() {
                        fields.push(' ');
                    }
                    fields.push_str(extra);
                }
                let row = PAYMENT.captures(&fields).ok_or(SHAPE)?;
                rows.push((date[1].to_owned(), row[1].to_owned(), cents(&row[2])?));
            }
        }
        ids.sort();
        ids.dedup();
        let [id] = ids.as_slice() else {
            return Err(ACCOUNT);
        };
        let [balance] = balances.as_slice() else {
            return Err(BALANCE);
        };
        if expected.is_some_and(|value| value != *balance) {
            return Err("The displayed balance differs from the amount entered.");
        }
        Self::new(id.clone(), *balance, rows)
    }
}
