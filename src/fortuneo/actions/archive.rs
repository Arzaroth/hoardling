use super::{BAD, Result, Value, json, read_limited};
use std::io::Cursor;
use time::Date;
use zeroize::Zeroizing;
use zip::ZipArchive;

const MAX_TEXT: u64 = 8 * 1024 * 1024;
const MAX_ROWS: usize = 25_000;
const HEADER: &str = "Date opération\tDate valeur\tlibellé\tDébit\tCrédit";

pub(super) fn activity(bytes: Vec<u8>) -> Result<Value> {
    let mut zip = ZipArchive::new(Cursor::new(Zeroizing::new(bytes))).map_err(|_| BAD)?;
    if zip.len() != 1 {
        return Err(BAD);
    }
    let file = zip.by_index(0).map_err(|_| BAD)?;
    let size = file.size();
    if !file.is_file()
        || file.enclosed_name().is_none()
        || !file
            .name()
            .map_err(|_| BAD)?
            .to_ascii_lowercase()
            .ends_with(".txt")
        || size > MAX_TEXT
    {
        return Err(BAD);
    }
    let bytes = Zeroizing::new(read_limited(file, MAX_TEXT).map_err(|_| BAD)?);
    if bytes.len() as u64 != size {
        return Err(BAD);
    }
    let decoded;
    let text = match std::str::from_utf8(&bytes) {
        Ok(v) => v.trim_start_matches('\u{feff}'),
        Err(_) => {
            decoded = Zeroizing::new(
                encoding_rs::WINDOWS_1252
                    .decode_without_bom_handling(&bytes)
                    .0
                    .into_owned(),
            );
            &decoded
        }
    };
    let mut lines = text.lines();
    if lines.next().map(|v| v.strip_suffix('\t').unwrap_or(v)) != Some(HEADER) {
        return Err(BAD);
    }
    let date = |v: &str| {
        Date::parse(v, time::macros::format_description!("[day]/[month]/[year]")).map_err(|_| BAD)
    };
    let mut rows = Vec::new();
    for line in lines.filter(|s| !s.trim().is_empty()) {
        if line.len() > 4096 || rows.len() >= MAX_ROWS {
            return Err(BAD);
        }
        let fields = line.split('\t').map(str::trim).collect::<Vec<_>>();
        let ([day, value, title, debit, credit] | [day, value, title, debit, credit, ""]) =
            fields.as_slice()
        else {
            return Err(BAD);
        };
        let booked = date(day)?;
        date(value)?;
        if title.is_empty() || title.chars().any(char::is_control) {
            return Err(BAD);
        }
        let minor = match (*debit, *credit) {
            (debit, "") => crate::cents(debit).ok().filter(|n| *n <= 0),
            ("", credit) => crate::cents(credit).ok().filter(|n| *n >= 0),
            _ => None,
        }
        .ok_or(BAD)?;
        rows.push((
            booked,
            json!({"day":day,"value":value,"title":title,"minor":minor}),
        ));
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.0));
    let entries = Value::Array(rows.into_iter().map(|(_, entry)| entry).collect());
    let mut result = json!({});
    result["rows"] = entries;
    Ok(result)
}
