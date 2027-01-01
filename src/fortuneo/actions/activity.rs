use super::*;
use account::{APP_MAX_PAGES, EXPANDS, HistoryFormat};
use reports::segment;

const FORECAST: &str = "forecasted-balance?breakdown=calendar,origin&forecastedAccountingTransactionBreakdown=carte_dd";

pub(super) enum Detail {
    Deferred {
        account: String,
        date: String,
    },
    Authorization {
        contract: String,
        transaction: String,
    },
}

fn minor(amount: &Value) -> Result<i64> {
    if amount["currency"] != "EUR" {
        return Err(BAD);
    }
    let value = &amount["value"];
    cents(value.as_str().unwrap_or(&value.to_string())).map_err(|_| BAD)
}

fn row(title: Option<String>, date: &Value, amount: &Value, kind: Option<String>) -> Result<Value> {
    let date = label(date).filter(|v| account::valid_date(v)).ok_or(BAD)?;
    let detail = match kind {
        Some(name) => format!("{} · {name}", &date[..10]),
        None => date[..10].to_owned(),
    };
    Ok(json!({"title":title.ok_or(BAD)?,"detail":detail,"minor":minor(amount)?}))
}

fn upcoming(item: &Value) -> Result<Value> {
    let kind = match item["family"].as_str() {
        Some("OPPROG") => "Virement",
        Some("PRLV") => "Prélèvement",
        Some("CREDI") => "Crédit",
        Some("TARIF") => "Frais",
        Some("PROVI") => "PROVI",
        _ => return Err(BAD),
    };
    row(
        label(&item["label"]),
        &item["expectedDate"],
        &item["amount"],
        Some(kind.into()),
    )
}

fn transactions(list: &[Value]) -> Result<Vec<Value>> {
    list.iter()
        .map(|item| {
            let title = &item["label"];
            let name = label(&title["label"])
                .or_else(|| label(&title["simplifiedLabel"]))
                .or_else(|| label(&title["originalLabel"]));
            row(
                name,
                &item["transactionDate"],
                &item["amount"],
                label(&item["description"]["originProductTypeLabel"]),
            )
        })
        .collect()
}

fn deferred_dates(data: &Value, id: &str, choices: &mut Vec<Choice>) -> Result<Vec<Value>> {
    let mut rows = vec![];
    for family in data["familyBreakdown"].as_array().ok_or(BAD)? {
        if family["family"] != "FORECASTED_ACCOUNTING_TRANSACTION" {
            continue;
        }
        for group in family["typeBreakdown"].as_array().ok_or(BAD)? {
            if group["type"] != "CARTE_DD" {
                continue;
            }
            for entry in group["calendarBreakdown"].as_array().ok_or(BAD)? {
                let date = label(&entry["accountingDate"])
                    .filter(|v| v.len() == 10 && account::valid_date(v))
                    .ok_or(BAD)?;
                rows.push(json!({"title":date,"detail":"Différés cartes","minor":minor(&entry["amount"])?,"edit":"forecastDetail"}));
                choices.push(Choice::Activity(Detail::Deferred {
                    account: id.to_owned(),
                    date,
                }));
            }
        }
    }
    Ok(rows)
}

fn authorization(item: &Value, choices: &mut Vec<Choice>) -> Result<Value> {
    let mut data = row(
        label(&item["merchant"]["name"]),
        &item["transactionDate"],
        &item["amount"],
        None,
    )?;
    if let (Some(contract), Some(transaction)) =
        (label(&item["card"]["contractId"]), label(&item["id"]))
    {
        choices.push(Choice::Activity(Detail::Authorization {
            contract: segment(&contract)?,
            transaction: segment(&transaction)?,
        }));
        data["edit"] = json!("forecastDetail");
    } else {
        choices.push(Choice::Ambiguous);
    }
    Ok(data)
}

pub(super) fn load(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    page: &str,
    choices: &mut Vec<Choice>,
) -> Result<Vec<Value>> {
    let id = segment(id)?;
    let account = format!("account-api/v2/accounts/{id}");
    let history = format!("fto-transaction-api/v1/accounts/{id}/transactions");
    match page {
        "upcoming" => get(
            s,
            key,
            &format!("{account}/upcoming-transactions?family=OPPROG,PRLV,CREDI,TARIF,PROVI"),
        )?
        .as_array()
        .ok_or(BAD)?
        .iter()
        .map(upcoming)
        .collect(),
        "holds" => s.transaction_pages(
            key,
            reqwest::Url::parse(&endpoint(&format!("{history}?onlyResChq=true")))
                .map_err(|_| BAD)?,
            HistoryFormat::List,
            1,
            transactions,
        ),
        "authorizations" => get(s, key, &format!("{history}?transactionType=CARD"))?
            .as_array()
            .ok_or(BAD)?
            .iter()
            .map(|v| authorization(v, choices))
            .collect(),
        "deferred" => deferred_dates(
            &get(s, key, &format!("{account}/{FORECAST}"))?,
            &id,
            choices,
        ),
        _ => Err(BAD),
    }
}

impl Detail {
    pub(super) fn read(&self, s: &mut Session, key: &HeaderValue) -> Result<Value> {
        match self {
            Self::Deferred { account, date } => {
                let rows = match s.history_format()? {
                    HistoryFormat::List => {
                        let path = format!(
                            "account-api/v2/accounts/{account}/upcoming-transactions?family=CARTE&dateFrom={date}T00:00:00.000Z&dateTo={date}T00:00:00.000Z"
                        );
                        get(s, key, &path)?
                            .as_array()
                            .ok_or(BAD)?
                            .iter()
                            .map(|item| {
                                row(
                                    label(&item["label"]),
                                    &item["expectedDate"],
                                    &item["amount"],
                                    None,
                                )
                            })
                            .collect::<Result<Vec<_>>>()?
                    }
                    HistoryFormat::Paged => {
                        let url = endpoint(&format!(
                            "fto-transaction-api/v2/accounts/{account}/transactions?breakDownLevel=TRANSACTIONS&transactionType=CAV&state=CAPTURED,INITIATED,PENDING&family=CARD_REFUND_DIFF,CARD_PAYMENT_DIFF&metadata=true&expands={EXPANDS}&upcomingBookingDate={date}"
                        ));
                        s.transaction_pages(
                            key,
                            reqwest::Url::parse(&url).map_err(|_| BAD)?,
                            HistoryFormat::Paged,
                            APP_MAX_PAGES,
                            transactions,
                        )?
                    }
                };
                Ok(json!({"rows":rows}))
            }
            Self::Authorization {
                contract,
                transaction,
            } => {
                let path = format!("card-api/v1/cards/{contract}/transactions/{transaction}");
                let data = get(s, key, &path)?;
                card_info(&data)
            }
        }
    }
}

fn card_info(data: &Value) -> Result<Value> {
    let shop = &data["merchant"];
    let tx = &data["transaction"];
    let card = &data["card"];
    let mut lines = vec![];
    for field in [
        &shop["name"],
        &shop["zipCode"],
        &shop["city"],
        &shop["country"],
        &tx["context"]["technicalEnvironment"]["labelToDisplay"],
    ] {
        if let Some(text) = label(field) {
            lines.push(text);
        }
    }
    for (title, value) in [
        ("Card", &card["maskedPan"]),
        ("Digital card", &card["digitalData"]["maskedDigitalPan"]),
    ] {
        if let Some(last) = reports::ending(value) {
            lines.push(format!("{title} · •••• {last}"));
        }
    }
    if let (Some(currency), Some(amount)) = (
        tx["currencyMerchant"].as_str(),
        tx["amountMerchant"].as_number(),
    ) && currency.len() == 3
        && currency.bytes().all(|b| b.is_ascii_uppercase())
        && currency != "EUR"
    {
        lines.push(format!(
            "Merchant amount · {}",
            display::merchant(amount, currency)
        ));
    }
    if lines.is_empty() {
        return Err(BAD);
    }
    Ok(json!({"info":lines}))
}

pub(super) fn booked(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    detail: &crate::engine::TransactionDetail,
    receipts: &mut receipt::Receipts,
) -> Result<Value> {
    let data = get(s, key, &detail.0)?;
    if detail.0.starts_with("card-api/") {
        return card_info(&data);
    }
    let payment = &data["payment"];
    let side = match (
        payment["creditor"]["account"]["contractId"] == id,
        payment["debtor"]["account"]["contractId"] == id,
    ) {
        (true, false) => "debtor",
        (false, true) => "creditor",
        _ => return Err(BAD),
    };
    let party = &payment[side];
    let mut info = vec![];
    for (name, value) in [
        ("Status", &payment["status"]),
        ("Transfer type", &payment["executionTransferType"]),
        ("Channel", &payment["channel"]),
        ("Reference", &payment["label"]["creditLabel"]),
        (
            if side == "creditor" {
                "Recipient"
            } else {
                "Sender"
            },
            &party["counterPart"]["name"],
        ),
        ("BIC", &party["account"]["bic"]),
    ] {
        if let Some(text) = label(value) {
            info.push(format!("{name} · {text}"));
        }
    }
    if let Some(iban) = label(&party["account"]["iban"])
        && iban.len() >= 4
        && iban.is_ascii()
    {
        info.push(format!("IBAN ending · {}", &iban[iban.len() - 4..]));
    }
    if let Some(audits) = data["audits"].as_array() {
        for audit in audits {
            if let (Some(date), Some(event)) = (
                label(&audit["auditDate"]),
                label(&audit["simplifiedAuditLabel"]),
            ) {
                info.push(format!("{} · {event}", display::bank_date(&date)));
            }
        }
    }
    if info.is_empty() {
        return Err(BAD);
    }
    let mut result = json!({"info":info});
    if let Some(payment_id) = payment["id"].as_str()
        && detail.0 == format!("payment-request/v1/accounts/{id}/payments/{payment_id}/details")
    {
        receipts.offer(&mut result, payment, id);
    }
    Ok(result)
}
