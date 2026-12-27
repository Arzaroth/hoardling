use super::*;

const ROOT: &str = "mabanque-bff/api/v1/fr/prive/mes-comptes/compte-courant";
const AREA: &str = "carte-bancaire/initialiser-lutte-fraude-carte-bancaire.jsp";

fn request(req: RequestBuilder, key: &HeaderValue, id: &str) -> RequestBuilder {
    req.header("apikey", key)
        .header("selected-account-id", id)
        .header("selected-account-type", "courant")
        .header(ORIGIN, SITE)
}

fn parse(body: Vec<u8>) -> Result<Html> {
    Ok(Html::parse_document(
        std::str::from_utf8(&body).map_err(|_| BAD)?,
    ))
}

fn fetch(s: &mut Session, key: &HeaderValue, id: &str, path: &str) -> Result<Html> {
    parse(s.body(request(
        s.client.get(endpoint(&format!("{ROOT}/{path}"))),
        key,
        id,
    ))?)
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap()
}

fn flag(doc: &Html, field: &str) -> Result<bool> {
    let nodes = selector(&format!("input[name={field}][checked]"));
    let mut matched = doc.select(&nodes);
    let first = matched.next().ok_or(BAD)?;
    if matched.next().is_some() {
        return Err(BAD);
    }
    match first.value().attr("value") {
        Some("true" | "radioBoutonOui") => Ok(true),
        Some("false" | "radioBoutonNon") => Ok(false),
        _ => Err(BAD),
    }
}

fn describe(block: bool, notify: bool) -> String {
    let state = |x| if x { "On" } else { "Off" };
    format!(
        "Geographic blocking · {}\nGeographic alerts · {}",
        state(block),
        state(notify)
    )
}

#[derive(PartialEq)]
pub(super) struct Region {
    id: String,
    card: String,
    block: bool,
    notify: bool,
}

pub(super) fn region(s: &mut Session, key: &HeaderValue, id: &str) -> Result<Region> {
    let doc = fetch(s, key, id, AREA)?;
    let fields = selector("input[name=libelleCarte]");
    let mut cards = doc.select(&fields);
    let card = cards
        .next()
        .and_then(|e| e.value().attr("value"))
        .filter(|v| !v.is_empty())
        .ok_or(BAD)?;
    if cards.next().is_some()
        || doc
            .select(&selector("input[name=csrfToken]"))
            .next()
            .is_some()
    {
        return Err(BAD);
    }
    Ok(Region {
        id: id.to_owned(),
        card: card.to_owned(),
        block: flag(&doc, "geoBlocking")?,
        notify: flag(&doc, "geoAlerting")?,
    })
}

impl Region {
    pub(super) fn row(&self) -> Value {
        json!({"title":self.card,"detail":describe(self.block,self.notify),"edit":"region","block":self.block,"notify":self.notify})
    }
    pub(super) fn change(&self, input: &str) -> Result<(Change, String)> {
        let (block, notify): (bool, bool) = serde_json::from_str(input).map_err(|_| STALE)?;
        if (block, notify) == (self.block, self.notify) {
            return Err(STALE);
        }
        Ok((
            Change::Region(
                Self {
                    id: self.id.clone(),
                    card: self.card.clone(),
                    block: self.block,
                    notify: self.notify,
                },
                block,
                notify,
            ),
            format!(
                "{}\n\nCurrent\n{}\n\nNew\n{}",
                self.card,
                describe(self.block, self.notify),
                describe(block, notify)
            ),
        ))
    }
    pub(super) fn submit(
        self,
        s: &mut Session,
        key: &HeaderValue,
        block: bool,
        notify: bool,
    ) -> Result<&'static str> {
        if region(s, key, &self.id)? != self {
            return Err(STALE);
        }
        let path = format!("{ROOT}/carte-bancaire/lutte-fraude-carte-bancaire.jsp");
        let req = request(s.client.post(endpoint(&path)), key, &self.id).form(&[
            ("libelleCarte", self.card.as_str()),
            ("geoBlocking", &block.to_string()),
            ("geoAlerting", &notify.to_string()),
        ]);
        let reply = parse(s.body(req).map_err(|_| UNKNOWN)?).map_err(|_| UNKNOWN)?;
        if reply.select(&selector("#confirmFinale")).next().is_none() {
            return Err(UNKNOWN);
        }
        let now = region(s, key, &self.id).map_err(|_| UNKNOWN)?;
        if now.card != self.card || (now.block, now.notify) != (block, notify) {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo confirmed the new geographic protection settings.")
    }
}

pub(super) fn read(s: &mut Session, key: &HeaderValue, page: &str, id: &str) -> Result<Vec<Value>> {
    let (path, css) = match page {
        "subscriptions" => (
            "compte-especes/alertes-sur-comptes/consultation-alerte.jsp",
            "#tabAlertes",
        ),
        "orders" => (
            "realiser-operations/operations-en-cours/initialiser-operations-en-cours.jsp",
            "#tablePonctuelle, #ope_per",
        ),
        "debits" => (
            "prelevements/rechercher-prelevement/initialiser-rechercher-prelevement.jsp",
            "#tabPrelevements",
        ),
        "mandates" => (
            "prelevements/gerer-mes-prelevements/gerer-mes-prelevements.jsp",
            "#tabGestionPrelevements",
        ),
        "limits" => (
            "carte-bancaire/initialiser-augmentation-plafonds-carte.jsp",
            "table.tablePager",
        ),
        "documents" => (
            "releves-documents-consultation/releves-documents-consultation.jsp",
            "#table_resultat, table.table_resultat",
        ),
        "external" => (
            "realiser-operations/gerer-comptes-externes/consulter-comptes-externes.jsp",
            "table.tableRender, #tableRender",
        ),
        "contactless" => (
            "carte-bancaire/initialiser-paiement-sans-contact.jsp",
            "radioPaiementSansContact",
        ),
        "online" => (
            "carte-bancaire/initialiser-paiement-securise-internet.jsp",
            "radioBlocageInternet",
        ),
        _ => return Err(BAD),
    };
    let mut doc = if page == "subscriptions" {
        let root = ROOT.strip_suffix("/compte-courant").ok_or(BAD)?;
        parse(s.body(request(
            s.client.get(endpoint(&format!("{root}/{path}"))),
            key,
            id,
        ))?)?
    } else {
        fetch(s, key, id, path)?
    };
    if page == "debits" {
        if doc
            .select(&selector(
                "form[name=RecherchePrelevementsForm], #RecherchePrelevementsForm",
            ))
            .next()
            .is_none()
        {
            return Err(BAD);
        }
        let req = s
            .client
            .post(endpoint(&format!(
                "{ROOT}/prelevements/rechercher-prelevement/rechercher-prelevement.jsp"
            )))
            .form(&[
                ("creancierSelectionne", ""),
                ("mandatSelectionne", ""),
                ("montantMin", "0"),
                ("montantMax", "0"),
            ]);
        doc = parse(s.body(request(req, key, id))?)?;
    }
    if matches!(page, "contactless" | "online") {
        return Ok(vec![
            json!({"title":if page=="online"{"Internet payment blocking"}else{"Contactless payments"},"detail":if flag(&doc,css)?{"Selected"}else{"Not selected"}}),
        ]);
    }
    table_rows(&doc, page, css)
}

fn table_rows(doc: &Html, page: &str, css: &str) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    let mut found = false;
    for table in doc.select(&selector(css)) {
        found = true;
        let clean = |e: scraper::ElementRef<'_>| {
            e.text()
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let columns = table
            .select(&selector("thead th"))
            .map(clean)
            .collect::<Vec<_>>();
        let cells_selector = selector(":scope > td");
        for row in table.select(&selector("tbody > tr")) {
            let mut cells = row
                .select(&cells_selector)
                .enumerate()
                .filter_map(|(i, cell)| {
                    let text = clean(cell);
                    if text.is_empty()
                        || cell.select(&selector("script,style,form")).next().is_some()
                    {
                        return None;
                    }
                    Some(match columns.get(i).filter(|c| !c.is_empty()) {
                        Some(name) => format!("{name} · {text}"),
                        None => text,
                    })
                });
            if let Some(first) = cells.next() {
                let mut detail = cells.collect::<Vec<_>>().join("\n");
                if page == "orders" {
                    detail.insert_str(
                        0,
                        if table.value().id() == Some("ope_per") {
                            "Recurring\n"
                        } else {
                            "One time\n"
                        },
                    );
                }
                rows.push(json!({"title":first,"detail":detail}));
            }
        }
    }
    if !found {
        return Err(BAD);
    }
    Ok(rows)
}

pub(super) fn history(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    start: &str,
    end: &str,
    format: &str,
) -> Result<Value> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    date_range(start, end)?;
    if !matches!(format, "csv" | "qif" | "txt") {
        return Err(BAD);
    }
    let path = "consulter-situation/telecharger-historique/telechargement-especes.jsp";
    let page = fetch(s, key, id, path)?;
    if !page
        .select(&selector("[name=formatSelectionner]"))
        .any(|n| {
            n.value().attr("value") == Some(format)
                || n.select(&selector("option"))
                    .any(|o| o.value().attr("value") == Some(format))
        })
    {
        return Err(BAD);
    }
    let form = request(s.client.post(endpoint(&format!("{ROOT}/{path}"))), key, id).form(&[
        ("dateRechercheDebut", start),
        ("dateRechercheFin", end),
        ("formatSelectionner", format),
        ("triEnDate", "0"),
    ]);
    let response = s.body(form)?;
    let html = std::str::from_utf8(&response).map_err(|_| BAD)?;
    let filename = regex::Regex::new(r"\bHistoriqueOperations_[0-9]{1,34}\.zip\b")
        .unwrap()
        .find(html)
        .ok_or(BAD)?
        .as_str();
    let download = request(
        s.client.post(endpoint(&format!(
            "mabanque-bff/api/v1/documents/{filename}"
        ))),
        key,
        id,
    )
    .header("content-type", "application/x-www-form-urlencoded")
    .body("");
    let bytes = s.body(download)?;
    if !bytes.starts_with(b"PK\x03\x04") {
        return Err(BAD);
    }
    Ok(json!({"archive":STANDARD.encode(bytes)}))
}

fn date_range(start: &str, end: &str) -> Result<()> {
    let date = |v: &str| {
        time::Date::parse(v, time::macros::format_description!("[day]/[month]/[year]"))
            .map_err(|_| BAD)
    };
    if date(start)? > date(end)? {
        return Err(BAD);
    }
    Ok(())
}

fn statement_account(doc: &Html) -> Result<&str> {
    let options = selector(
        "form[name=RechercherDocumentForm] select[name=compteSelectionne] option[selected]",
    );
    let mut matched = doc.select(&options);
    let account = matched
        .next()
        .and_then(|n| n.value().attr("value"))
        .filter(|v| !v.is_empty() && v.len() <= 64 && v.bytes().all(|c| c.is_ascii_alphanumeric()))
        .ok_or(BAD)?;
    if matched.next().is_some() {
        return Err(BAD);
    }
    Ok(account)
}

pub(super) fn statements(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    start: &str,
    end: &str,
) -> Result<Value> {
    date_range(start, end)?;
    let doc = fetch(
        s,
        key,
        id,
        "releves-documents-consultation/releves-documents-consultation.jsp",
    )?;
    let account = statement_account(&doc)?;
    let base = ROOT.strip_suffix("/compte-courant").ok_or(BAD)?;
    let req = s
        .client
        .post(endpoint(&format!("{base}/rechercher-document.jsp")))
        .form(&[
            ("defaultSaisie", "false"),
            ("triColonne", "-3"),
            ("offset", "0"),
            ("client", "true"),
            ("dateDebut", start),
            ("dateFin", end),
            ("compteSelectionne", account),
            ("typeDocumentSelectionne", "TOUS"),
            ("longueur", "20"),
        ]);
    let result = parse(s.body(request(req, key, id))?)?;
    if statement_account(&result)? != account {
        return Err(BAD);
    }
    let rows = table_rows(&result, "documents", "#table_resultat")?;
    Ok(json!({"rows":rows,"version":0}))
}
