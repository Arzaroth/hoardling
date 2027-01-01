pub(super) fn euros(minor: i64) -> String {
    let magnitude = minor.unsigned_abs();
    let sign = if minor < 0 { "−" } else { "" };
    let whole = grouped(&(magnitude / 100).to_string());
    format!("{sign}{whole},{:02}\u{a0}€", magnitude % 100)
}

fn grouped(whole: &str) -> String {
    let mut text = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            text.push('\u{202f}');
        }
        text.push(digit);
    }
    text
}

pub(super) fn merchant(amount: &serde_json::Number, currency: &str) -> String {
    let raw = amount.to_string();
    let (sign, digits) = raw
        .strip_prefix('-')
        .map_or(("", raw.as_str()), |n| ("−", n));
    let end = digits.find(['.', 'e', 'E']).unwrap_or(digits.len());
    let whole = grouped(&digits[..end]);
    let rest = digits[end..].replace('.', ",");
    format!("{sign}{whole}{rest}\u{a0}{currency}")
}

pub(super) fn date(day: time::Date) -> String {
    format!(
        "{:02}/{:02}/{:04}",
        day.day(),
        day.month() as u8,
        day.year()
    )
}

pub(super) fn bank_date(value: &str) -> String {
    time::Date::parse(
        value,
        time::macros::format_description!("[year]-[month]-[day]"),
    )
    .map(date)
    .unwrap_or_else(|_| value.to_owned())
}
