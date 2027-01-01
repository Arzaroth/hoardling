use super::*;
use crate::engine::{Action::*, Connection, ServiceQuery};
use serde_json::json;

fn exercise(responses: Vec<Response>, run: impl FnOnce(&mut Connection)) {
    let mut replies = replies()
        .into_iter()
        .take(FIRST_HISTORY + 1)
        .chain(responses)
        .enumerate();
    let mut upload_id = None;
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, reply) = replies.next().unwrap();
        if i > FIRST_HISTORY {
            let mut req = builder.build().unwrap();
            let path = req.url().path().to_owned();
            if path.contains("/accounts/item%2D3/") {
                assert_eq!(req.method(), reqwest::Method::GET);
                let args = req
                    .url()
                    .query_pairs()
                    .collect::<std::collections::BTreeMap<_, _>>();
                if path.ends_with("/upcoming-transactions") {
                    if args["family"] == "CARTE" {
                        assert_eq!(args["dateFrom"], "2027-01-31T00:00:00.000Z");
                        assert_eq!(args["dateTo"], args["dateFrom"]);
                    } else {
                        assert_eq!(args["family"], "OPPROG,PRLV,CREDI,TARIF,PROVI");
                    }
                } else if path.contains("/v2/") && path.ends_with("/transactions") {
                    assert_eq!(args["upcomingBookingDate"], "2027-01-31");
                    assert_eq!(args["family"], "CARD_REFUND_DIFF,CARD_PAYMENT_DIFF");
                    assert_eq!(args["state"], "CAPTURED,INITIATED,PENDING");
                    if let Some(value) = args.get("nextCursor") {
                        assert_eq!(value, "next&part");
                    }
                } else if path.ends_with("/transactions") {
                    assert!(
                        req.url().query() == Some("transactionType=CARD")
                            || req.url().query() == Some("onlyResChq=true")
                    );
                }
            }
            if path.ends_with("/update-and-refresh") {
                assert_eq!(
                    path,
                    "/payment-api/v1/beneficiary-check/check_id-2/update-and-refresh"
                );
                assert_eq!(req.method(), reqwest::Method::POST);
                assert_eq!(req.headers()["origin"], SITE);
                let data: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert_eq!(
                    data,
                    json!({"matchedName":"River Test","beneficiaryAccountId":"dest"})
                );
            }
            if path.starts_with("/card-api/v1/cards/") {
                assert_eq!(req.method(), reqwest::Method::GET);
                assert_eq!(path, "/card-api/v1/cards/card%2Fone/transactions/t%3F1");
            }
            if path.ends_with("/rechercher-prelevement.jsp") {
                assert_eq!(req.method(), reqwest::Method::POST);
                let data = req.body().unwrap().as_bytes().unwrap();
                assert!(data==b"creancierSelectionne=&mandatSelectionne=&montantMin=0&montantMax=0" ||
                    data==b"creancierSelectionne=alpha&mandatSelectionne=M%2B1&montantMin=12&montantMax=100");
            }
            if path.starts_with("/cockpit-bff/messages/attachments/") {
                assert_eq!(req.method(), reqwest::Method::GET);
                assert_eq!(path, "/cockpit-bff/messages/attachments/doc%2Ftest");
            }
            if path == "/workplace-bff/graphql" {
                assert_eq!(req.method(), reqwest::Method::POST);
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert_eq!(b["operationName"], "GetUnreadMessages");
                assert_eq!(b["variables"], json!({}));
                assert!(
                    b["query"]
                        .as_str()
                        .unwrap()
                        .contains("messages { unreadCount")
                );
            }
            if path == "/cockpit-bff/graphql" {
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                if matches!(b["operationName"].as_str(), Some("Messages" | "Message")) {
                    assert!(b["query"].as_str().unwrap().contains("mention"));
                }
                if b["operationName"] == "Messages" {
                    assert!(b["query"].as_str().unwrap().contains("numberOfElements"));
                }
                if b["operationName"] == "Mutation" {
                    assert_eq!(b["variables"], json!({"ids":[7],"messageType":"INFO"}));
                    assert!(b["query"].as_str().unwrap().contains("delete(ids:"));
                }
            }
            if path == "/forms-contact-api/v1/attachements" || path.ends_with("/response") {
                assert_eq!(req.method(), reqwest::Method::POST);
                let bytes = req.body_mut().as_mut().unwrap().buffer().unwrap();
                let data = String::from_utf8_lossy(bytes);
                assert!(data.contains("name=\"files\""));
                assert!(data.contains("filename=\"Document 1.pdf\""));
                assert!(!data.contains("Private"));
                assert!(data.contains("%PDF-1.6"));
                if path.ends_with("/response") {
                    assert_eq!(path, "/cockpit-bff/requests/case-1/response");
                    assert!(data.contains("name=\"response\"") && data.contains("Details"));
                } else {
                    let id = data
                        .split("name=\"session-id\"\r\n\r\n")
                        .nth(1)
                        .unwrap()
                        .lines()
                        .next()
                        .unwrap();
                    assert_eq!(id.len(), 36);
                    upload_id = Some(id.to_owned());
                }
            }
            if path == "/cockpit-bff/contact-form/send"
                && let Some(id) = &upload_id
            {
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert_eq!(b["attachmentsSessionId"], *id);
                assert_eq!(b["message"], "Details");
            }
            assert_eq!(req.url().host_str(), Some("api.fortuneo.fr"));
            if matches!(
                req.url().path(),
                "/flag-bff/flags/UPLOAD_FCA"
                    | "/forms-contact-api/v1/attachements"
                    | "/flag-bff/flags/RESTIT_SOLDE_DISTRI"
            ) {
                assert!(!req.headers().contains_key("apikey"));
            } else {
                assert_eq!(req.headers()["apikey"], "fixture");
            }
            if req.url().path().contains("/mabanque-bff/") {
                assert_eq!(req.headers()["selected-account-id"], "item-3");
                assert_eq!(req.headers()["selected-account-type"], "courant");
            }
            if req.url().path().ends_with("/rechercher-document.jsp")
                || path.ends_with("/Ereleve.pdf")
                || path.ends_with("/valider-securite-document.jsp")
            {
                let data = std::str::from_utf8(req.body().unwrap().as_bytes().unwrap()).unwrap();
                if data.contains("dateDebut=02%2F01") {
                    assert!(data.ends_with("&typeDocumentSelectionne=RELEVE&longueur=100"));
                } else {
                    assert!(data.contains("&typeDocumentSelectionne=TOUS&longueur=20"));
                }
            }
            if req.url().path().ends_with("/valider-securite-document.jsp") {
                assert_eq!(req.method(), reqwest::Method::POST);
                let body = std::str::from_utf8(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert!(body.contains("compteSelectionne=first&"));
                assert!(body.ends_with("&nonce=fixture%26test&otp=012345&appelAjax=true"));
            }
            if req.url().path().ends_with("/Ereleve.pdf") {
                assert_eq!(
                    req.url()
                        .query_pairs()
                        .find(|(k, _)| k == "libelleDocument")
                        .unwrap()
                        .1,
                    "Test & data"
                );
                assert_eq!(
                    req.url()
                        .query_pairs()
                        .find(|(k, _)| k == "identifiantDocument")
                        .unwrap()
                        .1,
                    "doc-test"
                );
            }
            if req.url().path().ends_with("/modifier-compte-externe.jsp") {
                assert_eq!(req.method(), reqwest::Method::POST);
                assert_eq!(req.body().unwrap().as_bytes().unwrap(),b"ribMiseAJour=test-key&nomTitulaireMiseAjour=Updated&libellePersonnaliseMiseAJour=%C3%89t%C3%A9+%26+c%C5%93ur");
            }
            if path.starts_with("/customer-alert/")
                && req.method() != reqwest::Method::GET
                && !path.ends_with("/bank/ref")
            {
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert_eq!(b["status"], "ACTIVATED");
                assert_eq!(b["cardContractId"], "ALL");
                assert_eq!(b["threshold"]["ccy"], "EUR");
                if req.method() == reqwest::Method::POST {
                    assert!(path.ends_with("/bank"));
                    assert!(b.get("id").is_none());
                    assert_eq!(b["type"], "CARD_REMOTE");
                    assert_eq!(b["threshold"]["value"], "0.0");
                    assert_eq!(b["media"], json!([{"type":"SMS"}]));
                } else {
                    assert_eq!(req.method(), reqwest::Method::PATCH);
                    assert!(path.ends_with("/bank/card-one"));
                    assert_eq!(b["id"], "card-one");
                    assert_eq!(b["type"], "CARD_PROXIMITY");
                    assert_eq!(b["accountId"], "original");
                    match b["threshold"]["value"].as_str().unwrap() {
                        "150" => assert_eq!(b["media"], json!([{"type":"PUSH"}])),
                        "200.00" => assert_eq!(b["media"], json!([])),
                        _ => panic!(),
                    }
                }
            } else if req.method() == reqwest::Method::PATCH {
                assert!(req.url().path().ends_with("/bank/ref"));
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                assert_eq!(b["threshold"]["value"], "8.75");
            }
        }
        Ok(reply)
    });
    let mut conn = bank.connect(&mut synthetic_answer).unwrap();
    let time = conn.refresh().unwrap().received_at;
    run(&mut conn);
    assert_eq!(conn.cached().unwrap().received_at, time);
    drop(conn);
    assert!(replies.next().is_none());
}
fn open(page: &str) -> crate::engine::Action {
    Open {
        page: page.into(),
        account: 0,
    }
}
fn review(version: u64, input: &str) -> crate::engine::Action {
    Review {
        version,
        index: 0,
        input: input.into(),
    }
}

#[test]
fn correspondence_and_name_check() {
    let inbox = r#"{"data":{"cockpit":{"messages":{"list":{"currentPage":1,"numberOfPages":1,"content":[{"id":7,"messageType":"INFO","subject":"Update","isRead":false}]}}}}}"#;
    let mail = r#"{"data":{"cockpit":{"message":{"id":7,"messageType":"INFO","subject":"Update","body":"<p>New <b>message</b></p>","attachments":[{"name":"Letter"}]}}}}"#;
    let choices = r#"{"needs":[{"id":1,"label":"A","themes":[{"id":2,"label":"B","queries":[{"requiredAttachment":true},{"id":3,"label":"C","requiredAttachment":false,"blockedMessageInput":false,"procedure":""}]}]}]}"#;
    exercise(
        vec![
            body(inbox),
            body(mail.replace(":7", ":8")),
            body(mail),
            body(choices),
            body(r#"{"enabled":false}"#),
            status(202),
            body(choices),
            body(r#"{"enabled":false}"#),
            status(500),
            body(PRODUCTS),
            body(r#"{"title":"Name check","message":"<p>Response</p>","activeFeature":true}"#),
            body("{}"),
        ],
        |c| {
            let list = c
                .action(Mailbox {
                    page: 1,
                    unread: false,
                })
                .unwrap();
            assert_eq!(list["rows"][0]["unread"], true);
            assert!(
                c.action(Select {
                    version: 1,
                    index: 0
                })
                .is_err()
            );
            assert_eq!(
                c.action(Select {
                    version: 1,
                    index: 0
                })
                .unwrap()["text"],
                "New message\n\nAttachment · Letter"
            );
            assert_eq!(
                c.action(open("contact")).unwrap()["rows"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            assert!(c.action(review(2, "")).is_err());
            let reply = c.action(review(2, "Hello")).unwrap();
            assert_eq!(reply["summary"], "A / B / C\n\nHello");
            assert!(c.action(Confirm { version: 3 }).is_ok());
            assert!(c.action(Confirm { version: 3 }).is_err());
            c.action(open("contact")).unwrap();
            c.action(review(5, "Hello")).unwrap();
            assert!(c.action(Confirm { version: 6 }).is_err());
            assert!(c.action(Confirm { version: 6 }).is_err());
            c.service_info(ServiceQuery::Directory).unwrap();
            let verify = || Verify {
                version: 1,
                source: 0,
                target: 1,
            };
            assert_eq!(c.action(verify()).unwrap()["text"], "Response");
            assert!(c.action(verify()).is_err());
        },
    )
}

#[test]
fn thresholds_refetch_and_reject_duplicate_or_stale_confirmation() {
    let original = r#"[{"type":"Balance","id":"ref","status":"On","media":[{"type":"SMS"}],"threshold":{"value":"4.00","ccy":"EUR"}},{}]"#;
    exercise(
        vec![
            body(original),
            body("[]"),
            body(original),
            body(original),
            body(r#"{"id":"ref","threshold":{"value":"8.75","ccy":"EUR"}}"#),
            body(original),
            body(original),
            body("{}"),
        ],
        |c| {
            for v in [1, 4, 7] {
                let data = c.action(open("thresholds")).unwrap();
                assert_eq!(data["rows"][0]["detail"], "On · SMS · 4,00\u{a0}€");
                assert!(c.action(review(v, "4")).is_err());
                assert!(
                    c.action(Select {
                        version: v,
                        index: 0
                    })
                    .is_err()
                );
                let summary = c.action(review(v, "8.75")).unwrap();
                assert_eq!(summary["version"], v + 1);
                let result = c.action(Confirm { version: v + 1 });
                assert_eq!(result.is_ok(), v == 4);
                assert!(c.action(Confirm { version: v + 1 }).is_err());
            }
        },
    );
}

#[test]
fn selected_account_forms_and_approved_region_change() {
    let region = r#"<input name="libelleCarte" value="Synthetic"><input name="geoBlocking" checked value="true"><input name="geoAlerting" checked value="false">"#;
    let contactless = r#"<input name="radioPaiementSansContact" checked value="radioBoutonOui">"#;
    let mut replies = vec![
        body(region),
        body(region),
        body("<div id=confirmFinale></div>"),
        body(region.replace("false", "true")),
        body(contactless),
        body(contactless.replace("radioPaiementSansContact", "radioBlocageInternet")),
        body(""),
        body(region.replace("false", "other")),
    ];
    for id in [
        "tablePonctuelle",
        "tabGestionPrelevements",
        "unused",
        "table_resultat",
        "tableRender",
    ] {
        replies.push(body(format!("<table class='tablePager' id='{id}'><thead><tr><th>Title</th></tr></thead><tbody><tr><td>First</td><td>Detail</td><td></td></tr></tbody></table>")));
    }
    replies.push(body("unrecognized"));
    exercise(replies, |c| {
        assert_eq!(c.action(open("region")).unwrap()["rows"][0]["block"], true);
        assert!(c.action(review(1, "[true,false]")).is_err());
        c.action(review(1, "[true,true]")).unwrap();
        assert!(c.action(Confirm { version: 2 }).is_ok());
        for page in ["contactless", "online"] {
            assert_eq!(
                c.action(open(page)).unwrap()["rows"][0]["detail"],
                "Selected"
            );
        }
        assert!(c.action(open("region")).is_err());
        assert!(c.action(open("region")).is_err());
        for page in ["orders", "mandates", "limits", "documents", "external"] {
            let report = c.action(open(page)).unwrap();
            assert_eq!(report["rows"][0]["title"], json!("Title · First"));
        }
        assert!(c.action(open("orders")).is_err());
        assert!(c.action(open("unknown")).is_err());
    })
}

#[test]
fn archive_comes_only_from_the_bank_and_for_a_selected_current_account() {
    let choose = "<input name='formatSelectionner' value='csv'>";
    let link = "HistoriqueOperations_123.zip";
    let init = "<form name='RecherchePrelevementsForm'></form>";
    let results = "<table id='tabPrelevements'><tbody><tr><td>Monthly</td></tr></tbody></table>";
    exercise(
        vec![
            body(
                r#"[{"id":"item-3","iban":"XX000000000000000000","visible":true,"restricted":false}]"#,
            ),
            body(init),
            body(results),
            body(""),
            body(choose),
            body(link),
            body("error"),
            body(choose),
            body(link),
            body(b"PK\x03\x04example"),
        ],
        |c| {
            assert_eq!(
                c.action(open("iban")).unwrap()["rows"][0]["detail"],
                "XX00 0000 0000 0000 0000"
            );
            assert_eq!(
                c.action(open("debits")).unwrap()["rows"][0]["title"],
                "Monthly"
            );
            assert!(c.action(open("debits")).is_err());
            let download = |start: &str| History {
                account: 0,
                start: start.into(),
                end: "30/04/2026".into(),
                format: "csv".into(),
            };
            assert!(c.action(download("31/05/2026")).is_err());
            assert!(c.action(download("01/04/2026")).is_err());
            assert!(c.action(download("01/04/2026")).unwrap()["archive"].is_string());
        },
    )
}

#[test]
fn inbox_page_identity_and_disambiguation() {
    let list = r#"{"data":{"cockpit":{"messages":{"list":{"currentPage":2,"numberOfPages":3,"content":[]}}}}}"#;
    let alerts = r#"[{"type":"Balance","id":"a","status":"On","media":[],"threshold":{"value":"4","ccy":"EUR"}},{"type":"Balance","id":"b","status":"On","media":[],"threshold":{"value":"4","ccy":"EUR"}}]"#;
    exercise(
        vec![
            body(list),
            body(list),
            body(alerts),
            body("<table id='tabAlertes'></table>"),
        ],
        |c| {
            let page = |page| Mailbox { page, unread: true };
            assert!(c.action(page(0)).is_err());
            assert!(c.action(page(1)).is_err());
            assert_eq!(c.action(page(2)).unwrap()["more"], true);
            let result = c.action(open("thresholds")).unwrap();
            assert_eq!(result["rows"][1]["edit"], Value::Null);
            assert!(c.action(review(4, "8.75")).is_err());
            assert_eq!(c.action(open("subscriptions")).unwrap()["rows"], json!([]));
        },
    )
}

#[test]
fn statement_search_binds_the_selected_account() {
    let form = "<form name=RechercherDocumentForm><select name=compteSelectionne><option selected value=first>Example</option></select></form><table id=table_resultat><tbody><tr><td>Statement</td></tr></tbody></table>";
    exercise(
        vec![
            body(form),
            body(form.replace("first", "second")),
            body(form),
            body(form),
        ],
        |c| {
            let query = || Statements {
                kind: None,
                account: 0,
                start: "01/01/2026".into(),
                end: "31/01/2026".into(),
            };
            assert!(c.action(query()).is_err());
            assert_eq!(c.action(query()).unwrap()["rows"][0]["title"], "Statement");
        },
    );
}

#[test]
fn edit_account_holder_and_label_only_for_the_reviewed_external_account() {
    let form = r#"<form name="ModificationCompteExterneForm"><input name="ribMiseAJour"><input name="nomTitulaireMiseAjour"><input name="libellePersonnaliseMiseAJour"></form>
    <table id="tableRender"><tbody><tr><td>
    <input id="ribFormate_compte_test-key" value="XX00 1111">
    <input id="nomTitulaire_compte_test-key" value="Example">
    <input id="libellePersonnalise_compte_test-key" value="">
    <a onclick="javascript: modifierCompteExterne('test-key');">Change</a>
    </td></tr></tbody></table>"#;
    let new = form
        .replace("Example", "Updated")
        .replace("value=\"\"", "value=\"Été &amp; cœur\"");
    let success = r#"{"miseAjour":"OK"}"#;
    let input = r#"["Updated","Été & cœur"]"#;
    for (expected, mut results) in [
        (true, vec![body(form), body(success), body(&*new)]),
        (true, vec![body(form), body(r#"{"miseAjour":"KO"}"#)]),
        (false, vec![body(&*new)]),
        (false, vec![body(form), body("{}")]),
        (false, vec![body(form), body(success), body(form)]),
    ] {
        let mut responses = vec![body(form)];
        responses.append(&mut results);
        exercise(responses, |c| {
            let list = c.action(open("payees")).unwrap();
            assert_eq!(list["rows"][0]["owner"], "Example");
            assert!(!list.to_string().contains("test-key"));
            for bad in [
                r#"["Example",""]"#,
                r#"["","Home"]"#,
                r#"["<script>","Home"]"#,
                r#"["Été","Home"]"#,
                r#"["Example","<Home>"]"#,
                r#"["Example","Home\nTwo"]"#,
                r#"["Example","Home\u2028Two"]"#,
            ] {
                assert!(c.action(review(1, bad)).is_err());
            }
            let summary = c.action(review(1, input)).unwrap();
            assert!(
                summary["summary"]
                    .as_str()
                    .unwrap()
                    .contains("No label → Été & cœur")
            );
            assert!(
                summary["summary"]
                    .as_str()
                    .unwrap()
                    .contains("Example → Updated")
            );
            assert_eq!(c.action(Confirm { version: 2 }).is_ok(), expected);
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
    exercise(vec![body(form)], |c| {
        c.action(open("payees")).unwrap();
        let change = |length| review(1, &json!(["Example", "é".repeat(length)]).to_string());
        assert!(c.action(change(41)).is_err());
        assert!(c.action(change(40)).is_ok());
    });
    for bad in [
        form.replace("test-key", ".."),
        form.replace("ribMiseAJour", "missing"),
        form.replace("value=\"XX00 1111\"", "value=\"\""),
    ] {
        exercise(vec![body(bad)], |c| {
            assert!(c.action(open("payees")).is_err());
        });
    }
}

#[test]
fn card_control_requires_an_enabled_form_and_the_same_active_card() {
    let account = r#"[{"contractId":"id","cardNumber":"****1234","state":"ACTIVATED","cardDetailedStatus":"ACTIVE","associatedProducts":[{"id":"item-3"}]}]"#;
    let form = r#"<form name="PaiementSecuriseForm" action="javascript:handleLegacyForm('fr/prive/mes-comptes/compte-courant/carte-bancaire/paiement-securise-internet.jsp', 'form')">
    <input type=hidden name=numeroCtrScrCrt value='fixture'><input type=hidden name=etatBlocageCarte value='actif'><input type=hidden name=noContratCatalogueCarte value='product'><input type=hidden name=methode value='activerBlocage'>
    <input type=radio name=radioBlocageInternet value=radioBoutonOui checked onclick="setMethode('activerBlocage')">
    <input type=radio name=radioBlocageInternet value=radioBoutonNon onclick="setMethode('desactiverBlocage')"></form>"#;
    for online in [true, false] {
        let page = if online { "online" } else { "contactless" };
        let form = if online {
            form.to_owned()
        } else {
            form.replace("PaiementSecuriseForm", "PaiementSansContactForm")
                .replace("paiement-securise-internet", "paiement-sans-contact")
                .replace("radioBlocageInternet", "radioPaiementSansContact")
                .replace("etatBlocageCarte", "etatPaiementSansContactCarte")
                .replace("noContratCatalogueCarte", "libelleCarte")
                .replace("verBlocage", "verSansContact")
        };
        let redirect = if online {
            "initialiser-paiement-securise-internet.jsp"
        } else {
            "initialiser-paiement-sans-contact.jsp"
        };
        let updated = form
            .replace("Oui checked", "Oui")
            .replace("Non onclick", "Non checked onclick")
            .replace("'actif'", "'inactif'");
        let pending = updated.replace("'inactif'", "'EN_COURS_DESACTIVATION'");
        for (ok, mut replies) in [
            (
                true,
                vec![
                    body(&*form),
                    body(account),
                    body(redirect),
                    body(&*updated),
                    body(account),
                ],
            ),
            (
                true,
                vec![body(&*form), body(account), body(redirect), body(&*pending)],
            ),
            (false, vec![body(&*pending)]),
            (
                false,
                vec![body(&*form), body(account), body("unrecognized")],
            ),
            (
                false,
                vec![
                    body(&*form),
                    body(account),
                    body(redirect),
                    body(&*form),
                    body(account),
                ],
            ),
        ] {
            let mut initial = vec![body(&*form), body(account)];
            initial.append(&mut replies);
            exercise(initial, |c| {
                let reply = c.action(open(page)).unwrap();
                assert_eq!(reply["rows"][0]["edit"], "control");
                assert!(c.action(review(1, "true")).is_err());
                assert!(
                    c.action(review(1, "false")).unwrap()["summary"]
                        .as_str()
                        .unwrap()
                        .contains("1234")
                );
                assert_eq!(c.action(Confirm { version: 2 }).is_ok(), ok);
                assert!(c.action(Confirm { version: 2 }).is_err());
            });
        }
        exercise(
            vec![
                body(&*pending),
                body(form.replace("Oui checked", "Oui disabled checked")),
            ],
            |c| {
                assert!(
                    c.action(open(page)).unwrap()["rows"][0]["detail"]
                        .as_str()
                        .unwrap()
                        .contains("pending")
                );
                assert!(c.action(review(1, "true")).is_err());
                assert!(c.action(open(page)).unwrap()["rows"][0]["edit"].is_null());
            },
        );
    }
}

#[test]
fn legacy_forms_reject_stale_settings_and_missing_confirmation() {
    let region = r#"<input name="libelleCarte" value="Synthetic"><input name="geoBlocking" checked value="true"><input name="geoAlerting" checked value="false">"#;
    let changed = region.replace("false", "true");
    for mut checks in [
        vec![body(&*changed)],
        vec![body(region), body("pending")],
        vec![
            body(region),
            body("<div id=confirmFinale></div>"),
            body(region),
        ],
    ] {
        let mut responses = vec![body(region)];
        responses.append(&mut checks);
        exercise(responses, |c| {
            c.action(open("region")).unwrap();
            c.action(review(1, "[true,true]")).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
    let radio = r#"<input name="geoBlocking" checked value="true">"#;
    let csrf = "<input name=csrfToken>";
    exercise(
        vec![
            body(format!("{region}{radio}")),
            body(format!("{region}{csrf}")),
            body("<table id=ope_per><tbody><tr><td>Monthly</td></tr></tbody></table>"),
            body("<select name=formatSelectionner><option value=qif>QIF</option></select>"),
        ],
        |c| {
            assert!(c.action(open("region")).is_err());
            assert!(c.action(open("region")).is_err());
            let reply = c.action(open("orders")).unwrap();
            assert!(
                reply["rows"][0]["detail"]
                    .as_str()
                    .unwrap()
                    .contains("Recurring")
            );
            let download = |format: &str| History {
                account: 0,
                start: "02/03/2026".into(),
                end: "05/03/2026".into(),
                format: format.into(),
            };
            assert!(c.action(download("exe")).is_err());
            assert!(c.action(download("csv")).is_err());
        },
    );
}

#[test]
fn invoices_require_current_statement_selection_and_explicit_pdf_clearance() {
    let form = r#"<form name=RechercherDocumentForm data-ftodocuments_verifierdocumentprotege="javascript:handleLegacyForm('fr/prive/mes-comptes/consulter-doc.jsp','x')"><select name=compteSelectionne><option selected value=first>Example</option></select></form><table id=table_resultat><tbody><tr><td>Report</td></tr><tr data-ftodocuments_iddocument="doc-test" data-ftodocuments_libelledocument="Test &amp; data"><td>Statement</td></tr></tbody></table>"#;
    let ok = || body("afficher_pdf_ok");
    exercise(
        vec![
            body(form),
            body(form),
            body("<form>otp</form>"),
            ok(),
            body("invalid"),
            ok(),
            body("%PDF-1.6\n%%EOF\n"),
        ],
        |c| {
            let doc = c
                .action(Statements {
                    kind: None,
                    account: 0,
                    start: "01/01/2026".into(),
                    end: "31/01/2026".into(),
                })
                .unwrap();
            assert_eq!(doc["rows"][1]["edit"], "pdf");
            assert!(doc["rows"][0]["edit"].is_null());
            assert!(!doc.to_string().contains("doc-test"));
            assert!(
                c.action(Select {
                    version: 0,
                    index: 1
                })
                .is_err()
            );
            let download = || Select {
                version: 1,
                index: 1,
            };
            assert!(c.action(download()).is_err());
            assert!(c.action(download()).is_err());
            assert!(c.action(download()).unwrap()["archive"].is_string());
        },
    );
}

#[test]
fn protected_document_challenges_are_single_use_and_bound_to_selection() {
    let form = r#"<form name=RechercherDocumentForm data-ftodocuments_verifiereditiquesucurite="javascript:handleLegacyForm('fr/prive/mes-comptes/valider-securite-document.jsp','x')" data-ftodocuments_verifierdocumentprotege="javascript:handleLegacyForm('fr/prive/mes-comptes/consulter-doc.jsp','x')"><select name=compteSelectionne><option selected value=first>Example</option></select></form><table id=table_resultat><tbody><tr data-ftodocuments_iddocument="doc-test" data-ftodocuments_libelledocument="Test &amp; data"><td>Statement</td></tr></tbody></table>"#;
    let otp = r#"<div id=div_secu_forte_otp><input name=otp type=text><input type=hidden name=nonce value="fixture&amp;test"></div>"#;
    exercise(
        vec![
            body(form),
            body(form),
            body(otp.replace("nonce", "compteSelectionne")),
            body(format!("{otp}<input type=text name=otp>")),
            body(otp),
            body(otp),
            body(otp),
            body(otp),
            body("rejected"),
            body(otp),
            body("document_deverouille_ok"),
        ],
        |c| {
            c.action(Statements {
                kind: None,
                account: 0,
                start: "01/01/2026".into(),
                end: "31/01/2026".into(),
            })
            .unwrap();
            let select = || Select {
                version: 1,
                index: 0,
            };
            let answer = |challenge, code: Option<&str>| DocumentCode {
                version: 1,
                index: 0,
                challenge,
                code: code.map(str::to_owned),
            };
            let code = Some("012345");
            assert!(c.action(select()).is_err());
            assert!(c.action(select()).is_err());
            assert_eq!(c.action(select()).unwrap(), json!({"challenge":1}));
            assert_eq!(
                c.action(answer(1, None)).unwrap(),
                json!({"cancelled":true})
            );
            assert!(c.action(answer(1, code)).is_err());
            c.action(select()).unwrap();
            assert!(c.action(answer(1, code)).is_err());
            c.action(select()).unwrap();
            assert!(c.action(answer(3, Some("01234a"))).is_err());
            c.action(select()).unwrap();
            assert!(c.action(answer(4, code)).is_err());
            c.action(select()).unwrap();
            assert_eq!(c.action(answer(5, code)).unwrap(), json!({"verified":true}));
            assert!(c.action(answer(5, code)).is_err());
        },
    );
}

fn compressed(names: &[&str], data: &[u8]) -> Vec<u8> {
    use std::io::{Cursor, Write};
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for name in names {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}
fn archived(bytes: Vec<u8>, valid: bool) -> Value {
    let mut result = Value::Null;
    exercise(
        vec![
            body("<input name=formatSelectionner value=txt>"),
            body("HistoriqueOperations_123.zip"),
            body(bytes),
        ],
        |c| {
            let action = |account| Archive {
                account,
                start: "01/03/2026".into(),
                end: "30/04/2026".into(),
            };
            assert!(c.action(action(99)).is_err());
            let reply = c.action(action(0));
            assert_eq!(reply.is_ok(), valid);
            if let Ok(rows) = reply {
                result = rows;
            }
        },
    );
    result
}

#[test]
fn searchable_archive_preserves_dates_duplicates_and_minor_units() {
    let header = "Date opération\tDate valeur\tlibellé\tDébit\tCrédit\t\r\n";
    let debit = "05/03/2026\t06/03/2026\tCafé\t-1 004,65\t\r\n";
    let credit = "04/04/2026\t05/04/2026\tVirement\t\t32,00\t\r\n";
    let names = ["test.TXT"];
    let bytes = encoding_rs::WINDOWS_1252
        .encode(&format!("{header}{debit}{credit}{debit}"))
        .0
        .into_owned();
    let response = archived(compressed(&names, &bytes), true);
    let rows = response["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0],
        json!({"day":"04/04/2026","value":"05/04/2026","title":"Virement","minor":3200})
    );
    assert_eq!(
        rows[1],
        json!({"day":"05/03/2026","value":"06/03/2026","title":"Café","minor":-100465})
    );
    assert_eq!(rows[1], rows[2]);
    assert!(response.get("archive").is_none());
    assert_eq!(
        archived(compressed(&names, header.as_bytes()), true),
        json!({"rows":[]})
    );
    for invalid in [
        "short",
        "01/03/2026\t01/03/2026\ttest\t-1\t2",
        "05/03/2026\t06/03/2026\t\t-2\t",
        "31/02/2026\t01/03/2026\ttest\t-1\t",
        "05/03/2026\t06/03/2026\ttest\t2\t",
        "05/03/2026\t06/03/2026\ttest\t\t-2",
    ] {
        archived(
            compressed(&names, format!("{header}{debit}{invalid}").as_bytes()),
            false,
        );
    }
    for bad in [
        b"PK\x03\x04invalid".to_vec(),
        compressed(&names, b"header"),
        compressed(&["test.csv"], header.as_bytes()),
        compressed(&["a.txt", "b.txt"], header.as_bytes()),
        compressed(&names, &vec![0; 8 * 1024 * 1024 + 1]),
    ] {
        archived(bad, false);
    }
}

#[test]
fn approval_devices_omit_identifiers_and_never_expose_management_actions() {
    exercise(
        vec![
            body(
                r#"{"pendingEnrollment":true,"enrolledDeviceInfo":[{"deviceInfo":{"serialNumber":"test-serial","vendor":"Test","model":"Phone","biometryActivation":"Active"},"enrollmentType":"Mobile","creationDate":"2026-03-01","lastUpdateDate":"2026-03-02"}],"allowedActions":[{"action":"Remove","allowed":true}]}"#,
            ),
            body(r#"{"pendingEnrollment":false,"enrolledDeviceInfo":[]}"#),
            body(r#"{"pendingEnrollment":false,"enrolledDeviceInfo":[{}]}"#),
        ],
        |c| {
            let response = c.action(open("devices")).unwrap();
            assert_eq!(response["rows"][0]["title"], "Device registration pending");
            assert_eq!(response["rows"][1]["title"], "Test Phone");
            assert!(
                response["rows"][1]["detail"]
                    .as_str()
                    .unwrap()
                    .contains("Active")
            );
            assert!(!response.to_string().contains("test-serial"));
            assert!(!response.to_string().contains("Remove"));
            assert_eq!(c.action(open("devices")).unwrap()["rows"], json!([]));
            assert!(c.action(open("devices")).is_err());
        },
    );
}

#[test]
fn card_report_links_only_matching_accounts_and_discloses_no_reference() {
    exercise(
        vec![body(
            r#"[{"description":{"name":"Synthetic"},"cardNumber":"secret0987","creationDate":"2026-03-01","associatedProducts":[{"id":"item-3"},{"id":"unknown"}],"services":[{"paymentServiceId":"Online","state":"ON","eligible":true},{"paymentServiceId":"Other","eligible":false}]},{"description":{"name":"Different"},"associatedProducts":[{"id":"unrelated"}]}]"#,
        )],
        |c| {
            let result =
                serde_json::to_value(c.service_info(ServiceQuery::Cards).unwrap()).unwrap();
            let first = result["report"][0].to_string();
            assert!(first.contains("Current account") && first.contains("2026-03-01"));
            assert!(first.contains("Eligible") && first.contains("Ineligible"));
            assert!(!first.contains("item-3") && !first.contains("secret"));
            assert!(!result["report"][1].to_string().contains("Linked account"));
        },
    );
}

#[test]
fn weekly_card_limit_choices_only_include_supported_enabled_options() {
    let form = r#"<form name=AugmentationPlafondsCarteForm>
      <table id=tabPlafondsActuels class=tablePager><tbody><tr><td>Current</td></tr></tbody></table>
      <input type=radio name=modeDeplafonnement value=TEMPORAIRE id=deplafonnementInf>
      <input type=radio name=modeDeplafonnement value=PERMANENT id=deplafonnementSup>
      <select name=plafondPaiementSlider><option value=100></option><option disabled value=200></option><option value=300></option></select>
      <select name=plafondRetraitLongueDuree><option value=0></option><option value=100></option><option value=200></option></select>
      </form>"#;
    exercise(
        vec![
            body(form),
            body(
                form.replace("value=300", "value=90")
                    .replace("value=0", "value=10"),
            ),
            body(
                form.replace("value=300", "value=invalid")
                    .replace("id=deplafonnementSup", "disabled"),
            ),
            body(format!("{form}{form}")),
        ],
        |c| {
            let reply = c.action(open("limits")).unwrap();
            assert_eq!(reply["rows"][1]["options"], json!([30000]));
            assert_eq!(reply["rows"][2]["options"], json!([10000, 20000]));
            assert!(!reply.to_string().contains("edit"));
            assert!(c.action(review(1, "300")).is_err());
            for _ in 0..3 {
                let reply = c.action(open("limits")).unwrap();
                assert!(!reply.to_string().contains("options"));
                assert_eq!(reply["rows"][0]["title"], "Current");
            }
        },
    );
}

const INBOX: &str = r#"{"data":{"cockpit":{"messages":{"list":{"currentPage":1,"numberOfPages":1,"content":[{"id":7,"messageType":"INFO","subject":"Update","isRead":false}]}}}}}"#;
const MAIL: &str = r#"{"data":{"cockpit":{"message":{"id":7,"messageType":"INFO","subject":"Update","body":"<p>Text</p>","attachments":[{"id":"expired","name":"Old","expired":true},{"id":"doc/test","name":"Document","expired":false}]}}}}"#;
const TOPICS: &str = r#"{"needs":[{"id":1,"label":"A","themes":[{"id":2,"label":"B","queries":[{"id":3,"label":"C","requiredAttachment":true,"blockedMessageInput":false,"procedure":"<b>Provide proof</b>"}]}]}]}"#;
const ENABLED: &str = r#"{"enabled":true}"#;
const REQUESTS: &str = r#"{"data":{"cockpit":{"requests":[{"id":"case-1","created":"2026-03-01","description":"Pending case","status_label":"En attente","status":"PENDING","step":"PIECES_MANQUANTES"}]}}}"#;
const PROMPT: &str = r#"{"data":{"cockpit":{"requestMessage":{"subject":"Test","message":"<p>Send documents</p>"}}}}"#;
fn first() -> crate::engine::Action {
    Select {
        version: 1,
        index: 0,
    }
}
fn inbox() -> crate::engine::Action {
    Mailbox {
        page: 1,
        unread: false,
    }
}
fn compose(bytes: &[u8]) -> crate::engine::Action {
    use base64::{Engine, engine::general_purpose::STANDARD};
    Compose {
        version: 1,
        index: 0,
        input: "Details".into(),
        files: vec![("Private".into(), STANDARD.encode(bytes))],
    }
}

#[test]
fn mail_requires_selection_and_one_confirmation_for_exact_deletion() {
    let download = |file| Attachment {
        version: 1,
        index: 0,
        file,
    };
    exercise(
        vec![
            body(INBOX),
            body(MAIL),
            body("html"),
            body("%PDF-1.6"),
            body(MAIL),
            body(r#"{"data":{"messages":{"delete":[7]}}}"#),
        ],
        |c| {
            c.action(inbox()).unwrap();
            assert!(c.action(download(0)).is_err());
            assert!(c.action(review(1, "delete")).is_err());
            let reply = c.action(first()).unwrap();
            assert!(reply["text"].as_str().unwrap().contains("expired"));
            assert_eq!(reply["files"], json!(["Document"]));
            assert!(!reply.to_string().contains("doc/test"));
            assert!(c.action(download(1)).is_err());
            assert!(c.action(download(0)).is_err());
            assert_eq!(c.action(download(0)).unwrap()["extension"], "pdf");
            let preview = c.action(review(1, "delete")).unwrap();
            assert!(preview["summary"].as_str().unwrap().contains("Update"));
            assert!(c.action(download(0)).is_err());
            c.action(Confirm { version: 2 }).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
        },
    );
    for mut last in [
        vec![body(MAIL.replace("Text", "Changed"))],
        vec![body(MAIL), body(r#"{"data":{"messages":{"delete":[8]}}}"#)],
        vec![
            body(MAIL),
            body(r#"{"errors":[{}],"data":{"messages":{"delete":[7]}}}"#),
        ],
    ] {
        let mut responses = vec![body(INBOX), body(MAIL)];
        responses.append(&mut last);
        exercise(responses, |c| {
            c.action(inbox()).unwrap();
            c.action(first()).unwrap();
            c.action(review(1, "delete")).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
}
#[test]
fn contact_upload_stays_local_until_review_and_requires_enabled_bank_session() {
    exercise(
        vec![
            body(TOPICS),
            body(ENABLED),
            body(ENABLED),
            body("{}"),
            status(202),
        ],
        |c| {
            let data = c.action(open("contact")).unwrap();
            assert_eq!(data["rows"][0]["procedure"], "Provide proof");
            assert_eq!(data["rows"][0]["required"], true);
            assert!(c.action(review(1, "No file")).is_err());
            assert!(c.action(compose(b"bad")).is_err());
            let preview = c.action(compose(b"%PDF-1.6")).unwrap();
            assert!(
                preview["summary"]
                    .as_str()
                    .unwrap()
                    .contains("Document 1.pdf")
            );
            c.action(Confirm { version: 2 }).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
        },
    );
    exercise(vec![body(TOPICS), status(404)], |c| {
        assert_eq!(c.action(open("contact")).unwrap()["rows"], json!([]));
    });
    for mut last in [
        vec![body("{}")],
        vec![body(ENABLED), body(r#"{"errors":[{}]}"#)],
        vec![body(ENABLED), status(503)],
    ] {
        let mut responses = vec![body(TOPICS), body(ENABLED)];
        responses.append(&mut last);
        exercise(responses, |c| {
            c.action(open("contact")).unwrap();
            c.action(compose(b"%PDF-1.6")).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
    for bytes in [
        b"II*\x00".as_slice(),
        b"\xff\xd8\xff",
        b"\x89PNG\r\n\x1a\n",
        b"BM1234567890123456789012345",
    ] {
        exercise(vec![body(TOPICS), body(ENABLED), body(INBOX)], |c| {
            c.action(open("contact")).unwrap();
            c.action(compose(bytes)).unwrap();
            c.action(inbox()).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
}
#[test]
fn request_reply_rechecks_pending_step_and_prompt_before_transmission() {
    for (prompt, expected) in [
        (PROMPT.to_string(), true),
        (PROMPT.replace("Send", "Changed"), false),
    ] {
        let mut responses = vec![
            body(REQUESTS),
            body(PROMPT),
            body(ENABLED),
            body(ENABLED),
            body(REQUESTS),
            body(prompt),
        ];
        if expected {
            responses.push(status(204));
        }
        exercise(responses, |c| {
            c.action(open("requests")).unwrap();
            assert!(c.action(review(1, "reply")).is_err());
            let data = c.action(first()).unwrap();
            assert_eq!(data["reply"], true);
            assert!(!data.to_string().contains("case-1"));
            c.action(compose(b"%PDF-1.6")).unwrap();
            assert_eq!(c.action(Confirm { version: 2 }).is_ok(), expected);
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
    exercise(
        vec![
            body(REQUESTS.replace("PIECES_MANQUANTES", "OTHER")),
            body(PROMPT),
        ],
        |c| {
            c.action(open("requests")).unwrap();
            assert_eq!(c.action(first()).unwrap()["reply"], false);
            assert!(c.action(review(1, "reply")).is_err());
        },
    );
}

#[test]
fn unavailable_uploads_keep_text_contact_and_do_not_accept_attachments() {
    let topics = TOPICS.replace(
        r#""requiredAttachment":true"#,
        r#""requiredAttachment":false"#,
    );
    exercise(vec![body(topics), status(404), status(202)], |c| {
        let form = c.action(open("contact")).unwrap();
        assert_eq!(form["rows"][0]["uploads"], false);
        assert!(c.action(compose(b"%PDF-1.6")).is_err());
        assert!(c.action(review(1, &"a".repeat(4001))).is_err());
        c.action(review(1, &"a".repeat(4000))).unwrap();
        c.action(Confirm { version: 2 }).unwrap();
    });
}

#[test]
fn reject_documents_above_the_combined_size_limit_without_uploading() {
    exercise(vec![body(TOPICS), body(ENABLED)], |c| {
        c.action(open("contact")).unwrap();
        let mut bytes = vec![0; 5 * 1024 * 1024 + 1];
        bytes[..5].copy_from_slice(b"%PDF-");
        let mut draft = compose(&bytes);
        if let Compose { files, .. } = &mut draft {
            files.push(("Other".into(), files[0].1.clone()));
        }
        assert!(c.action(draft).is_err());
        assert!(c.action(Confirm { version: 2 }).is_err());
    })
}

fn alert_review(index: usize, input: &str) -> crate::engine::Action {
    Review {
        version: 1,
        index,
        input: input.to_string(),
    }
}

#[test]
fn card_alert_creation_checks_scope_channels_and_confirmation() {
    let reply = json!({"id":"new-one","type":"CARD_REMOTE","status":"ACTIVATED","cardContractId":"ALL","media":[{"type":"SMS"}],"threshold":{"value":"0.00","ccy":"EUR"}});
    for variant in [
        "accepted",
        "id",
        "media",
        "type",
        "status",
        "cardContractId",
        "threshold",
    ] {
        let mut response = reply.clone();
        if variant != "accepted" {
            response[variant] = Value::Null;
        }
        exercise(
            vec![body("[]"), body("[]"), body(response.to_string())],
            |c| {
                let list = c.action(open("thresholds")).unwrap();
                assert_eq!(list["rows"].as_array().unwrap().len(), 5);
                assert_eq!(list["rows"][0]["levels"], json!([]));
                assert_eq!(list["rows"][2]["levels"], json!([150, 200, 500]));
                assert_eq!(list["rows"][4]["smsPricing"], false);
                for (index, value) in [(0, "200"), (1, "100.1"), (2, "50"), (3, "BOTH")] {
                    assert!(c.action(alert_review(index, value)).is_err());
                }
                let review = c.action(alert_review(1, "SMS")).unwrap();
                let summary = review["summary"].as_str().unwrap();
                assert!(summary.contains("charges for SMS") && summary.contains("All cards"));
                assert_eq!(
                    c.action(Confirm { version: 2 }).is_ok(),
                    variant == "accepted"
                );
                assert!(c.action(Confirm { version: 2 }).is_err());
            },
        );
    }
}

#[test]
fn card_alert_patches_only_the_reviewed_field() {
    let original = json!({"id":"card-one","accountId":"original","type":"CARD_PROXIMITY","status":"ACTIVATED","cardContractId":"ALL","media":[{"type":"PUSH"}],"threshold":{"value":"200.00","ccy":"EUR"}});
    let list = json!([original]).to_string();
    for input in ["150", "PUSH", "wrong"] {
        let mut reply = original.clone();
        reply.as_object_mut().unwrap().remove("accountId");
        match input {
            "150" => reply["threshold"]["value"] = json!("150.00"),
            "PUSH" => reply["media"] = json!([]),
            _ => reply["id"] = json!("other"),
        }
        exercise(
            vec![
                body(list.clone()),
                body(list.clone()),
                body(reply.to_string()),
            ],
            |c| {
                let rows = c.action(open("thresholds")).unwrap();
                assert_eq!(rows["rows"][2]["level"], 200);
                assert!(!rows.to_string().contains("card-one"));
                assert!(c.action(alert_review(2, "200")).is_err());
                let preview = c
                    .action(alert_review(
                        2,
                        if input == "wrong" { "PUSH" } else { input },
                    ))
                    .unwrap();
                assert_eq!(
                    preview["summary"]
                        .as_str()
                        .unwrap()
                        .contains("Delivery off"),
                    input != "150"
                );
                assert_eq!(c.action(Confirm { version: 2 }).is_ok(), input != "wrong");
            },
        );
    }
    for (field, bad) in [
        ("id", json!("../other")),
        ("status", json!("UNKNOWN")),
        ("media", json!([{"type":"FAX"}])),
        ("threshold", json!({"value":"2.00","ccy":"USD"})),
    ] {
        let mut row = original.clone();
        row[field] = bad;
        exercise(vec![body(json!([row]).to_string())], |c| {
            let data = c.action(open("thresholds")).unwrap();
            assert_eq!(data["rows"][2]["edit"], Value::Null);
            assert!(c.action(alert_review(2, "MAIL")).is_err());
        });
    }
    exercise(
        vec![
            body(json!([original, original]).to_string()),
            body("[]"),
            body(list),
        ],
        |c| {
            let data = c.action(open("thresholds")).unwrap();
            assert_eq!(data["rows"][2]["edit"], Value::Null);
            c.action(open("thresholds")).unwrap();
            c.action(Review {
                version: 2,
                index: 2,
                input: "150".into(),
            })
            .unwrap();
            assert!(c.action(Confirm { version: 3 }).is_err());
        },
    );
}

#[test]
fn statement_type_is_bound_to_the_account_and_pdf() {
    let form = r#"<form name=RechercherDocumentForm data-ftodocuments_verifierdocumentprotege="javascript:handleLegacyForm('fr/prive/mes-comptes/consulter-doc.jsp','x')">
    <select name=compteSelectionne><option selected value=first>Example</option></select>
    <div data-ftodocuments_document_numcontrat=first>
     <div data-ftodocuments_document_type=RELEVE data-ftodocuments_document_lib="Relevé de compte"></div>
    </div>
    <div data-ftodocuments_document_numcontrat=other>
     <div data-ftodocuments_document_type=OTHER data-ftodocuments_document_lib="Other account"></div>
    </div>
    <select name=longueur><option value=20 selected>20</option><option value=50>50</option><option value=100>100</option></select></form>
    <table id=table_resultat><tbody><tr data-ftodocuments_iddocument="doc-test" data-ftodocuments_libelledocument="Test &amp; data"><td>Statement</td></tr></tbody></table>"#;
    let query = |kind: &str| Statements {
        account: 0,
        kind: Some(kind.into()),
        start: "02/01/2026".into(),
        end: "31/01/2026".into(),
    };
    exercise(
        vec![
            body(form),
            body(form.replace("RELEVE", "../path")),
            body(form),
            body(form),
            body("afficher_pdf_ok"),
            body("%PDF-1.6\n%%EOF\n"),
        ],
        |c| {
            assert!(c.action(query("Other account")).is_err());
            assert!(c.action(query("Relevé de compte")).is_err());
            let reply = c.action(query("Relevé de compte")).unwrap();
            assert_eq!(reply["kinds"], json!(["Relevé de compte"]));
            assert_eq!(reply["limit"], "100");
            assert!(
                c.action(Select {
                    version: 3,
                    index: 0
                })
                .unwrap()["archive"]
                    .is_string()
            );
        },
    );
}

#[test]
fn debit_ranges_and_mandates_are_checked_against_the_current_directory() {
    let directory = r#"<form name=RecherchePrelevementsForm><input name=mapCoupleCreancierMandatJSON value='{"alpha":{"nomCreancier":"Example","listeMandat":["M+1"]},"beta":{"nomCreancier":"Second","listeMandat":["M2"]}}'></form>"#;
    let results = "<table id=tabPrelevements><tbody><tr><td>Monthly</td></tr></tbody></table>";
    exercise(
        vec![
            body(directory),
            body(directory),
            body(directory.replace("M+1", "")),
            body(directory),
            body(results),
        ],
        |c| {
            let query = |code: Option<&str>, max| Debits {
                account: 0,
                creditor: code.map(str::to_string),
                mandate: Some("M+1".into()),
                minimum: 12,
                maximum: max,
            };
            assert!(c.action(query(None, 100)).is_err());
            assert!(c.action(query(Some("alpha"), 10)).is_err());
            assert!(c.action(query(Some("removed"), 100)).is_err());
            assert!(c.action(query(Some("beta"), 100)).is_err());
            assert!(c.action(query(Some("alpha"), 100)).is_err());
            let reply = c.action(query(Some("alpha"), 100)).unwrap();
            assert_eq!(reply["creditors"][0]["mandates"], json!(["M+1"]));
            assert_eq!(reply["rows"][0]["title"], "Monthly");
        },
    );
}

#[test]
fn upcoming_activity_rejects_bad_dates_currencies_and_unknown_families() {
    let list = ["OPPROG", "PRLV", "CREDI", "TARIF", "PROVI"].map(|family| {
        json!({
            "family":family,"label":"Direct debit","expectedDate":"2027-01-15T00:00:00Z",
            "amount":{"value":-4.25,"currency":"EUR"}
        })
    });
    let data = json!(list).to_string();
    let holds = r#"[{"label":{"originalLabel":"Cheque"},"transactionDate":"2027-01-12","amount":{"value":"3.50","currency":"EUR"}}]"#;
    exercise(
        vec![
            body(data.replace("01-15", "02-30")),
            body(data.replace("EUR", "GBP")),
            body(data.replace("PRLV", "OTHER")),
            body(data),
            body(holds),
        ],
        |c| {
            for _ in 0..3 {
                assert!(c.action(open("upcoming")).is_err());
            }
            let result = c.action(open("upcoming")).unwrap();
            assert_eq!(result["rows"][1]["detail"], "2027-01-15 · Prélèvement");
            assert_eq!(result["rows"][0]["minor"], -425);
            let rows = c.action(open("holds")).unwrap();
            assert_eq!(rows["rows"][0]["title"], "Cheque");
            assert_eq!(rows["rows"][0]["minor"], 350);
        },
    );
}

#[test]
fn pending_card_details_keep_references_private_and_preserve_the_original_index() {
    let payment = json!({"merchant":{"name":"Market"},"transactionDate":"2027-01-22","amount":{"value":-8,"currency":"EUR"}});
    let mut second = payment.clone();
    second["card"] = json!({"contractId":"card/one"});
    second["id"] = json!("t?1");
    let details = json!({"card":{"maskedPan":"1234567890123456","digitalData":{"maskedDigitalPan":"xxxx7788"}},"merchant":{"city":"Paris"},"transaction":{"currencyMerchant":"GBP","amountMerchant":7.5,"context":{"technicalEnvironment":{"labelToDisplay":"Online"}}}});
    exercise(
        vec![
            body(json!([payment, second]).to_string()),
            body("{}"),
            body(details.to_string()),
        ],
        |c| {
            let result = c.action(open("authorizations")).unwrap();
            assert!(result["rows"][0]["edit"].is_null());
            assert_eq!(result["rows"][1]["edit"], "forecastDetail");
            assert!(!result.to_string().contains("card/one"));
            assert!(
                c.action(Select {
                    version: 0,
                    index: 1
                })
                .is_err()
            );
            assert!(
                c.action(Select {
                    version: 1,
                    index: 0
                })
                .is_err()
            );
            assert!(
                c.action(Select {
                    version: 1,
                    index: 1
                })
                .is_err()
            );
            let reply = c
                .action(Select {
                    version: 1,
                    index: 1,
                })
                .unwrap();
            assert_eq!(
                reply["info"],
                json!([
                    "Paris",
                    "Online",
                    "Card · •••• 3456",
                    "Digital card · •••• 7788",
                    "Merchant amount · 7,5\u{a0}GBP"
                ])
            );
        },
    );
}

#[test]
fn deferred_dates_follow_the_bank_format_and_preserve_duplicate_purchases() {
    let calendar=json!({"familyBreakdown":[{"family":"OTHER"},{"family":"FORECASTED_ACCOUNTING_TRANSACTION","typeBreakdown":[{"type":"PRLV"},{"type":"CARTE_DD","calendarBreakdown":[{"accountingDate":"2027-01-31","amount":{"value":-14,"currency":"EUR"}}]}]}]}).to_string();
    let item = json!({"label":{"label":"Purchase"},"description":{"originProductTypeLabel":"Card"},"transactionDate":"2027-01-02","amount":{"value":-7,"currency":"EUR"}});
    let first = json!({"transactions":[item],"nextCursor":"next&part"}).to_string();
    let legacy = json!([{"label":"Shop","amount":{"value":-14,"currency":"EUR"},"expectedDate":"2027-01-31"}]);
    let format = || body(r#"{"enabled":true}"#);
    exercise(
        vec![
            body(calendar.replace("01-31", "02-31")),
            body(calendar),
            body(r#"{"enabled":false}"#),
            body(legacy.to_string()),
            format(),
            body(first.clone()),
            body(first.clone()),
            format(),
            body(first),
            body(json!({"transactions":[item]}).to_string()),
        ],
        |c| {
            assert!(c.action(open("deferred")).is_err());
            let dates = c.action(open("deferred")).unwrap();
            assert_eq!(dates["rows"][0]["minor"], -1400);
            let read = || Select {
                version: 2,
                index: 0,
            };
            assert_eq!(c.action(read()).unwrap()["rows"][0]["title"], "Shop");
            assert!(c.action(read()).is_err());
            let list = c.action(read()).unwrap();
            assert_eq!(list["rows"].as_array().unwrap().len(), 2);
            assert_eq!(list["rows"][1]["detail"], "2027-01-02 · Card");
        },
    );
}

#[test]
fn booked_activity_only_follows_the_matching_account_and_original_operation() {
    let payment = "/payment-request/v1/accounts/item-3/payments/operation/details";
    let card = "/card-api/v1/accounts/item-3/cards-transactions/operation?date=2026-03-16";
    let item = |kind: &str, href: &str| {
        let mut row: Value = serde_json::from_str(ROW).unwrap();
        row["originalOperationId"] = json!("operation");
        row["description"] = json!({"transactionCategory":kind});
        row["href"] = json!(href);
        row
    };
    let rows = json!([
        item("CARD", card),
        item("VIRT", payment),
        item("CARD", &card.replace("item-3", "other")),
        item("VIRT", &payment.replace("operation", "different")),
        item("CARD", &format!("{card}&redirect=true")),
        item("VIRT", &format!("https://example.invalid{payment}")),
        item("CARD", &card.replace("03-16", "02-30")),
        item("OTHER", payment),
    ]);
    let target = json!({"counterPart":{"name":"A. Example"},"account":{"iban":"XX0012345678","bic":"EXAMPLE"}});
    let own = json!({"account":{"contractId":"item-3"}});
    let data = json!({"payment":{"debtor":own,"creditor":target,"label":{"creditLabel":"Reimbursement"},"executionTransferType":"IP"},"audits":[{"auditDate":"2026-03-16","simplifiedAuditLabel":"Completed"}]});
    let incoming = json!({"payment":{"creditor":own,"debtor":target}});
    let mut replies = replies()
        .into_iter()
        .take(FIRST_HISTORY)
        .chain([
            body(rows.to_string()),
            body(r#"{"merchant":{"name":"Store"}}"#),
            body("{}"),
            body(json!({"payment":{"creditor":own}}).to_string()),
            body(data.to_string()),
            body(incoming.to_string()),
        ])
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, reply) = replies.next().unwrap();
        if i > FIRST_HISTORY {
            let req = builder.build().unwrap();
            let relative = if i == FIRST_HISTORY + 1 {
                card
            } else {
                payment
            };
            assert_eq!(req.url().as_str(), format!("{API}{relative}"));
            assert_eq!(req.method(), reqwest::Method::GET);
            assert_eq!(req.headers()["apikey"], "fixture");
        }
        Ok(reply)
    });
    let mut c = bank.connect(&mut synthetic_answer).unwrap();
    let current = c.refresh().unwrap();
    let at = current
        .received_at
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    let query = |index, received_at_ms| TransactionDetails {
        account: 0,
        index,
        received_at_ms,
    };
    assert!(c.action(query(0, at - 1)).is_err());
    for i in 2..9 {
        assert!(c.action(query(i, at)).is_err());
    }
    assert_eq!(c.action(query(0, at)).unwrap()["info"], json!(["Store"]));
    assert!(c.action(query(1, at)).is_err());
    assert!(c.action(query(1, at)).is_err());
    let result = c.action(query(1, at)).unwrap().to_string();
    for field in [
        "Transfer type · IP",
        "Reference · Reimbursement",
        "Recipient · A. Example",
        "IBAN ending · 5678",
        "16/03/2026 · Completed",
    ] {
        assert!(result.contains(field));
    }
    assert!(!result.contains("XX001234"));
    assert!(
        c.action(query(1, at))
            .unwrap()
            .to_string()
            .contains("Sender · A. Example")
    );
    drop(c);
    assert!(replies.next().is_none());
}

#[test]
fn name_replacement_is_bound_to_one_verified_recipient_and_a_fresh_directory() {
    fn directory(owner: &str) -> Response {
        body(
            json!([{"label":"Current","id":"source","provider":"ACC","type":"current-account",
            "targetProductLimits":[{"label":"Home","id":"dest","provider":"BEN",
            "type":"external-account","active":true,"maskedIban":"****5678",
            "bicCode":"TESTFRPP","ownerName":owner}]}])
            .to_string(),
        )
    }
    let close = json!({"id":"check_id-2","activeFeature":true,"testedName":"River",
        "matchedName":"River Test","title":"Close","message":"Review the name",
        "nameOrIdentificationMatch":{"matchType":"NAME","partyNameMatch":"CMTC"}});
    let exact = || {
        body(
            json!({"vopResponse":{"activeFeature":true,"testedName":"River Test",
        "nameOrIdentificationMatch":{"matchType":"NAME","partyNameMatch":"MTCH"}}})
            .to_string(),
        )
    };
    let verify = || Verify {
        version: 1,
        source: 0,
        target: 0,
    };
    let submit = || ReplaceBeneficiaryName { review: 1 };
    let start = |c: &mut Connection| {
        c.service_info(ServiceQuery::Directory).unwrap();
        let reply = c.action(verify()).unwrap();
        assert_eq!(
            reply["correction"],
            json!({"review":1,"previous":"River","suggested":"River Test","iban":"****5678"})
        );
    };
    assert!(
        serde_json::from_value::<crate::engine::Action>(
            json!({"op":"replace_beneficiary_name","review":1,"matchedName":"Other"})
        )
        .is_err()
    );
    let inputs = || vec![directory("River"), body(close.to_string())];
    let mut success = inputs();
    success.extend([directory("River"), exact(), directory("River Test")]);
    exercise(success, |c| {
        start(c);
        assert!(
            c.action(submit()).unwrap()["result"]
                .as_str()
                .unwrap()
                .contains("confirmed")
        );
        assert!(c.action(submit()).is_err());
        assert!(c.action(verify()).is_err());
    });
    for responses in [
        vec![directory("Another")],
        vec![directory("River"), body("{}")],
        vec![directory("River"), exact(), directory("River")],
    ] {
        let mut steps = inputs();
        steps.extend(responses);
        exercise(steps, |c| {
            start(c);
            assert!(c.action(submit()).is_err());
            assert!(c.action(submit()).is_err());
        });
    }
    let mut refreshed = inputs();
    refreshed.push(directory("River"));
    exercise(refreshed, |c| {
        start(c);
        c.service_info(ServiceQuery::Directory).unwrap();
        assert!(c.action(submit()).is_err());
    });
    exercise(inputs(), |c| {
        start(c);
        assert!(c.action(ReplaceBeneficiaryName { review: 2 }).is_err());
        assert!(c.action(submit()).is_err());
    });
    for (field, bad) in [
        ("id", "../path"),
        ("matchedName", "River"),
        ("testedName", "Unrelated"),
        ("matchedName", ""),
    ] {
        let mut invalid = close.clone();
        invalid[field] = json!(bad);
        exercise(vec![directory("River"), body(invalid.to_string())], |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert!(c.action(verify()).unwrap().get("correction").is_none());
            assert!(c.action(submit()).is_err());
        });
    }
}

const DETAIL: &str = "/payment-request/v1/accounts/item-3/payments/operation/details";
const RECEIPT: &str = "/accounts/item-3/payments/operation/receipts";
fn receipt_link(link: &str) -> Response {
    body(
        json!({"payment":{
            "id":"operation","href":link,"debtor":{"account":{"contractId":"item-3"}},
            "creditor":{"counterPart":{"name":"Example"}}
        }})
        .to_string(),
    )
}

fn receipt_session(responses: Vec<Response>, run: impl FnOnce(&mut Connection, u64)) {
    let mut row: Value = serde_json::from_str(ROW).unwrap();
    row["originalOperationId"] = json!("operation");
    row["description"] = json!({"transactionCategory":"VIRT"});
    row["href"] = json!(DETAIL);
    let mut steps = replies()
        .into_iter()
        .take(FIRST_HISTORY)
        .chain([body(json!([row]).to_string())])
        .chain(responses)
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, response) = steps.next().unwrap();
        if i > FIRST_HISTORY {
            let req = builder.build().unwrap();
            assert_eq!(req.url().host_str(), Some("api.fortuneo.fr"));
            assert!(req.url().query().is_none());
            assert_eq!(req.headers()["apikey"], "fixture");
            assert!(req.body().is_none());
            let path = req.url().path();
            if path == format!("/payment-request/v1{RECEIPT}") {
                assert_eq!(req.method(), reqwest::Method::POST);
                assert_eq!(req.headers()["origin"], SITE);
            } else {
                assert_eq!(req.method(), reqwest::Method::GET);
                let check = format!("/payment-request/v1{RECEIPT}/job");
                assert!(path == DETAIL || path == check || path == format!("{check}/download"));
            }
        }
        Ok(response)
    });
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let at = connection
        .refresh()
        .unwrap()
        .received_at
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    run(&mut connection, at);
    drop(connection);
    assert!(steps.next().is_none());
}

fn receipt_details(received_at_ms: u64) -> crate::engine::Action {
    TransactionDetails {
        account: 0,
        index: 0,
        received_at_ms,
    }
}

#[test]
fn receipt_links_and_job_references_stay_in_the_provider() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let pdf = "%PDF-1.6\nTest\n%%EOF\n";
    receipt_session(
        vec![
            receipt_link(RECEIPT),
            body(r#"{"id":"job"}"#),
            body("{}"),
            body(json!({"downloadUrl":format!("{RECEIPT}/job/download")}).to_string()),
            body(pdf),
        ],
        |c, at| {
            let result = c.action(receipt_details(at)).unwrap();
            assert_eq!(
                result,
                json!({"info":["Recipient · Example"],"receiptReview":1})
            );
            assert_eq!(
                c.action(GenerateReceipt { review: 1 }).unwrap(),
                json!({"ticket":2})
            );
            assert_eq!(
                c.action(CheckReceipt { ticket: 2 }).unwrap(),
                json!({"ticket":3})
            );
            let saved = c.action(CheckReceipt { ticket: 3 }).unwrap();
            assert_eq!(saved, json!({"archive":STANDARD.encode(pdf)}));
            assert!(c.action(CheckReceipt { ticket: 3 }).is_err());
            assert!(c.action(GenerateReceipt { review: 1 }).is_err());
        },
    );
    assert!(
        serde_json::from_value::<crate::engine::Action>(
            json!({"op":"generate_receipt","review":1,"href":RECEIPT})
        )
        .is_err()
    );
}

#[test]
fn receipts_reject_unbound_links_replays_and_bad_documents() {
    for link in [
        format!("https://example.invalid{RECEIPT}"),
        format!("{RECEIPT}?redirect=elsewhere"),
        RECEIPT.replace("item-3", "other"),
        RECEIPT.replace("operation", "different"),
        RECEIPT.replace("receipts", "state"),
        "/payment-requests".into(),
    ] {
        receipt_session(vec![receipt_link(&link)], |c, at| {
            assert!(
                c.action(receipt_details(at))
                    .unwrap()
                    .get("receiptReview")
                    .is_none()
            );
            assert!(c.action(GenerateReceipt { review: 1 }).is_err());
        });
    }
    receipt_session(
        vec![receipt_link(RECEIPT), receipt_link(RECEIPT)],
        |c, at| {
            c.action(receipt_details(at)).unwrap();
            c.action(receipt_details(at)).unwrap();
            assert!(c.action(GenerateReceipt { review: 1 }).is_err());
            assert!(c.action(GenerateReceipt { review: 2 }).is_err());
        },
    );
    receipt_session(
        vec![receipt_link(RECEIPT), body(r#"{"id":"../job"}"#)],
        |c, at| {
            c.action(receipt_details(at)).unwrap();
            assert!(c.action(GenerateReceipt { review: 1 }).is_err());
            assert!(c.action(GenerateReceipt { review: 1 }).is_err());
        },
    );
    for finish in [
        vec![body(r#"{"id":"other"}"#)],
        vec![body(r#"{"downloadUrl":"https://example.invalid/pdf"}"#)],
        vec![body(
            json!({"downloadUrl":format!("{RECEIPT}/other/download")}).to_string(),
        )],
        vec![
            body(json!({"downloadUrl":format!("{RECEIPT}/job/download")}).to_string()),
            body("%PDF-truncated"),
        ],
    ] {
        let mut responses = vec![receipt_link(RECEIPT), body(r#"{"id":"job"}"#)];
        responses.extend(finish);
        receipt_session(responses, |c, at| {
            c.action(receipt_details(at)).unwrap();
            c.action(GenerateReceipt { review: 1 }).unwrap();
            assert!(c.action(CheckReceipt { ticket: 2 }).is_err());
            assert!(c.action(CheckReceipt { ticket: 2 }).is_err());
        });
    }
    let mut waiting = vec![receipt_link(RECEIPT), body(r#"{"id":"job"}"#)];
    waiting.extend((0..10).map(|_| body("{}")));
    receipt_session(waiting, |c, at| {
        c.action(receipt_details(at)).unwrap();
        c.action(GenerateReceipt { review: 1 }).unwrap();
        for ticket in 2..11 {
            assert_eq!(
                c.action(CheckReceipt { ticket }).unwrap()["ticket"],
                ticket + 1
            );
        }
        assert!(c.action(CheckReceipt { ticket: 11 }).is_err());
    });
}

#[test]
fn inbox_uses_the_matching_count_and_preserves_bank_tags() {
    let list = INBOX
        .replace("\"currentPage\"", "\"numberOfElements\":1,\"currentPage\"")
        .replace("\"subject\"", "\"mention\":\" Avis \",\"subject\"");
    let message = MAIL.replace("\"subject\"", "\"mention\":\"Avis\",\"subject\"");
    let count = r#"{"data":{"messages":{"unreadCount":1}}}"#;
    exercise(
        vec![
            body(list.clone()),
            body(count),
            body(message),
            body(list.clone()),
        ],
        |c| {
            let page = c.action(inbox()).unwrap();
            assert_eq!(page["total"], 1);
            assert_eq!(page["pages"], 1);
            assert_eq!(page["unreadCount"], 1);
            assert_eq!(page["rows"][0]["tag"], "Avis");
            assert_eq!(c.action(first()).unwrap()["tag"], "Avis");
            let filtered = c
                .action(Mailbox {
                    page: 1,
                    unread: true,
                })
                .unwrap();
            assert_eq!(filtered["unreadCount"], 1);
        },
    );
    for reply in [
        status(503),
        status(429),
        body("{}"),
        body(r#"{"errors":[],"data":{"messages":{"unreadCount":0}}}"#),
        body(count.replace(":1", ":2")),
    ] {
        exercise(vec![body(list.clone()), reply], |c| {
            let page = c.action(inbox()).unwrap();
            assert!(page["unreadCount"].is_null());
            assert_eq!(page["rows"][0]["title"], "Update");
        });
    }
    exercise(vec![body(list.clone()), body(r#"{"errors":[{}]}"#)], |c| {
        assert!(matches!(c.action(inbox()), Err(ReadError::Stopped(_))));
    });
    exercise(vec![body(list), status(401)], |c| {
        assert!(matches!(c.action(inbox()), Err(ReadError::SignInRequired)));
    });
}
