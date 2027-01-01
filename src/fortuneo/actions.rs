use super::{transfers::label, *};
use crate::engine::Action;
use reqwest::header::ORIGIN;
use scraper::{Html, Selector};
use serde_json::json;
use std::time::Instant;

mod activity;
mod alerts;
mod archive;
mod cards;
mod forms;
mod mail;
mod receipt;
const BAD: Failure = "Fortuneo did not return the expected information. Reload this service.";
const STALE: Failure = "This selection has expired. Reload the service.";
const UNKNOWN: Failure = "The result is unknown. Check Fortuneo before trying again.";
const ALERTS: &str = "customer-alert/v1/customer-alert/bank";
const CONTACT: &str = "cockpit-bff/contact-form";

fn endpoint(path: &str) -> String {
    format!("{API}/{path}")
}
fn get(s: &mut Session, key: &HeaderValue, path: &str) -> Result<Value> {
    s.json(s.client.get(endpoint(path)).header("apikey", key))
}
fn post(s: &Session, key: &HeaderValue, path: &str) -> RequestBuilder {
    s.client
        .post(endpoint(path))
        .header("apikey", key)
        .header(ORIGIN, SITE)
}
fn plain(raw: &Value) -> Result<String> {
    let doc = Html::parse_fragment(raw.as_str().ok_or(BAD)?);
    let text = doc
        .root_element()
        .text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ");
    if text.is_empty() {
        return Err(BAD);
    }
    Ok(text)
}
pub(super) fn verify(
    s: &mut Session,
    key: &HeaderValue,
    from: &str,
    to: &str,
) -> Result<(Value, Value)> {
    let req = post(s, key, "payment-api/v1/beneficiary-check").json(&json!({
        "debitedAccountId":from,"beneficiaryAccountId":to,"async":false,"regulatory":true
    }));
    let data = s.json(req)?;
    s.retain_session = true;
    if data["activeFeature"] != true {
        return Err("Fortuneo could not check this beneficiary.");
    }
    Ok((
        json!({"title":label(&data["title"]).ok_or(BAD)?,"text":plain(&data["message"])?}),
        data,
    ))
}

#[derive(Default)]
pub(super) struct Workspace {
    pub(super) purchases: reports::PurchaseIndex,
    version: u64,
    choices: Vec<Choice>,
    reviewed: Option<(Instant, Change)>,
    opened: Option<(usize, mail::Message)>,
    reply: Option<(usize, mail::Topic)>,
    challenge_id: u64,
    receipts: receipt::Receipts,
    document_challenge: Option<(Instant, usize, forms::DocumentChallenge)>,
}

enum Choice {
    Activity(activity::Detail),
    Document(forms::Document),
    Control(forms::Control),
    Payee(forms::Payee),
    Virtual(cards::Existing),
    Ambiguous,
    Message(i64, String),
    CardAlert(alerts::Alert),
    Alert(Value),
    Contact(mail::Topic),
    Request(mail::Request),
    Region(forms::Region),
}
enum Change {
    Control(forms::Control),
    Payee(forms::Payee, String, String),
    Delete(cards::Existing),
    CardAlert(alerts::Update),
    Alert(Value, i64),
    Letter(mail::Letter),
    RemoveMessage(mail::Message),
    Region(forms::Region, bool, bool),
}

impl Workspace {
    pub(super) fn invalidate_document(&mut self) {
        self.receipts.clear();
        self.document_challenge = None;
    }

    pub(super) fn run(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        action: Action,
        reading: Option<&crate::engine::Reading>,
    ) -> Result<Value> {
        let selected = |i: usize| {
            reading
                .and_then(|r| r.accounts().nth(i))
                .filter(|a| a.product == crate::engine::Product::Current)
        };
        let current = |i| selected(i).map(|a| a.reference.as_str());
        let pending = self.document_challenge.take();
        if !matches!(
            action,
            Action::GenerateReceipt { .. } | Action::CheckReceipt { .. }
        ) {
            self.receipts.clear();
        }
        let result = match action {
            Action::DocumentCode {
                version,
                index,
                challenge,
                code,
            } => {
                let code = code.map(Zeroizing::new);
                match (self.choices.get(index), pending) {
                    (Some(Choice::Document(doc)), Some((at, expected, form)))
                        if self.version == version
                            && challenge == self.challenge_id
                            && index == expected
                            && at.elapsed() < Duration::from_secs(120) =>
                    {
                        match code {
                            Some(code) => doc.verify(s, key, form, &code),
                            None => Ok(json!({"cancelled":true})),
                        }
                    }
                    _ => Err(STALE),
                }
            }
            Action::GenerateReceipt { review } => self.receipts.generate(s, key, review),
            Action::CheckReceipt { ticket } => self.receipts.check(s, key, ticket),
            Action::TransactionDetails {
                account,
                index,
                received_at_ms,
            } => reading
                .filter(|r| {
                    r.received_at
                        .duration_since(std::time::UNIX_EPOCH)
                        .is_ok_and(|at| at.as_millis() == u128::from(received_at_ms))
                })
                .and_then(|r| r.accounts().nth(account))
                .and_then(|a| {
                    a.transactions
                        .get(index)?
                        .detail
                        .as_ref()
                        .map(|detail| (&a.reference, detail))
                })
                .ok_or(STALE)
                .and_then(|(id, detail)| activity::booked(s, key, id, detail, &mut self.receipts)),
            Action::Debits {
                account,
                creditor,
                mandate,
                minimum,
                maximum,
            } => {
                self.reset();
                current(account).ok_or(STALE).and_then(|id| {
                    forms::debits(s,key,id,creditor.as_deref(),mandate.as_deref(),minimum,maximum)
                        .map(|(rows,creditors)|json!({"version":self.version,"rows":rows,"creditors":creditors}))
                })
            }
            Action::Statements {
                kind,
                account,
                start,
                end,
            } => {
                self.reset();
                current(account).ok_or(STALE).and_then(|id| {
                    forms::statements(s, key, id, &start, &end, kind.as_deref(), &mut self.choices)
                        .map(|mut data| {
                            data["version"] = json!(self.version);
                            data
                        })
                })
            }
            Action::Archive {
                account,
                start,
                end,
            } => {
                self.reset();
                selected(account)
                    .filter(|a| a.currency.code == "EUR" && a.currency.minor_digits == 2)
                    .map(|a| a.reference.as_str())
                    .ok_or(STALE)
                    .and_then(|id| forms::history(s, key, id, &start, &end, "txt"))
                    .and_then(archive::activity)
            }
            Action::History {
                account,
                start,
                end,
                format,
            } => current(account)
                .ok_or(STALE)
                .and_then(|id| forms::history(s, key, id, &start, &end, &format))
                .map(|bytes| {
                    use base64::{Engine, engine::general_purpose::STANDARD};
                    json!({"archive": STANDARD.encode(bytes)})
                }),
            Action::Mailbox { page, unread } => {
                self.reset();
                self.mailbox(s, key, page, unread)
            }
            Action::Open { page, account } => {
                self.reset();
                self.open(s, key, &page, current(account))
                    .map(|rows| json!({"version":self.version,"rows":rows}))
            }
            Action::CardPurchases { selection } => self
                .purchases
                .lookup(selection)
                .ok_or(STALE)
                .and_then(|id| cards::purchases(s, id)),
            Action::VirtualCard {
                version,
                index,
                reveal,
            } if self.version == version => match self.choices.get(index) {
                Some(Choice::Virtual(card)) => card.view(s, reveal),
                _ => Err(STALE),
            },
            Action::Select { version, index } if self.version == version => {
                self.opened = None;
                self.reply = None;
                match self.choices.get(index) {
                    Some(Choice::Activity(detail)) => detail.read(s, key),
                    Some(Choice::Document(doc)) => {
                        doc.download(s, key).map(|result| match result {
                            forms::DocumentAccess::Ready(pdf) => pdf,
                            forms::DocumentAccess::Challenge(challenge) => {
                                self.challenge_id += 1;
                                self.document_challenge = Some((Instant::now(), index, challenge));
                                json!({"challenge":self.challenge_id})
                            }
                        })
                    }
                    Some(Choice::Message(id, kind)) => {
                        mail::Message::read(s, key, *id, kind).map(|msg| {
                            let data = msg.view();
                            self.opened = Some((index, msg));
                            data
                        })
                    }
                    Some(Choice::Request(request)) => request.open(s, key).map(|(data, reply)| {
                        self.reply = reply.map(|topic| (index, topic));
                        data
                    }),
                    _ => Err(STALE),
                }
            }
            Action::Attachment {
                version,
                index,
                file,
            } if version == self.version => self
                .opened
                .as_ref()
                .filter(|(i, _)| *i == index)
                .ok_or(STALE)
                .and_then(|(_, msg)| msg.download(s, key, file)),
            Action::Compose {
                version,
                index,
                input,
                files,
            } if version == self.version
                && matches!(
                    self.choices.get(index),
                    Some(Choice::Contact(_) | Choice::Request(_))
                ) =>
            {
                self.reviewed = None;
                self.review(index, &input, files)
            }
            Action::Review {
                version,
                index,
                input,
            } if self.version == version => {
                self.reviewed = None;
                self.review(index, &input, Vec::new())
            }
            Action::Confirm { version } if self.version == version => {
                self.version += 1;
                self.choices.clear();
                self.opened = None;
                self.reply = None;
                match self.reviewed.take() {
                    Some((at, change)) if at.elapsed() < Duration::from_secs(120) => {
                        change.submit(s, key)
                    }
                    _ => Err(STALE),
                }
            }
            _ => Err(STALE),
        };
        if matches!(
            result,
            Err(BAD | STALE | UNKNOWN | receipt::EXPIRED | mail::INVALID_FILE)
        ) {
            s.retain_session = true;
        }
        result
    }

    fn reset(&mut self) {
        self.version += 1;
        self.choices.clear();
        self.opened = None;
        self.reply = None;
        self.reviewed = None;
    }

    fn mailbox(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        page: u32,
        unread: bool,
    ) -> Result<Value> {
        if page == 0 || page > i32::MAX as u32 {
            return Err(BAD);
        }
        let body = s.json(post(s,key,"cockpit-bff/graphql").json(&json!({
            "operationName":"Messages",
            "variables":{"pageNumber":page,"pageSize":10,"onlyUnread":unread},
            "query": "query Messages($pageNumber:Int,$pageSize:Int,$onlyUnread:Boolean=false) { cockpit { messages { list(pageNumber:$pageNumber,pageSize:$pageSize,onlyUnread:$onlyUnread) { currentPage numberOfPages numberOfElements content { id messageType mention subject startDate isRead } } } } }"
        })))?;
        let data = &body["data"]["cockpit"]["messages"]["list"];
        if data["currentPage"] != page || !body["errors"].is_null() {
            return Err(BAD);
        }
        let pages = data["numberOfPages"].as_u64().ok_or(BAD)?;
        let mut rows = Vec::new();
        let mut choices = Vec::new();
        for item in data["content"].as_array().ok_or(BAD)? {
            rows.push(json!({"title":label(&item["subject"]).ok_or(BAD)?,"detail":label(&item["startDate"]),"tag":label(&item["mention"]),"unread":item["isRead"]==false,"edit":"read"}));
            choices.push(Choice::Message(
                item["id"].as_i64().ok_or(BAD)?,
                label(&item["messageType"]).ok_or(BAD)?,
            ));
        }
        let total = data["numberOfElements"].as_u64();
        let unread_count = match total {
            Some(n) if !unread && n > 0 => mail::unread_count(s, key)?.filter(|count| *count <= n),
            _ => total,
        };
        self.choices = choices;
        Ok(
            json!({"version":self.version,"rows":rows,"more":u64::from(page)<pages,
            "pages":pages,"total":total,"unreadCount":unread_count}),
        )
    }

    fn open(
        &mut self,
        s: &mut Session,
        key: &HeaderValue,
        page: &str,
        current: Option<&str>,
    ) -> Result<Vec<Value>> {
        let mut rows = Vec::new();
        match page {
            "upcoming" | "holds" | "authorizations" | "deferred" => {
                let mut choices = vec![];
                let rows = activity::load(s, key, current.ok_or(STALE)?, page, &mut choices)?;
                self.choices = choices;
                return Ok(rows);
            }
            "devices" => {
                let info = get(s, key, "security/enrollment/devices")?;
                if info["pendingEnrollment"].as_bool().ok_or(BAD)? {
                    rows.push(json!({"title":"Device registration pending"}));
                }
                for entry in info["enrolledDeviceInfo"].as_array().ok_or(BAD)? {
                    let device = &entry["deviceInfo"];
                    let model = label(&device["model"]).ok_or(BAD)?;
                    let title = match label(&device["vendor"]) {
                        Some(vendor) => format!("{vendor} {model}"),
                        None => model,
                    };
                    let detail = [
                        ("Enrollment", &entry["enrollmentType"]),
                        ("Biometrics", &device["biometryActivation"]),
                        ("Added", &entry["creationDate"]),
                        ("Updated", &entry["lastUpdateDate"]),
                    ]
                    .into_iter()
                    .filter_map(|(name, v)| label(v).map(|value| format!("{name} · {value}")))
                    .collect::<Vec<_>>()
                    .join("\n");
                    rows.push(json!({"title":title,"detail":detail}));
                }
            }
            "thresholds" => {
                let list = get(s, key, ALERTS)?;
                let list = list.as_array().ok_or(BAD)?;
                for item in list {
                    if item["type"]
                        .as_str()
                        .is_some_and(|v| v.starts_with("CARD_"))
                        || item["threshold"]["ccy"] != "EUR"
                    {
                        continue;
                    }
                    let value =
                        cents(item["threshold"]["value"].as_str().ok_or(BAD)?).map_err(|_| BAD)?;
                    let title = label(&item["type"]).ok_or(BAD)?;
                    let status = label(&item["status"]).ok_or(BAD)?;
                    let channels = item["media"]
                        .as_array()
                        .ok_or(BAD)?
                        .iter()
                        .filter_map(|m| label(&m["type"]))
                        .collect::<Vec<_>>()
                        .join(", ");
                    rows.push(json!({"title":title,"detail":format!("{status} · {channels} · {}",display::euros(value)),"edit":"amount"}));
                    self.choices.push(Choice::Alert(item.clone()));
                }
                let mut seen = std::collections::HashMap::new();
                for i in 0..rows.len() {
                    let key = (rows[i]["title"].clone(), rows[i]["detail"].clone());
                    if let Some(first) = seen.insert(key, i) {
                        for index in [first, i] {
                            self.choices[index] = Choice::Ambiguous;
                            rows[index]["edit"] = Value::Null;
                            rows[index]["detail"] = json!(format!(
                                "{} · Multiple matching alerts",
                                rows[index]["detail"].as_str().ok_or(BAD)?
                            ));
                        }
                    }
                }
                alerts::extend(list, &mut rows, &mut self.choices);
            }
            "contact" => return mail::topics(s, key, &mut self.choices),
            "requests" => return mail::requests(s, key, &mut self.choices),
            "iban" => {
                let accounts = get(s, key, "account-api/v2/accounts")?;
                let selected = current.ok_or(STALE)?;
                let item = accounts
                    .as_array()
                    .ok_or(BAD)?
                    .iter()
                    .find(|row| {
                        row["id"] == selected
                            && row["visible"] == true
                            && row["restricted"] == false
                    })
                    .ok_or(BAD)?;
                let iban = label(&item["iban"])
                    .filter(|v| {
                        (15..=34).contains(&v.len())
                            && v.bytes()
                                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                    })
                    .ok_or(BAD)?;
                rows.push(json!({"title":"IBAN","detail":iban.as_bytes().chunks(4).map(|v|std::str::from_utf8(v).unwrap()).collect::<Vec<_>>().join(" ")}));
            }
            "contactless" | "online" => {
                let setting = forms::control(s, key, current.ok_or(STALE)?, page == "online")?;
                rows.push(setting.row());
                self.choices.push(Choice::Control(setting));
            }
            "payees" => {
                for p in forms::payees(s, key, current.ok_or(STALE)?)? {
                    rows.push(p.row());
                    self.choices.push(Choice::Payee(p));
                }
            }
            "manage" => return cards::open(s, &mut self.choices),
            "region" => {
                let setting = forms::region(s, key, current.ok_or(STALE)?)?;
                rows.push(setting.row());
                self.choices.push(Choice::Region(setting));
            }
            _ => return forms::read(s, key, page, current.ok_or(STALE)?),
        }
        Ok(rows)
    }

    fn review(&mut self, index: usize, input: &str, files: Vec<(String, String)>) -> Result<Value> {
        let (change, summary) = match self.choices.get(index).ok_or(STALE)? {
            Choice::CardAlert(alert) if files.is_empty() => alert.review(input)?,
            Choice::Alert(old) => {
                let amount = cents(input).map_err(|_| STALE)?;
                let was = cents(old["threshold"]["value"].as_str().ok_or(BAD)?).map_err(|_| BAD)?;
                if amount <= 0 || was == amount {
                    return Err(STALE);
                }
                (
                    Change::Alert(old.clone(), amount),
                    format!(
                        "{} · {} → {}",
                        old["type"].as_str().ok_or(BAD)?,
                        display::euros(was),
                        display::euros(amount)
                    ),
                )
            }
            Choice::Contact(topic) => topic.review(input, files)?,
            Choice::Message(_, _) if input == "delete" && files.is_empty() => self
                .opened
                .as_ref()
                .filter(|(i, _)| *i == index)
                .ok_or(STALE)?
                .1
                .deletion(),
            Choice::Request(_) => self
                .reply
                .as_ref()
                .filter(|(i, _)| *i == index)
                .ok_or(STALE)?
                .1
                .review(input, files)?,
            Choice::Virtual(card) if input == "delete" => card.review(),
            Choice::Control(old) => old.review(input)?,
            Choice::Payee(payee) => payee.review(input)?,
            Choice::Region(old) => old.change(input)?,
            _ => return Err(STALE),
        };
        self.version += 1;
        self.choices.clear();
        self.opened = None;
        self.reply = None;
        self.reviewed = Some((Instant::now(), change));
        Ok(json!({"version":self.version,"summary":summary}))
    }
}

fn euros(minor: i64) -> String {
    format!("{}.{:02} EUR", minor / 100, minor % 100)
}

impl Change {
    fn submit(self, s: &mut Session, key: &HeaderValue) -> Result<Value> {
        let result = match self {
            Self::RemoveMessage(message) => message.delete(s, key)?,
            Self::Letter(letter) => letter.send(s, key)?,
            Self::CardAlert(alert) => alert.submit(s, key)?,
            Self::Alert(old, amount) => {
                let id = old["id"]
                    .as_str()
                    .filter(|v| {
                        !v.is_empty()
                            && v.bytes()
                                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                    })
                    .ok_or(BAD)?;
                let list = get(s, key, ALERTS)?;
                if list.as_array().ok_or(BAD)?.iter().find(|r| r["id"] == id) != Some(&old) {
                    return Err(STALE);
                }
                let mut body = old.clone();
                body["threshold"]["value"] = json!(euros(amount).trim_end_matches(" EUR"));
                let req = s
                    .client
                    .patch(endpoint(&format!("{ALERTS}/{id}")))
                    .header("apikey", key)
                    .header(ORIGIN, SITE)
                    .json(&body);
                let reply = s.json(req).map_err(|_| UNKNOWN)?;
                if reply["id"] != id
                    || reply["cardContractId"] != old["cardContractId"]
                    || reply["threshold"]["ccy"] != "EUR"
                    || cents(reply["threshold"]["value"].as_str().ok_or(UNKNOWN)?) != Ok(amount)
                {
                    return Err(UNKNOWN);
                }
                "Fortuneo confirmed the new alert threshold."
            }
            Self::Control(control) => control.submit(s, key)?,
            Self::Payee(payee, owner, nickname) => payee.update(s, key, owner, nickname)?,
            Self::Delete(card) => card.delete(s)?,
            Self::Region(old, block, notify) => old.submit(s, key, block, notify)?,
        };
        Ok(json!({"result":result}))
    }
}
