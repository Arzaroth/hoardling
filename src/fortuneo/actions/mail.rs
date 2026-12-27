use super::*;

pub(super) fn message(s: &mut Session, key: &HeaderValue, id: i64, kind: &str) -> Result<Value> {
    let data=s.json(post(s,key,"cockpit-bff/graphql").json(&json!({
        "operationName":"Message","variables":{"id":id,"messageType":kind},
        "query":"query Message($id:Int, $messageType:String) { cockpit { message(id:$id,messageType:$messageType) { id subject messageType body attachments { name expired } } } }"
    })))?;
    let msg = &data["data"]["cockpit"]["message"];
    if msg["id"] != id || msg["messageType"] != kind {
        return Err(BAD);
    }
    let mut text = plain(&msg["body"])?;
    if let Some(files) = msg["attachments"].as_array() {
        for file in files {
            text.push_str(&format!(
                "\n\nAttachment · {}",
                label(&file["name"]).ok_or(BAD)?
            ));
        }
    }
    Ok(json!({"title":label(&msg["subject"]).ok_or(BAD)?,"text":text}))
}

pub(super) fn send(
    s: &mut Session,
    key: &HeaderValue,
    [need, theme, query]: [i64; 3],
    message: String,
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
    let req=post(s,key,&format!("{CONTACT}/send")).json(&json!({"needId":need,"themeId":theme,"queryId":query,"message":message,"attachmentsSessionId":session}));
    if s.send(req).map_err(|_| UNKNOWN)?.status() != 202 {
        return Err(UNKNOWN);
    }
    Ok(())
}
