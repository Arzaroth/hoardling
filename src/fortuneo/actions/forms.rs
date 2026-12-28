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
        "debits" => return debits(s, key, id, None, None, 0, 0).map(|(rows, _)| rows),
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
        _ => return Err(BAD),
    };
    let doc = if page == "subscriptions" {
        let root = ROOT.strip_suffix("/compte-courant").ok_or(BAD)?;
        parse(s.body(request(
            s.client.get(endpoint(&format!("{root}/{path}"))),
            key,
            id,
        ))?)?
    } else {
        fetch(s, key, id, path)?
    };
    let mut rows = table_rows(&doc, page, css)?;
    if page == "limits" {
        extend_card_limits(&doc, &mut rows);
    }
    Ok(rows)
}

fn extend_card_limits(doc: &Html, rows: &mut Vec<Value>) {
    let forms = selector("form[name=AugmentationPlafondsCarteForm]");
    let mut forms = doc.select(&forms);
    let Some(form) = forms.next() else { return };
    if forms.next().is_some() || form.select(&selector("#tabPlafondsActuels")).count() != 1 {
        return;
    }
    for (mode, control, suffix, description) in [
        ("TEMPORAIRE", "deplafonnementInf", "Slider", "Temporary"),
        ("PERMANENT", "deplafonnementSup", "LongueDuree", "Permanent"),
    ] {
        let css = selector(&format!(
            "input#{control}[name=modeDeplafonnement][type=radio][value={mode}]:not([disabled])"
        ));
        if form.select(&css).count() != 1 {
            continue;
        }
        for (field, kind) in [("Paiement", "payments"), ("Retrait", "withdrawals")] {
            let css = selector(&format!(
                "select[name=plafond{field}{suffix}]:not([disabled])"
            ));
            let mut fields = form.select(&css);
            let Some(select) = fields.next() else {
                continue;
            };
            if fields.next().is_some() {
                continue;
            }
            if let Some(options) = limit_choices(select, mode == "TEMPORAIRE") {
                rows.push(
                    json!({"title":format!("{description} · Weekly {kind}"),"options":options}),
                );
            }
        }
    }
}

fn limit_choices(select: scraper::ElementRef<'_>, temporary: bool) -> Option<Vec<i64>> {
    let mut choices = Vec::new();
    let mut previous = None;
    for (index, option) in select.select(&selector(":scope > option")).enumerate() {
        let v = option.value().attr("value")?;
        if v.len() > 9 || !v.bytes().all(|c| c.is_ascii_digit()) || index >= 100 {
            return None;
        }
        let minor = v.parse::<i64>().ok()? * 100;
        match previous {
            None if temporary != (minor > 0) => return None,
            Some(last) if last >= minor => return None,
            Some(_) if option.value().attr("disabled").is_none() => choices.push(minor),
            _ => {}
        }
        previous = Some(minor);
    }
    (!choices.is_empty()).then_some(choices)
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
) -> Result<Vec<u8>> {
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
    Ok(bytes)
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

fn document_types(doc: &Html, account: &str) -> Result<std::collections::BTreeMap<String, String>> {
    let mut types = std::collections::BTreeMap::new();
    let groups = selector("[data-ftodocuments_document_numcontrat]");
    let entries = selector("[data-ftodocuments_document_type]");
    for group in doc
        .select(&groups)
        .filter(|n| n.value().attr("data-ftodocuments_document_numcontrat") == Some(account))
    {
        for entry in group.select(&entries) {
            let code = entry
                .value()
                .attr("data-ftodocuments_document_type")
                .ok_or(BAD)?;
            let title = entry
                .value()
                .attr("data-ftodocuments_document_lib")
                .and_then(|v| label(&json!(v)))
                .ok_or(BAD)?;
            if code.is_empty()
                || code.len() > 48
                || !code
                    .bytes()
                    .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'-' | b'_'))
                || types.insert(title, code.to_owned()).is_some()
            {
                return Err(BAD);
            }
        }
    }
    Ok(types)
}

pub(super) fn statements(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    start: &str,
    end: &str,
    kind: Option<&str>,
    choices: &mut Vec<Choice>,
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
    let types = document_types(&doc, account)?;
    let code = match kind {
        Some(name) => types.get(name).ok_or(STALE)?.as_str(),
        None => "TOUS",
    };
    let limit = ["100", "50"]
        .into_iter()
        .find(|value| {
            doc.select(&selector("select[name=longueur] option:not([disabled])"))
                .any(|n| n.value().attr("value") == Some(*value))
        })
        .unwrap_or("20");
    let fields = statement_fields(start, end, account, code, limit);
    let req = s
        .client
        .post(endpoint(&format!("{base}/rechercher-document.jsp")))
        .form(&fields);
    let result = parse(s.body(request(req, key, id))?)?;
    if statement_account(&result)? != account {
        return Err(BAD);
    }
    let mut rows = table_rows(&result, "documents", "#table_resultat")?;
    let response = |rows: Vec<Value>| json!({"rows":rows,"kinds":types.keys().collect::<Vec<_>>(),"limit":limit});
    let documents = selector("#table_resultat tbody > tr");
    let entries = result.select(&documents).collect::<Vec<_>>();
    if entries.len() != rows.len()
        || !result
            .select(&selector("[data-ftodocuments_verifierdocumentprotege]"))
            .any(|n| {
                n.value()
                    .attr("data-ftodocuments_verifierdocumentprotege")
                    .is_some_and(|v| v.contains("fr/prive/mes-comptes/consulter-doc.jsp'"))
            })
    {
        return Ok(response(rows));
    }
    let supports_code = result
        .select(&selector("[data-ftodocuments_verifiereditiquesucurite]"))
        .any(|n| {
            n.value()
                .attr("data-ftodocuments_verifiereditiquesucurite")
                .is_some_and(|v| v.contains("fr/prive/mes-comptes/valider-securite-document.jsp'"))
        });
    for (row, node) in rows.iter_mut().zip(entries) {
        let attr = |name| node.value().attr(name).and_then(|v| label(&json!(v)));
        if let (Some(reference), Some(title)) = (
            attr("data-ftodocuments_iddocument"),
            attr("data-ftodocuments_libelledocument"),
        ) {
            row["edit"] = json!("pdf");
            choices.push(Choice::Document(Document {
                supports_code,
                kind: code.to_owned(),
                limit,
                reference,
                title,
                account: account.to_owned(),
                id: id.to_owned(),
                start: start.to_owned(),
                end: end.to_owned(),
            }));
        } else {
            choices.push(Choice::Ambiguous);
        }
    }
    Ok(response(rows))
}

const EXTERNAL: &str = "realiser-operations/gerer-comptes-externes";

#[derive(Clone, PartialEq)]
pub(super) struct Payee {
    account: String,
    token: String,
    iban: String,
    owner: String,
    nickname: String,
}

pub(super) fn payees(s: &mut Session, key: &HeaderValue, id: &str) -> Result<Vec<Payee>> {
    let doc = fetch(
        s,
        key,
        id,
        &format!("{EXTERNAL}/consulter-comptes-externes.jsp"),
    )?;
    let fields = doc
        .select(&selector(
            "form[name=ModificationCompteExterneForm] input[name]",
        ))
        .map(|n| n.value().attr("name").unwrap())
        .collect::<Vec<_>>();
    if fields
        != [
            "ribMiseAJour",
            "nomTitulaireMiseAjour",
            "libellePersonnaliseMiseAJour",
        ]
        || doc.select(&selector("#tableRender")).next().is_none()
    {
        return Err(BAD);
    }
    let mut list = Vec::new();
    for row in doc.select(&selector("#tableRender tbody tr")) {
        let Some(token) = row
            .select(&selector("input[id^=ribFormate_compte_]"))
            .next()
            .and_then(|n| n.value().id())
            .and_then(|v| v.strip_prefix("ribFormate_compte_"))
        else {
            continue;
        };
        if token.is_empty()
            || token.len() > 512
            || !token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(BAD);
        }
        let action = format!("modifierCompteExterne('{token}')");
        if !row.select(&selector("a[onclick]")).any(|n| {
            n.value().attr("onclick").is_some_and(|v| {
                v.trim()
                    .trim_start_matches("javascript:")
                    .trim()
                    .trim_end_matches(';')
                    == action
            })
        }) {
            continue;
        }
        let field = |name: &str| -> Result<String> {
            let css = selector(&format!("input[id='{name}_compte_{token}']"));
            let mut matched = row.select(&css);
            let text = matched
                .next()
                .and_then(|v| v.value().attr("value"))
                .ok_or(BAD)?
                .trim();
            if matched.next().is_some() {
                return Err(BAD);
            }
            if text.is_empty() {
                return Ok(String::new());
            }
            label(&json!(text)).ok_or(BAD)
        };
        let iban = field("ribFormate")?;
        if iban.is_empty()
            || list
                .iter()
                .any(|entry: &Payee| entry.token == token || entry.iban == iban)
        {
            return Err(BAD);
        }
        list.push(Payee {
            account: id.into(),
            token: token.into(),
            iban,
            owner: field("nomTitulaire")?,
            nickname: field("libellePersonnalise")?,
        });
    }
    Ok(list)
}

impl Payee {
    pub(super) fn row(&self) -> Value {
        json!({"title":self.owner,"detail":format!("{}\n{}",self.nickname,self.iban).trim(),"edit":"payee","owner":self.owner,"nickname":self.nickname})
    }
    pub(super) fn review(&self, input: &str) -> Result<(Change, String)> {
        let (owner, nickname): (String, String) = serde_json::from_str(input).map_err(|_| BAD)?;
        let common = |c: char| c.is_ascii_alphanumeric() || " /-:().,'+".contains(c);
        let label_char = |c: char| {
            common(c)
                || matches!(c, 'À'..='ÿ' | 'Œ' | 'œ' | 'Ÿ')
                || "’ʼ°_&%@$£¥".contains(c)
                || c.is_whitespace() && !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}')
        };
        if owner.is_empty()
            || owner.len() > 70
            || owner.trim() != owner
            || !owner.chars().all(common)
            || nickname.chars().count() > 40
            || nickname.trim() != nickname
            || !nickname.chars().all(label_char)
            || (owner == self.owner && nickname == self.nickname)
        {
            return Err(BAD);
        }
        let old = if self.nickname.is_empty() {
            "No label"
        } else {
            &self.nickname
        };
        let new = if nickname.is_empty() {
            "No label"
        } else {
            &nickname
        };
        let summary = format!(
            "{}\n\nAccount holder\n{} → {owner}\n\nPersonal label\n{old} → {new}",
            self.iban, self.owner
        );
        Ok((Change::Payee(self.clone(), owner, nickname), summary))
    }

    pub(super) fn update(
        self,
        s: &mut Session,
        key: &HeaderValue,
        owner: String,
        nickname: String,
    ) -> Result<&'static str> {
        if !payees(s, key, &self.account)?.contains(&self) {
            return Err(STALE);
        }
        let url = endpoint(&format!("{ROOT}/{EXTERNAL}/modifier-compte-externe.jsp"));
        let req = request(s.client.post(url), key, &self.account).form(&[
            ("ribMiseAJour", &self.token),
            ("nomTitulaireMiseAjour", &owner),
            ("libellePersonnaliseMiseAJour", &nickname),
        ]);
        let data = s.json(req).map_err(|_| UNKNOWN)?;
        if data["miseAjour"] == "KO" {
            return Ok("Fortuneo declined the beneficiary change.");
        }
        if data["miseAjour"] != "OK" {
            return Err(UNKNOWN);
        }
        let now = payees(s, key, &self.account).map_err(|_| UNKNOWN)?;
        if !now
            .iter()
            .any(|p| p.iban == self.iban && p.owner == owner && p.nickname == nickname)
        {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo confirmed the updated beneficiary.")
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct Control {
    account: String,
    online: bool,
    selected: bool,
    state: String,
    hidden: Vec<(&'static str, String)>,
    card: Option<(String, String)>,
}

pub(super) fn control(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    online: bool,
) -> Result<Control> {
    let (page, radio, name, fields) = if online {
        (
            "paiement-securise-internet",
            "radioBlocageInternet",
            "PaiementSecuriseForm",
            [
                "numeroCtrScrCrt",
                "etatBlocageCarte",
                "noContratCatalogueCarte",
            ],
        )
    } else {
        (
            "paiement-sans-contact",
            "radioPaiementSansContact",
            "PaiementSansContactForm",
            [
                "libelleCarte",
                "numeroCtrScrCrt",
                "etatPaiementSansContactCarte",
            ],
        )
    };
    let doc = fetch(
        s,
        key,
        id,
        &format!("carte-bancaire/initialiser-{page}.jsp"),
    )?;
    let selected = flag(&doc, radio)?;
    let mut result = Control {
        account: id.to_owned(),
        online,
        selected,
        state: String::new(),
        hidden: Vec::new(),
        card: None,
    };
    let form_css = selector(&format!("form[name={name}]"));
    let mut forms = doc.select(&form_css);
    let Some(form) = forms.next() else {
        return Ok(result);
    };
    if forms.next().is_some()
        || !form
            .value()
            .attr("action")
            .is_some_and(|v| v.contains(&format!("/carte-bancaire/{page}.jsp'")))
    {
        return Ok(result);
    }
    for field in fields {
        let css = selector(&format!("input[type=hidden][name={field}]"));
        let mut values = form.select(&css);
        let value = values
            .next()
            .and_then(|n| n.value().attr("value"))
            .ok_or(BAD)?;
        if values.next().is_some() || value.len() > 512 {
            return Err(BAD);
        }
        if field.starts_with("etat") {
            result.state = value.to_owned();
        }
        result.hidden.push((field, value.to_owned()));
    }
    let radio_css = selector(&format!("input[type=radio][name={radio}]:not([disabled])"));
    if result.pending()
        || form.select(&selector("input[name]")).count() != 6
        || form
            .select(&selector("input[type=hidden][name=methode]"))
            .count()
            != 1
        || ![true, false].iter().all(|v| {
            form.select(&radio_css).any(|n| {
                n.value().attr("value") == Some(button(*v))
                    && n.value().attr("onclick").is_some_and(|f| {
                        f.contains(&format!("setMethode('{}')", method(online, *v)))
                    })
            })
        })
    {
        return Ok(result);
    }
    let data = get(s, key, "card-api/v1/cards")?;
    let mut cards = data.as_array().ok_or(BAD)?.iter().filter(|v| {
        v["associatedProducts"]
            .as_array()
            .is_some_and(|a| a.iter().any(|product| product["id"] == id))
            && v["state"] == "ACTIVATED"
            && v["cardDetailedStatus"] == "ACTIVE"
    });
    if let Some(card) = cards.next()
        && cards.next().is_none()
    {
        result.card = Some((
            label(&card["contractId"]).ok_or(BAD)?,
            reports::ending(&card["cardNumber"]).ok_or(BAD)?,
        ));
    }
    Ok(result)
}
fn button(enabled: bool) -> &'static str {
    if enabled {
        "radioBoutonOui"
    } else {
        "radioBoutonNon"
    }
}
fn method(online: bool, enabled: bool) -> &'static str {
    match (online, enabled) {
        (true, true) => "activerBlocage",
        (true, false) => "desactiverBlocage",
        (false, true) => "activerSansContact",
        (false, false) => "desactiverSansContact",
    }
}

impl Control {
    fn pending(&self) -> bool {
        self.state.to_ascii_uppercase().contains("EN_COURS")
    }
    fn title(&self) -> &'static str {
        if self.online {
            "Internet payment blocking"
        } else {
            "Contactless payments"
        }
    }
    pub(super) fn row(&self) -> Value {
        let mut detail = if self.selected {
            "Selected"
        } else {
            "Not selected"
        }
        .to_owned();
        if self.pending() {
            detail = format!("Change pending · {}", self.state);
        }
        if let Some((_, suffix)) = &self.card {
            detail.push_str(&format!(" · •••• {suffix}"));
        }
        json!({"title":self.title(),"detail":detail,"edit":self.card.as_ref().map(|_|"control"),"selected":self.selected})
    }
    pub(super) fn review(&self, input: &str) -> Result<(Change, String)> {
        let (_, suffix) = self.card.as_ref().ok_or(STALE)?;
        if input != (!self.selected).to_string() {
            return Err(STALE);
        }
        let change = if self.selected {
            "On → Off"
        } else {
            "Off → On"
        };
        let warning = if self.online && self.selected {
            "\n\nThis turns off internet payment blocking."
        } else {
            ""
        };
        Ok((
            Change::Control(self.clone()),
            format!("Card •••• {suffix}\n{}\n{change}{warning}", self.title()),
        ))
    }
    pub(super) fn submit(self, s: &mut Session, key: &HeaderValue) -> Result<&'static str> {
        if control(s, key, &self.account, self.online)? != self {
            return Err(STALE);
        }
        let (page, radio) = if self.online {
            ("paiement-securise-internet", "radioBlocageInternet")
        } else {
            ("paiement-sans-contact", "radioPaiementSansContact")
        };
        let path = endpoint(&format!("{ROOT}/carte-bancaire/{page}.jsp"));
        let mut fields = self.hidden.clone();
        fields.push(("methode", method(self.online, !self.selected).to_owned()));
        fields.push((radio, button(!self.selected).to_owned()));
        let req = request(s.client.post(path), key, &self.account).form(&fields);
        let response = s.body(req).map_err(|_| UNKNOWN)?;
        let text = std::str::from_utf8(&response).map_err(|_| UNKNOWN)?;
        if !text.contains(&format!("initialiser-{page}.jsp")) {
            return Err(UNKNOWN);
        }
        let now = control(s, key, &self.account, self.online).map_err(|_| UNKNOWN)?;
        if now.selected == self.selected
            || now.state == self.state
            || now
                .hidden
                .iter()
                .filter(|(k, _)| !k.starts_with("etat"))
                .ne(self.hidden.iter().filter(|(k, _)| !k.starts_with("etat")))
        {
            return Err(UNKNOWN);
        }
        if now.pending() {
            return Ok("Fortuneo reports that the change is pending. Check the card again later.");
        }
        if now.card != self.card {
            return Err(UNKNOWN);
        }
        Ok("Fortuneo confirmed the new card setting.")
    }
}

fn statement_fields<'a>(
    start: &'a str,
    end: &'a str,
    account: &'a str,
    kind: &'a str,
    limit: &'a str,
) -> [(&'static str, &'a str); 9] {
    [
        ("defaultSaisie", "false"),
        ("triColonne", "-3"),
        ("offset", "0"),
        ("client", "true"),
        ("dateDebut", start),
        ("dateFin", end),
        ("compteSelectionne", account),
        ("typeDocumentSelectionne", kind),
        ("longueur", limit),
    ]
}

pub(super) enum DocumentAccess {
    Ready(Value),
    Challenge(DocumentChallenge),
}
pub(super) struct DocumentChallenge(Vec<(String, Zeroizing<String>)>);

fn document_challenge(answer: &str) -> Option<DocumentChallenge> {
    let doc = Html::parse_fragment(answer);
    let groups = selector("#div_secu_forte_otp");
    let mut groups = doc.select(&groups);
    let group = groups.next()?;
    if groups.next().is_some()
        || doc.select(&selector("input[name=otp]")).count() != 1
        || group
            .select(&selector("input[name=otp][type=text]:not([disabled])"))
            .count()
            != 1
    {
        return None;
    }
    let mut fields = Vec::new();
    for field in doc.select(&selector("input[name]:not([disabled])")) {
        let name = field.value().attr("name")?;
        if name == "otp" && field.value().attr("type") == Some("text") {
            continue;
        }
        if field.value().attr("type") != Some("hidden")
            || name.is_empty()
            || name.len() > 96
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
            || statement_fields("", "", "", "", "")
                .iter()
                .any(|(key, _)| *key == name)
            || matches!(name, "otp" | "appelAjax")
            || fields.len() >= 24
            || fields.iter().any(|(n, _)| n == name)
        {
            return None;
        }
        let value = field.value().attr("value")?;
        if value.len() > 2048 {
            return None;
        }
        fields.push((name.to_owned(), Zeroizing::new(value.to_owned())));
    }
    Some(DocumentChallenge(fields))
}

pub(super) struct Document {
    kind: String,
    limit: &'static str,
    supports_code: bool,
    reference: String,
    title: String,
    account: String,
    id: String,
    start: String,
    end: String,
}
impl Document {
    pub(super) fn download(&self, s: &mut Session, key: &HeaderValue) -> Result<DocumentAccess> {
        let base = ROOT.strip_suffix("/compte-courant").ok_or(BAD)?;
        let req = s
            .client
            .post(endpoint(&format!("{base}/consulter-doc.jsp")))
            .form(&[
                ("libelleDocument", self.title.as_str()),
                ("identifiantDocument", self.reference.as_str()),
                ("appelAjax", "true"),
            ]);
        let gate = s.body(request(req, key, &self.id))?;
        let answer = std::str::from_utf8(&gate).map_err(|_| BAD)?;
        if answer.trim() != "afficher_pdf_ok" {
            if self.supports_code
                && let Some(challenge) = document_challenge(answer)
            {
                return Ok(DocumentAccess::Challenge(challenge));
            }
            s.retain_session = true;
            return Err(
                "Fortuneo did not clear this PDF for download. It may require separate bank verification.",
            );
        }
        self.pdf(s, key).map(DocumentAccess::Ready)
    }

    pub(super) fn verify(
        &self,
        s: &mut Session,
        key: &HeaderValue,
        challenge: DocumentChallenge,
        code: &str,
    ) -> Result<Value> {
        if code.len() != 6 || !code.bytes().all(|v| v.is_ascii_digit()) {
            return Err(STALE);
        }
        let mut fields = statement_fields(
            &self.start,
            &self.end,
            &self.account,
            &self.kind,
            self.limit,
        )
        .to_vec();
        fields.extend(
            challenge
                .0
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );
        fields.extend([("otp", code), ("appelAjax", "true")]);
        let base = ROOT.strip_suffix("/compte-courant").ok_or(BAD)?;
        let req = s
            .client
            .post(endpoint(&format!("{base}/valider-securite-document.jsp")))
            .form(&fields);
        let reply = s.body(request(req, key, &self.id))?;
        s.retain_session = true;
        if reply.trim_ascii() != b"document_deverouille_ok" {
            return Err(
                "Fortuneo did not confirm document access. Check the bank response before trying again.",
            );
        }
        Ok(json!({"verified":true}))
    }

    fn pdf(&self, s: &mut Session, key: &HeaderValue) -> Result<Value> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let req=s.client.post(endpoint("mabanque-bff/api/v1/PdfStruts/Ereleve.pdf?source=/sources/bourse&url=afficherDocument.do"))
            .query(&[("identifiantDocument",&self.reference),("libelleDocument",&self.title)])
            .form(&statement_fields(&self.start,&self.end,&self.account,&self.kind,self.limit));
        let data = s.body(request(req, key, &self.id))?;
        if !data.starts_with(b"%PDF-") || !data.trim_ascii_end().ends_with(b"%%EOF") {
            return Err(BAD);
        }
        Ok(json!({"archive":STANDARD.encode(data)}))
    }
}

pub(super) fn debits(
    s: &mut Session,
    key: &HeaderValue,
    id: &str,
    creditor: Option<&str>,
    mandate: Option<&str>,
    minimum: u32,
    maximum: u32,
) -> Result<(Vec<Value>, Vec<Value>)> {
    if maximum != 0 && minimum > maximum || mandate.is_some() && creditor.is_none() {
        return Err(STALE);
    }
    let path = "prelevements/rechercher-prelevement";
    let doc = fetch(
        s,
        key,
        id,
        &format!("{path}/initialiser-rechercher-prelevement.jsp"),
    )?;
    if doc
        .select(&selector(
            "form[name=RecherchePrelevementsForm], #RecherchePrelevementsForm",
        ))
        .next()
        .is_none()
    {
        return Err(BAD);
    }
    let data = doc
        .select(&selector("input[name=mapCoupleCreancierMandatJSON]"))
        .next()
        .and_then(|n| n.value().attr("value"))
        .unwrap_or("{}");
    let map: serde_json::Map<String, Value> = serde_json::from_str(data).map_err(|_| BAD)?;
    let mut creditors = vec![];
    for (code, record) in &map {
        let name = label(&record["nomCreancier"]).ok_or(BAD)?;
        let mandates = record["listeMandat"].as_array().ok_or(BAD)?;
        if code.is_empty()
            || mandates
                .iter()
                .any(|m| m.as_str().is_none_or(str::is_empty))
        {
            return Err(BAD);
        }
        creditors.push(json!({"code":code,"name":name,"mandates":mandates}));
    }
    if let Some(code) = creditor {
        let selected = map.get(code).ok_or(STALE)?;
        if let Some(reference) = mandate
            && !selected["listeMandat"]
                .as_array()
                .ok_or(BAD)?
                .iter()
                .any(|v| v == reference)
        {
            return Err(STALE);
        }
    }
    let req = s
        .client
        .post(endpoint(&format!(
            "{ROOT}/{path}/rechercher-prelevement.jsp"
        )))
        .form(&[
            ("creancierSelectionne", creditor.unwrap_or("")),
            ("mandatSelectionne", mandate.unwrap_or("")),
            ("montantMin", &minimum.to_string()),
            ("montantMax", &maximum.to_string()),
        ]);
    let result = parse(s.body(request(req, key, id))?)?;
    Ok((
        table_rows(&result, "debits", "#tabPrelevements")?,
        creditors,
    ))
}
