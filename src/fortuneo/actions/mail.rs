use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::blocking::multipart::{Form, Part};
use zeroize::Zeroizing;

const MAX_FILES: usize = 10 * 1024 * 1024;
pub(super) const INVALID_FILE: Failure =
    "Use a PDF, JPEG, PNG, BMP or TIFF file. Total size must be at most 10 MiB.";
const GRAPH: &str = "cockpit-bff/graphql";

fn graphql(s: &mut Session, key: &HeaderValue, body: Value) -> Result<Value> {
    let reply = s.json(post(s, key, GRAPH).json(&body))?;
    if !reply["errors"].is_null() {
        return Err(BAD);
    }
    Ok(reply)
}

pub(super) fn unread_count(s: &mut Session, key: &HeaderValue) -> Result<Option<u64>> {
    let request = post(s, key, "workplace-bff/graphql").json(&json!({
        "operationName":"GetUnreadMessages","variables":{},
        "query":"query GetUnreadMessages { messages { unreadCount __typename } }"
    }));
    match s.json(request) {
        Ok(reply) if reply["errors"].is_null() => {
            Ok(reply["data"]["messages"]["unreadCount"].as_u64())
        }
        Ok(_) | Err(NETWORK | UNAVAILABLE | RATE_LIMIT) => Ok(None),
        Err(error) => Err(error),
    }
}

fn uploads_enabled(s: &mut Session) -> Result<bool> {
    let response = s.dispatch(s.client.get(endpoint("flag-bff/flags/UPLOAD_FCA")))?;
    if response.status() == 404 && !sca_header(&response) {
        return Ok(false);
    }
    let response = Session::classify(response)?;
    if response.status() != 200 {
        return Ok(false);
    }
    let flag: Value = serde_json::from_slice(&read_limited(response, 4096)?).map_err(|_| BAD)?;
    Ok(flag["enabled"] == true)
}

fn valid_id(id: &Value) -> Option<String> {
    let id = match id.as_u64() {
        Some(n) => n.to_string(),
        None => label(id)?,
    };
    (!matches!(id.as_str(), "." | "..")).then_some(id)
}

fn media(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"%PDF-") {
        Some(("pdf", "application/pdf"))
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("png", "image/png"))
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(("jpg", "image/jpeg"))
    } else if bytes.starts_with(b"II*\x00") || bytes.starts_with(b"MM\x00*") {
        Some(("tiff", "image/tiff"))
    } else if bytes.starts_with(b"BM") && bytes.len() >= 26 {
        Some(("bmp", "image/bmp"))
    } else {
        None
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct Message {
    id: i64,
    kind: String,
    title: String,
    text: String,
    date: Option<String>,
    tag: Option<String>,
    files: Vec<Value>,
}
impl Message {
    pub(super) fn read(s: &mut Session, key: &HeaderValue, id: i64, kind: &str) -> Result<Self> {
        let data = graphql(
            s,
            key,
            json!({
                "operationName":"Message","variables":{"id":id,"messageType":kind},
                "query":"query Message($id:Int, $messageType:String) { cockpit { message(id:$id,messageType:$messageType) { id subject messageType mention startDate body attachments { id name expired } } } }"
            }),
        )?;
        let msg = &data["data"]["cockpit"]["message"];
        if msg["id"] != id || msg["messageType"] != kind {
            return Err(BAD);
        }
        let mut text = plain(&msg["body"])?;
        let mut files = Vec::new();
        if !msg["attachments"].is_null() {
            for file in msg["attachments"].as_array().ok_or(BAD)? {
                let name = label(&file["name"]).ok_or(BAD)?;
                if file["expired"] == false && valid_id(&file["id"]).is_some() {
                    files.push(file.clone());
                } else {
                    text.push_str(&format!("\n\nAttachment · {name}"));
                    if file["expired"] == true {
                        text.push_str(" (expired)");
                    }
                }
            }
        }
        Ok(Self {
            id,
            kind: kind.into(),
            title: label(&msg["subject"]).ok_or(BAD)?,
            text,
            date: label(&msg["startDate"]),
            tag: label(&msg["mention"]),
            files,
        })
    }
    pub(super) fn view(&self) -> Value {
        let names = self.files.iter().map(|f| &f["name"]).collect::<Vec<_>>();
        json!({"title":self.title,"text":self.text,"date":self.date,"tag":self.tag,"files":names,"deletable":true})
    }
    pub(super) fn download(
        &self,
        s: &mut Session,
        key: &HeaderValue,
        index: usize,
    ) -> Result<Value> {
        let id = valid_id(&self.files.get(index).ok_or(STALE)?["id"]).ok_or(STALE)?;
        let segment =
            percent_encoding::utf8_percent_encode(&id, percent_encoding::NON_ALPHANUMERIC);
        let req = s
            .client
            .get(endpoint(&format!(
                "cockpit-bff/messages/attachments/{segment}"
            )))
            .header("apikey", key);
        let response = s.send(req)?;
        if response.status() != 200 {
            return Err(BAD);
        }
        let bytes = Zeroizing::new(read_limited(response, MAX_FILES as u64)?);
        let (extension, _) = media(&bytes).ok_or(INVALID_FILE)?;
        Ok(json!({"archive":STANDARD.encode(bytes.as_slice()),"extension":extension}))
    }
    pub(super) fn deletion(&self) -> (Change, String) {
        (
            Change::RemoveMessage(self.clone()),
            format!(
                "{}\n{}\n\nThis deletes the message and its attachments from Fortuneo.",
                self.title,
                self.date.as_deref().unwrap_or_default()
            ),
        )
    }
    pub(super) fn delete(self, s: &mut Session, key: &HeaderValue) -> Result<&'static str> {
        if Self::read(s, key, self.id, &self.kind)? != self {
            return Err(STALE);
        }
        let data=graphql(s,key,json!({
           "operationName":"Mutation","variables":{"ids":[self.id],"messageType":self.kind},
           "query":"mutation Mutation($ids:[Int],$messageType:String){messages{delete(ids:$ids,messageType:$messageType)}}"
        })).map_err(|_|UNKNOWN)?;
        if data["data"]["messages"]["delete"] != json!([self.id]) {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo deleted the message.")
    }
}

#[derive(PartialEq, Clone)]
pub(super) struct Request {
    id: String,
    title: String,
    detail: String,
    step: Option<String>,
}
fn pending(s: &mut Session, key: &HeaderValue) -> Result<Vec<Request>> {
    let data = graphql(
        s,
        key,
        json!({
            "operationName":"Requests","variables":{"status":["PENDING"]},
            "query":"query Requests($status:[String]){cockpit{requests(status:$status){id created status_label description step status}}}"
        }),
    )?;
    let mut list = Vec::new();
    for item in data["data"]["cockpit"]["requests"].as_array().ok_or(BAD)? {
        let id = label(&item["id"]).ok_or(BAD)?;
        if item["status"] != "PENDING" || list.iter().any(|r: &Request| r.id == id) {
            return Err(BAD);
        }
        list.push(Request {
            id,
            title: label(&item["description"]).ok_or(BAD)?,
            detail: format!(
                "{} · {}",
                label(&item["created"]).ok_or(BAD)?,
                label(&item["status_label"]).ok_or(BAD)?
            ),
            step: label(&item["step"]),
        });
    }
    Ok(list)
}

pub(super) fn requests(
    s: &mut Session,
    key: &HeaderValue,
    choices: &mut Vec<Choice>,
) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for request in pending(s, key)? {
        rows.push(json!({"title":request.title,"detail":request.detail,"edit":"read"}));
        choices.push(Choice::Request(request));
    }
    Ok(rows)
}

impl Request {
    fn prompt(&self, s: &mut Session, key: &HeaderValue) -> Result<String> {
        let data = graphql(
            s,
            key,
            json!({
                "operationName":"RequestMessage","variables":{"requestId":self.id},
                "query":"query RequestMessage($requestId:String!){cockpit{requestMessage(requestId:$requestId){subject message}}}"
            }),
        )?;
        let msg = &data["data"]["cockpit"]["requestMessage"];
        let text = plain(&msg["message"])?;
        Ok(match label(&msg["subject"]) {
            Some(subject) => format!("{subject}\n\n{text}"),
            None => text,
        })
    }

    pub(super) fn open(
        &self,
        s: &mut Session,
        key: &HeaderValue,
    ) -> Result<(Value, Option<Topic>)> {
        let prompt = self.prompt(s, key)?;
        let reply = self.step.as_deref() == Some("PIECES_MANQUANTES")
            && self
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'));
        let uploads = reply && uploads_enabled(s)?;
        let data = json!({"title":self.title,"text":prompt,"date":self.detail,"reply":reply,"uploads":uploads});
        let topic = reply.then(|| Topic {
            subject: self.title.clone(),
            uploads,
            required: false,
            destination: Destination::Request(self.clone(), prompt),
        });
        Ok((data, topic))
    }
}

#[derive(Clone)]
enum Destination {
    Contact([i64; 3]),
    Request(Request, String),
}

#[derive(Clone)]
pub(super) struct Topic {
    subject: String,
    uploads: bool,
    required: bool,
    destination: Destination,
}

pub(super) fn topics(
    s: &mut Session,
    key: &HeaderValue,
    choices: &mut Vec<Choice>,
) -> Result<Vec<Value>> {
    let form = get(s, key, &format!("{CONTACT}/choices"))?;
    let uploads = uploads_enabled(s)?;
    let mut rows = Vec::new();
    for need in form["needs"].as_array().ok_or(BAD)? {
        for theme in need["themes"].as_array().ok_or(BAD)? {
            for q in theme["queries"].as_array().ok_or(BAD)? {
                let Some(required) = q["requiredAttachment"].as_bool() else {
                    continue;
                };
                if q["blockedMessageInput"] != false || (required && !uploads) {
                    continue;
                }
                let title = label(&q["label"]).ok_or(BAD)?;
                let path = format!(
                    "{} / {}",
                    label(&need["label"]).ok_or(BAD)?,
                    label(&theme["label"]).ok_or(BAD)?
                );
                let ids = [
                    need["id"].as_i64().ok_or(BAD)?,
                    theme["id"].as_i64().ok_or(BAD)?,
                    q["id"].as_i64().ok_or(BAD)?,
                ];
                let procedure = plain(&q["procedure"]).ok();
                rows.push(json!({"title":title,"detail":path,"edit":"message","procedure":procedure,"required":required,"uploads":uploads}));
                choices.push(Choice::Contact(Topic {
                    subject: format!("{path} / {title}"),
                    uploads,
                    required,
                    destination: Destination::Contact(ids),
                }));
            }
        }
    }
    Ok(rows)
}

struct Document {
    name: String,
    mime: &'static str,
    bytes: Zeroizing<Vec<u8>>,
}
impl Document {
    fn part(self) -> Result<Part> {
        let size = self.bytes.len() as u64;
        Part::reader_with_length(std::io::Cursor::new(self.bytes), size)
            .file_name(self.name)
            .mime_str(self.mime)
            .map_err(|_| BAD)
    }
}
pub(super) struct Letter {
    destination: Destination,
    text: String,
    documents: Vec<Document>,
}

impl Topic {
    pub(super) fn review(
        &self,
        input: &str,
        files: Vec<(String, String)>,
    ) -> Result<(Change, String)> {
        let text = input.trim();
        if (self.required && files.is_empty())
            || (!files.is_empty() && !self.uploads)
            || (text.is_empty()
                && (files.is_empty() || matches!(self.destination, Destination::Contact(_))))
            || input.encode_utf16().count() > 4000
        {
            return Err(STALE);
        }
        let mut documents = Vec::new();
        let mut total = 0;
        let mut summary = format!("{}\n\n{text}", self.subject);
        for (i, (name, data)) in files.into_iter().enumerate() {
            let name = label(&json!(name)).ok_or(INVALID_FILE)?;
            let data = Zeroizing::new(data);
            let bytes = Zeroizing::new(STANDARD.decode(data.as_bytes()).map_err(|_| INVALID_FILE)?);
            total += bytes.len();
            if total > MAX_FILES {
                return Err(INVALID_FILE);
            }
            let (extension, mime) = media(&bytes).ok_or(INVALID_FILE)?;
            let upload = format!("Document {}.{extension}", i + 1);
            summary.push_str(&format!(
                "\n\n{name} · {} bytes\nSend as {upload}",
                bytes.len()
            ));
            documents.push(Document {
                name: upload,
                mime,
                bytes,
            });
        }
        Ok((
            Change::Letter(Letter {
                destination: self.destination.clone(),
                text: text.to_owned(),
                documents,
            }),
            summary,
        ))
    }
}

impl Letter {
    pub(super) fn send(self, s: &mut Session, key: &HeaderValue) -> Result<&'static str> {
        if !self.documents.is_empty() && !uploads_enabled(s)? {
            return Err(STALE);
        }
        match self.destination {
            Destination::Contact(ids) => {
                send(s, key, ids, self.text, self.documents)?;
                Ok("Fortuneo accepted your message.")
            }
            Destination::Request(request, prompt) => {
                if !pending(s, key)?.contains(&request) || request.prompt(s, key)? != prompt {
                    return Err(STALE);
                }
                let mut form = Form::new();
                for doc in self.documents {
                    form = form.part("files", doc.part()?);
                }
                if !self.text.is_empty() {
                    form = form.text("response", self.text);
                }
                let req = post(
                    s,
                    key,
                    &format!("cockpit-bff/requests/{}/response", request.id),
                )
                .multipart(form);
                if s.send(req).map_err(|_| UNKNOWN)?.status() != 204 {
                    return Err(UNKNOWN);
                }
                Ok("Fortuneo accepted your response.")
            }
        }
    }
}
fn send(
    s: &mut Session,
    key: &HeaderValue,
    [need, theme, query]: [i64; 3],
    message: String,
    documents: Vec<Document>,
) -> Result<()> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| BAD)?;
    bytes[6] = bytes[6] & 15 | 64;
    bytes[8] = bytes[8] & 63 | 128;
    let id = format!("{:032x}", u128::from_be_bytes(bytes));
    let session = format!(
        "{}-{}-{}-{}-{}",
        &id[..8],
        &id[8..12],
        &id[12..16],
        &id[16..20],
        &id[20..]
    );
    for doc in documents {
        let form = Form::new()
            .part("files", doc.part()?)
            .text("session-id", session.clone());
        let req = s
            .client
            .post(endpoint("forms-contact-api/v1/attachements"))
            .header(ORIGIN, SITE)
            .multipart(form);
        let response = s.send(req).map_err(|_| UNKNOWN)?;
        if !response.status().is_success() {
            return Err(UNKNOWN);
        }
        let data = read_limited(response, MAX_DENIAL).map_err(|_| UNKNOWN)?;
        let result: Value = serde_json::from_slice(&data).map_err(|_| UNKNOWN)?;
        if !result["errors"].is_null() || result == false {
            return Err(UNKNOWN);
        }
    }
    let req=post(s,key,&format!("{CONTACT}/send")).json(&json!({"needId":need,"themeId":theme,"queryId":query,"message":message,"attachmentsSessionId":session}));
    if s.send(req).map_err(|_| UNKNOWN)?.status() != 202 {
        return Err(UNKNOWN);
    }
    Ok(())
}
