use super::*;

#[test]
fn review_display_preserves_amounts_and_bank_days() {
    assert_eq!(
        display::euros(i64::MIN),
        "−92\u{202f}233\u{202f}720\u{202f}368\u{202f}547\u{202f}758,08\u{a0}€"
    );
    assert_eq!(display::euros(-1), "−0,01\u{a0}€");
    assert_eq!(display::euros(0), "0,00\u{a0}€");
    assert_eq!(
        display::merchant(&1234.into(), "JPY"),
        "1\u{202f}234\u{a0}JPY"
    );
    assert_eq!(display::bank_date("2028-02-29"), "29/02/2028");
    assert_eq!(display::bank_date("2027-02-29"), "2027-02-29");
    assert_eq!(display::bank_date("03/27"), "03/27");
}
use crate::engine::{Action::*, Connection, ServiceQuery};
use serde_json::json;

fn exercise(responses: Vec<Response>, run: impl FnOnce(&mut Connection)) {
    let mut replies = replies()
        .into_iter()
        .take(FIRST_HISTORY + 1)
        .chain(responses)
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, reply) = replies.next().unwrap();
        if i > FIRST_HISTORY {
            let req = builder.build().unwrap();
            let url = req.url();
            let path = url.path();
            let is_card = path.starts_with("/carte-virtuelle/");
            assert_eq!(
                url.host_str(),
                Some(if is_card {
                    "mabanque.fortuneo.fr"
                } else {
                    "api.fortuneo.fr"
                })
            );
            assert_eq!(req.headers().contains_key("apikey"), !is_card);
            if is_card && path.ends_with("/transactions") {
                assert_eq!(req.method(), reqwest::Method::GET);
                assert!(matches!(
                    path,
                    "/carte-virtuelle/api/virtual-card-api/v1/virtual-cards/historical/transactions"
                        | "/carte-virtuelle/api/virtual-card-api/v1/virtual-cards/item/transactions"
                        | "/carte-virtuelle/api/virtual-card-api/v1/cards/demo/virtual-cards/transactions"
                ));
            }
            if path == "/payment-request/v1/payment-requests/test-order/state" {
                assert_eq!(req.method(), reqwest::Method::GET);
                assert!(req.body().is_none());
            }
            if path.ends_with("/status") {
                assert!(path.ends_with("/pending-operations/test-op/status"));
            }
            if req.method() == reqwest::Method::DELETE && path.contains("/pending-operations/") {
                assert!(req.body().is_none());
                assert_eq!(
                    path,
                    if is_card {
                        "/carte-virtuelle/api/security/pending-operations/test-op"
                    } else {
                        "/security/pending-operations/test-op"
                    }
                );
            } else if req.method() == reqwest::Method::DELETE {
                assert_eq!(
                    path,
                    "/carte-virtuelle/api/virtual-card-api/v1/virtual-cards/item"
                );
            }
            if path.ends_with("/security/operation/otp/contact-information") {
                assert_eq!(req.method(), reqwest::Method::GET);
            }
            if path.ends_with("/pending-operations/validate")
                || path.ends_with("/demo/virtual-cards") && req.method() == reqwest::Method::POST
            {
                assert_eq!(req.headers()["X-Arkea-OperationId"], "test-op");
                assert_eq!(req.headers()["X-Arkea-SecuChannel"], "SMS");
                assert_eq!(req.headers()["X-ARKEA-otp"], "012345");
                assert!(req.headers()["X-ARKEA-otp"].is_sensitive());
            } else {
                assert!(!req.headers().contains_key("X-ARKEA-otp"));
            }
            if req.method() == reqwest::Method::POST {
                let b: Value =
                    serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                match path {
                    "/security/operation/otp" | "/carte-virtuelle/api/security/operation/otp" => {
                        assert_eq!(
                            b,
                            json!({"operationId":"test-op","typeMedia":"SMS","template":"FTOFROTP","valueMedia":"opaque"})
                        )
                    }
                    "/security/pending-operations/validate" => {
                        assert_eq!(b, json!({"type":"SUBMITTED"}))
                    }
                    "/carte-virtuelle/api/virtual-card-api/v1/cards/demo/virtual-cards" => {
                        assert_eq!(
                            b,
                            json!({"maxAmount":{"value":8.35,"currency":"EUR"},"validitySpan":2})
                        )
                    }
                    "/payment-api/v1/beneficiary-check" => {
                        assert_eq!(b["beneficiaryAccountId"], "to")
                    }
                    "/payment-request/v1/payment-requests/reachabilities" => {
                        assert_eq!(b["paymentMean"], "BANK_CHEQUE");
                        assert_eq!(b["targetProduct"]["id"], "to");
                        assert_eq!(b["paymentValue"]["amount"]["value"], 8.35);
                    }
                    "/payment-request/v1/payment-requests" => {
                        assert_eq!(b["duplicateForcing"], false);
                        assert!(b["fastExecution"].is_boolean());
                        if b["fastExecution"] == true {
                            assert!(b["trigger"].is_null());
                        }
                        if !b["trigger"].is_null() {
                            assert_eq!(b["trigger"]["type"], "CALENDAR");
                        }
                        assert_eq!(
                            b["paymentValue"]["amount"],
                            json!({"value":8.35,"currency":"EUR"})
                        );
                        assert_eq!(b["remittanceInformation"], "Test");
                    }
                    "/payment-request/v1/payment-requests/sensitive-operation/test-order/state" => {
                        assert_eq!(b, json!({"type":"SUBMITTED"}))
                    }
                    "/carte-virtuelle/api/virtual-card-api/v1/cards/demo/virtual-cards/init" => {
                        assert_eq!(
                            b,
                            json!({"maxAmount":{"value":8.35,"currency":"EUR"},"validitySpan":2})
                        )
                    }
                    _ => panic!(),
                }
            }
        }
        Ok(reply)
    });
    let mut c = bank.connect(&mut synthetic_answer).unwrap();
    c.refresh().unwrap();
    run(&mut c);
    drop(c);
    assert!(replies.next().is_none());
}
const SOURCE: &str = r#"[{"id":"from","provider":"ACC","type":"current-account","label":"Primary","balance":{"value":50,"currency":"EUR"},"targetProductLimits":[{"id":"to","type":"external-account","provider":"BEN","active":true,"label":"Contact","ownerName":"Test Person","maskedIban":"XX****9876","limits":[{"type":"UNITARY","maxAmount":{"currency":"EUR","value":10}}],"alertMessages":[]}]}]"#;
const CHECK: &str = r#"{"testedName":"Test Person","activeFeature":true,"title":"Match","nameOrIdentificationMatch":{"matchType":"NAME","partyNameMatch":"MTCH"}}"#;
const CREATED: &str = r#"{"status":"CREATED","id":"test-order","paymentValue":{"valueType":"FIX AMOUNT","amount":{"value":8.35,"currency":"EUR"}},"paymentMean":"CREDIT_ACCOUNT","sourceProduct":{"id":"from","provider":"ACC"},"targetProduct":{"id":"to","provider":"BEN"},"remittanceInformation":"Test","fastExecution":false,"duplicateForcing":false}"#;
const CHALLENGE: &str = r#"{"operationId":"test-op","allowedAuthentication":["XCANAL"]}"#;
const VALID: &str = r#"{"status":"VALIDATED"}"#;
const CARD: &str = r#"[{},{"contractId":"demo","cardNumber":"****0001","state":"ACTIVATED","cardDetailedStatus":"ACTIVE","description":{"name":"Test debit"}}]"#;
const DETAILS: &str = r#"{"virtual":true,"active":false,"mainCardId":"demo","maxAmount":{"value":"8.35","currency":"EUR"},"securedDetails":{"cardNumber":"0000000000000000000","CVV":"000","validityEndDate":"2030-01-31"}}"#;
fn created(data: impl Into<Vec<u8>>) -> Response {
    http::Response::builder()
        .status(201)
        .body(data.into())
        .unwrap()
        .into()
}
fn transfer(minor: i64) -> crate::engine::Action {
    PrepareTransfer {
        version: 1,
        source: 0,
        target: 0,
        minor,
        reference: "Test".into(),
        purpose: None,
        timing: Default::default(),
    }
}
fn card(months: u8) -> crate::engine::Action {
    PrepareCard {
        version: 1,
        index: 0,
        minor: 835,
        months,
    }
}

#[test]
fn transfer_approval_and_single_submission() {
    exercise(
        vec![
            body(SOURCE),
            body(SOURCE),
            body(CHECK),
            body(SOURCE),
            created(CREATED),
            body(CHALLENGE),
            body(r#"{"status":"PENDING"}"#),
            body(VALID),
        ],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            let review = c.action(transfer(835)).unwrap();
            assert!(review["summary"].as_str().unwrap().contains("8,35\u{a0}€"));
            assert_eq!(c.action(Submit { review: 1 }).unwrap()["state"], "pending");
            assert!(c.action(Submit { review: 1 }).is_err());
            assert_eq!(c.action(Approval).unwrap()["state"], "pending");
            assert_eq!(c.action(Approval).unwrap()["state"], "transfer_approved");
            assert!(c.action(Reveal).is_err());
            c.action(Reconciled).unwrap();
            assert!(c.action(Approval).is_err());
        },
    )
}

#[test]
fn changed_or_failed_transfer_never_replays() {
    for result in [
        created(CREATED.replace("8.35", "8.36")),
        status(503),
        created(CREATED.replace("test-order", "../bad")),
    ] {
        exercise(
            vec![
                body(SOURCE),
                body(SOURCE),
                body(CHECK),
                body(SOURCE),
                result,
            ],
            |c| {
                c.service_info(ServiceQuery::Directory).unwrap();
                c.action(transfer(835)).unwrap();
                assert!(c.action(Submit { review: 1 }).is_err());
                assert!(c.action(Submit { review: 1 }).is_err());
            },
        )
    }
    exercise(
        vec![
            body(SOURCE),
            body(SOURCE),
            body(SOURCE),
            body(CHECK.replace("MTCH", "CMTC")),
            body(SOURCE),
            body(CHECK),
            body(SOURCE.replace("Test Person", "Different")),
        ],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert!(c.action(transfer(0)).is_err());
            assert!(c.action(transfer(1001)).is_err());
            assert!(
                matches!(c.action(transfer(835)),Err(ReadError::Unavailable(message)) if message.contains("Check beneficiary name"))
            );
            assert!(c.action(Submit { review: 1 }).is_err());
            c.action(transfer(835)).unwrap();
            assert!(c.action(Submit { review: 1 }).is_err());
        },
    );
}

#[test]
fn virtual_card_requires_approval_and_matches_contract() {
    exercise(
        vec![
            body(CARD),
            body(CARD),
            created(CHALLENGE),
            body(r#"{"status":"REFUSED"}"#),
            body(r#"{"operationId":"other","status":"VALIDATED"}"#),
            body(VALID),
            body(DETAILS.replace("demo", "other")),
            body(DETAILS),
        ],
        |c| {
            assert_eq!(
                c.action(CardSources).unwrap()["cards"][0],
                "Test debit · •••• 0001"
            );
            assert!(c.action(card(25)).is_err());
            c.action(card(2)).unwrap();
            assert_eq!(c.action(Submit { review: 2 }).unwrap()["state"], "pending");
            assert!(c.action(Approval).is_err());
            assert!(c.action(Approval).is_err());
            assert!(c.action(Reveal).is_err());
            assert_eq!(c.action(Approval).unwrap()["state"], "card_approved");
            assert!(c.action(Reveal).is_err());
            let details = c.action(Reveal).unwrap();
            assert_eq!(details["number"], "0000000000000000");
            assert_eq!(details["code"], "000");
        },
    );
}

#[test]
fn cancelled_and_stale_reviews_cannot_submit() {
    exercise(
        vec![body(CARD), body(CARD), body(CARD), body(CARD), body("[]")],
        |c| {
            c.action(CardSources).unwrap();
            c.action(card(2)).unwrap();
            c.action(Discard).unwrap();
            assert!(c.action(Submit { review: 2 }).is_err());
            c.action(CardSources).unwrap();
            let choose = |version| PrepareCard {
                version,
                index: 0,
                minor: 835,
                months: 2,
            };
            c.action(choose(3)).unwrap();
            c.action(CardSources).unwrap();
            assert!(c.action(Submit { review: 4 }).is_err());
            c.action(CardSources).unwrap();
            c.action(choose(6)).unwrap();
            assert!(c.action(Submit { review: 7 }).is_err());
        },
    );
}

fn timed(timing: crate::engine::TransferTiming) -> crate::engine::Action {
    PrepareTransfer {
        version: 1,
        source: 0,
        target: 0,
        minor: 835,
        reference: "Test".into(),
        purpose: None,
        timing,
    }
}

#[test]
fn scheduled_and_recurring_orders_require_exact_bank_confirmation() {
    use crate::engine::{Period::*, TransferTiming::Calendar};
    let date = time::OffsetDateTime::now_utc()
        .date()
        .next_day()
        .unwrap()
        .to_string();
    let source = SOURCE.replace("UNITARY", "SCHEDULED");
    for (period, calendar) in [
        (None, json!({})),
        (Some(Monthly), json!({"period":"MONTHLY"})),
        (Some(Quarterly), json!({"period":"QUARTERLY"})),
        (Some(Biannual), json!({"period":"BIANNUAL"})),
        (Some(Yearly), json!({"period":"YEARLY"})),
    ] {
        let mut order: Value = serde_json::from_str(CREATED).unwrap();
        order["trigger"] = json!({"firstExecutionDate":format!("{date}T00:00:00Z"),"type":"CALENDAR","calendar":calendar});
        exercise(
            vec![
                body(&*source),
                body(&*source),
                body(CHECK),
                body(&*source),
                created(order.to_string()),
                body(CHALLENGE),
                body(VALID),
                body(order.to_string().replace("CREATED", "PENDING_EXECUTION")),
            ],
            |c| {
                c.service_info(ServiceQuery::Directory).unwrap();
                let review = c
                    .action(timed(Calendar {
                        date: date.clone(),
                        period,
                    }))
                    .unwrap();
                let summary = review["summary"].as_str().unwrap();
                assert!(summary.contains(&date.split('-').rev().collect::<Vec<_>>().join("/")));
                assert_eq!(summary.contains("No end date"), period.is_some());
                assert_eq!(c.action(Submit { review: 1 }).unwrap()["state"], "pending");
                assert_eq!(c.action(Approval).unwrap()["summary"], summary);
                assert_eq!(
                    c.action(OrderStatus).unwrap()["status"],
                    "PENDING_EXECUTION"
                );
            },
        );
    }
    for trigger in [
        Value::Null,
        json!({"type":"CALENDAR","firstExecutionDate":format!("{date}T00:00:00Z"),"calendar":{"period":"MONTHLY"}}),
        json!({"type":"CALENDAR","firstExecutionDate":format!("{date}T01:00:00Z"),"calendar":{}}),
    ] {
        let mut order: Value = serde_json::from_str(CREATED).unwrap();
        order["trigger"] = trigger;
        exercise(
            vec![
                body(&*source),
                body(&*source),
                body(CHECK),
                body(&*source),
                created(order.to_string()),
            ],
            |c| {
                c.service_info(ServiceQuery::Directory).unwrap();
                for date in ["bad", "1999-01-01", "9999-12-31"] {
                    assert!(
                        c.action(timed(Calendar {
                            date: date.into(),
                            period: None
                        }))
                        .is_err()
                    );
                }
                c.action(timed(Calendar {
                    date: date.clone(),
                    period: None,
                }))
                .unwrap();
                assert!(c.action(Submit { review: 1 }).is_err());
            },
        );
    }
}

#[test]
fn instant_requires_current_reachability_and_separate_delivery_status() {
    use crate::engine::TransferTiming::Instant;
    let source = SOURCE.replace("UNITARY", "FAST_UNITARY");
    let order = CREATED.replace("\"fastExecution\":false", "\"fastExecution\":true");
    let state =
        r#"{"generatedPayments":[{"type":"SEPA_IP","statusLink":"/events/v1/orders/fixture"}]}"#;
    for result in [status(400), body("false"), body("<html>error"), status(202)] {
        exercise(
            vec![body(&*source), body(&*source), body(CHECK), result],
            |c| {
                c.service_info(ServiceQuery::Directory).unwrap();
                assert!(c.action(timed(Instant)).is_err());
                assert!(c.action(Submit { review: 1 }).is_err());
            },
        );
    }
    exercise(
        vec![
            body(&*source),
            body(&*source),
            body(CHECK),
            http::Response::builder()
                .status(204)
                .body("")
                .unwrap()
                .into(),
            body(&*source),
            status(400),
        ],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            c.action(timed(Instant)).unwrap();
            assert!(c.action(Submit { review: 1 }).is_err());
        },
    );
    for (event, expected) in [
        ("IP_OK", "instant_received"),
        ("IP_KO", "instant_failed"),
        ("unknown", ""),
    ] {
        exercise(
            vec![
                body(&*source),
                body(&*source),
                body(CHECK),
                http::Response::builder()
                    .status(204)
                    .body("")
                    .unwrap()
                    .into(),
                body(&*source),
                body("{}"),
                created(&*order),
                body(CHALLENGE),
                body(VALID),
                body(state.replace("/events/v1/orders/fixture", "/events/v1/../other")),
                body(state),
                body(r#"{"status":"IP_PENDING"}"#),
                body(state),
                body(json!({"status":event}).to_string()),
            ],
            |c| {
                c.service_info(ServiceQuery::Directory).unwrap();
                c.action(timed(Instant)).unwrap();
                c.action(Submit { review: 1 }).unwrap();
                assert!(c.action(Approval).is_err());
                assert_eq!(c.action(Approval).unwrap()["state"], "instant_pending");
                let reply = c.action(Approval);
                if expected.is_empty() {
                    assert!(reply.is_err());
                } else {
                    assert_eq!(reply.unwrap()["state"], expected);
                }
            },
        );
    }
}

fn manage() -> crate::engine::Action {
    Open {
        page: "manage".into(),
        account: 0,
    }
}
fn remove() -> crate::engine::Action {
    Review {
        version: 1,
        index: 0,
        input: "delete".into(),
    }
}
fn show(reveal: bool) -> crate::engine::Action {
    VirtualCard {
        version: 1,
        index: 0,
        reveal,
    }
}

const LIST: &str = r#"{"activeCardsCount":1,"activeCardsList":[{"virtual":true,"id":"item","maskedPan":"0000********0000123","maxAmount":{"value":"8.35","currency":"EUR"},"availableAmount":{"value":"2.00","currency":"EUR"},"creationDate":"2029-12-01","expiryDate":"2030-01-31"}]}"#;
fn active() -> String {
    DETAILS.replace(r#""active":false"#, r#""active":true,"id":"item""#)
}

#[test]
fn existing_card_reveal_purchases_and_deletion() {
    let purchase = r#"[{"merchant":{"name":"Market"},"card":{"contractId":"item"},"transaction":{"date":"2029-12-03","amount":{"value":"-6.35","currency":"EUR"}}}]"#;
    let empty = || {
        http::Response::builder()
            .status(204)
            .body("")
            .unwrap()
            .into()
    };
    exercise(
        vec![
            body(CARD.replace("{},", "")),
            body(LIST),
            body(active()),
            body(purchase),
            empty(),
            body(purchase.replace("item", "wrong")),
            body(LIST),
            body(active()),
            empty(),
            body(r#"{"activeCardsCount":0,"activeCardsList":[]}"#),
        ],
        |c| {
            let list = c.action(manage()).unwrap();
            assert_eq!(list["rows"][0]["title"], "Virtual card · •••• 0000");
            assert!(!list.to_string().contains("item"));
            assert_eq!(c.action(show(true)).unwrap()["code"], "000");
            assert_eq!(
                c.action(show(false)).unwrap()["rows"][0]["detail"],
                "03/12/2029 · −6,35\u{a0}€"
            );
            assert_eq!(c.action(show(false)).unwrap()["rows"], json!([]));
            assert!(c.action(show(false)).is_err());
            assert!(
                c.action(remove()).unwrap()["summary"]
                    .as_str()
                    .unwrap()
                    .contains("permanent")
            );
            assert!(c.action(show(true)).is_err());
            assert!(c.action(Confirm { version: 2 }).is_ok());
            assert!(c.action(Confirm { version: 2 }).is_err());
        },
    );
}
#[test]
fn mismatches_and_refusals_do_not_report_success() {
    let cards = || body(CARD.replace("{},", ""));
    for data in [
        LIST.replace("Count\":1", "Count\":2"),
        LIST.replace("item", "../bad"),
        LIST.replace("EUR", "GBP"),
    ] {
        exercise(vec![cards(), body(data)], |c| {
            assert!(c.action(manage()).is_err());
        });
    }
    for detail in [
        active().replace("item", "different"),
        active().replace("2030-01-31", "2030-02-01"),
        active().replace("8.35", "8.36"),
    ] {
        exercise(vec![cards(), body(LIST), body(detail)], |c| {
            c.action(manage()).unwrap();
            assert!(c.action(show(true)).is_err());
        });
    }
    for mut result in [
        vec![body(LIST.replace("2.00", "1.00"))],
        vec![body(LIST), body(active()), status(500)],
        vec![body(LIST), body(active()), body("{}"), body(LIST)],
    ] {
        let mut responses = vec![cards(), body(LIST)];
        responses.append(&mut result);
        exercise(responses, |c| {
            c.action(manage()).unwrap();
            c.action(remove()).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
            assert!(c.action(Confirm { version: 2 }).is_err());
        });
    }
}

#[test]
fn purposes_are_bank_supplied_and_rechecked_during_review() {
    let purpose = r#"[{"label":"Purpose","value":"demo-code"}]"#;
    let select = || PrepareTransfer {
        version: 1,
        source: 0,
        target: 0,
        minor: 835,
        reference: "Test".into(),
        purpose: Some("Purpose".to_string()),
        timing: Default::default(),
    };
    exercise(
        vec![
            body(SOURCE),
            body(purpose),
            body(SOURCE),
            body(CHECK),
            body("[]"),
            body(SOURCE),
            body(CHECK),
            body(purpose),
            body(SOURCE),
            created(CREATED.replace("\"status\"", "\"endUsage\":\"other\",\"status\"")),
        ],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert_eq!(c.action(Purposes).unwrap()["purposes"], json!(["Purpose"]));
            assert!(c.action(select()).is_err());
            let reply = c.action(select()).unwrap();
            assert!(
                reply["summary"]
                    .as_str()
                    .unwrap()
                    .contains("Destination des fonds: Purpose")
            );
            assert!(c.action(Submit { review: 1 }).is_err());
        },
    );
    exercise(
        vec![body(
            r#"[{"label":"A","value":"a"},{"label":"B","value":"a"}]"#,
        )],
        |c| {
            assert!(c.action(Purposes).is_err());
        },
    );
}
#[test]
fn reject_ambiguous_cards_and_changed_bank_contracts() {
    let duplicate = CARD.replace("{},", &format!("{},", &CARD[4..CARD.len() - 1]));
    exercise(vec![body(duplicate)], |c| {
        assert!(c.action(CardSources).is_err());
    });
    for response in [
        body("[]"),
        body(r#"[{"targetProductLimits":[]}]"#),
        body(SOURCE.replace(
            "\"alertMessages\":[]",
            "\"alertMessages\":[{\"type\":\"WARNING\"}]",
        )),
    ] {
        exercise(vec![body(SOURCE), response], |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert!(
                c.action(PrepareTransfer {
                    version: 1,
                    source: 0,
                    target: 0,
                    minor: 835,
                    reference: "?".repeat(141),
                    purpose: None,
                    timing: Default::default()
                })
                .is_err()
            );
            assert!(c.action(transfer(835)).is_err());
        });
    }
    for response in [
        body(CHALLENGE),
        created(CHALLENGE.replace("XCANAL", "unsupported")),
    ] {
        exercise(vec![body(CARD), body(CARD), response], |c| {
            c.action(CardSources).unwrap();
            c.action(card(2)).unwrap();
            assert!(c.action(Submit { review: 2 }).is_err());
            assert!(c.action(Submit { review: 2 }).is_err());
        });
    }
    let source = SOURCE.replace("UNITARY", "FAST_UNITARY");
    exercise(
        vec![body(&*source), body(&*source), body(CHECK), status(503)],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert!(
                c.action(timed(crate::engine::TransferTiming::Instant))
                    .is_err()
            );
        },
    );
}
#[test]
fn reject_inconsistent_active_virtual_cards() {
    let cards = || body(CARD.replace("{},", ""));
    let invalid = LIST.replace("\"virtual\":true", "\"virtual\":false");
    let row = &LIST[LIST.find('[').unwrap() + 1..LIST.len() - 2];
    let duplicate = LIST
        .replace("Count\":1", "Count\":2")
        .replace(row, &format!("{row},{}", row.replace("item", "duplicate")));
    for reply in [invalid, duplicate] {
        exercise(vec![cards(), body(reply)], |c| {
            assert!(c.action(manage()).is_err());
        });
    }
    exercise(vec![body(format!("[{}]", vec!["{}"; 33].join(",")))], |c| {
        assert!(c.action(manage()).is_err());
    });
    let source = CARD.replace("{},", "");
    let source = &source[1..source.len() - 1];
    exercise(
        vec![
            body(format!("[{source},{source}]")),
            body(LIST),
            body(LIST),
            body(active()),
            status(302),
        ],
        |c| {
            c.action(manage()).unwrap();
            assert!(
                c.action(VirtualCard {
                    version: 1,
                    index: 1,
                    reveal: true
                })
                .is_err()
            );
            c.action(remove()).unwrap();
            assert!(c.action(Confirm { version: 2 }).is_err());
        },
    );
}

#[test]
fn directory_activation_and_changed_review_terms() {
    let source=SOURCE.replace(r#""active":true"#,r#""active":true,"activationDate":"2027-01-02T10:00:00Z","bicCode":"TESTFRPP","customLabel":"Office""#)
       .replace(r#""value":10"#,r#""value":10,"message":"Plafond du jour""#);
    for changed in [
        source.replace("Plafond du jour", "Plafond modifie"),
        source.replace(r#""value":10"#, r#""value":12"#),
    ] {
        exercise(
            vec![
                body(source.clone()),
                body(source.clone()),
                body(CHECK),
                body(changed),
            ],
            |c| {
                let listing =
                    serde_json::to_value(c.service_info(ServiceQuery::Directory).unwrap()).unwrap();
                let from = &listing["directory"]["sources"][0];
                assert_eq!(from["balance"], 5000);
                let to = &from["recipients"][0];
                assert_eq!(to["owner"], "Test Person");
                assert_eq!(to["nickname"], "Office");
                assert_eq!(to["bic"], "TESTFRPP");
                assert_eq!(to["activation"], "2027-01-02T10:00:00Z");
                let review = c.action(transfer(835)).unwrap();
                assert!(
                    review["summary"]
                        .as_str()
                        .unwrap()
                        .contains("Plafond du jour")
                );
                assert!(c.action(Submit { review: 1 }).is_err());
                assert!(c.action(Submit { review: 1 }).is_err());
            },
        );
    }
}

#[test]
fn order_status_requires_validation_and_a_matching_bank_order() {
    let confirmed = CREATED.replace("CREATED", "EXECUTED");
    let wrong = [
        confirmed.replace("test-order", "other"),
        confirmed.replace("EXECUTED", "NEW_STATUS"),
        confirmed.replace("8.35", "7.35"),
        confirmed.replace("\"to\"", "\"other\""),
        confirmed.replace("\"Test\"", "\"other\""),
        confirmed.replace("\"fastExecution\":false", "\"fastExecution\":true"),
        r#"{"id":"test-order","status":"EXECUTED","trigger":{"type":"CALENDAR"}}"#.into(),
        r#"{"status":"EXECUTED"}"#.into(),
    ];
    let mut replies = vec![
        body(SOURCE),
        body(SOURCE),
        body(CHECK),
        body(SOURCE),
        created(CREATED),
        body(CHALLENGE),
        body(r#"{"status":"PENDING"}"#),
        body(VALID),
    ];
    replies.extend(wrong.iter().map(|s| body(s.as_str())));
    replies.push(body(confirmed));
    exercise(replies, |c| {
        assert!(c.action(OrderStatus).is_err());
        c.service_info(ServiceQuery::Directory).unwrap();
        let review = c.action(transfer(835)).unwrap();
        let pending = c.action(Submit { review: 1 }).unwrap();
        assert_eq!(pending["summary"], review["summary"]);
        assert!(c.action(OrderStatus).is_err());
        assert_eq!(c.action(Approval).unwrap()["summary"], review["summary"]);
        assert!(c.action(OrderStatus).is_err());
        assert_eq!(c.action(Approval).unwrap()["state"], "transfer_approved");
        for _ in wrong {
            assert!(c.action(OrderStatus).is_err());
        }
        assert_eq!(c.action(OrderStatus).unwrap(), json!({"status":"EXECUTED"}));
        assert!(c.action(transfer(835)).is_err());
        c.action(Reconciled).unwrap();
        assert!(c.action(OrderStatus).is_err());
    })
}

#[test]
fn withdraw_only_the_pending_review_once_and_verify_the_result() {
    const WAIT: &str = r#"{"operationId":"test-op","status":"PENDING"}"#;
    let ended = r#"{"status":"CANCELED"}"#;
    exercise(
        vec![
            body(SOURCE),
            body(SOURCE),
            body(CHECK),
            body(SOURCE),
            created(CREATED),
            body(CHALLENGE),
            body(WAIT),
            body(WAIT),
            body(""),
            body(ended),
        ],
        |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            let draft = c.action(transfer(835)).unwrap();
            c.action(Submit { review: 1 }).unwrap();
            assert!(c.action(WithdrawApproval { review: 1 }).is_err());
            let reply = c.action(Approval).unwrap();
            assert_eq!(reply["withdrawSummary"], draft["summary"]);
            let review = reply["withdrawReview"].as_u64().unwrap();
            assert_eq!(
                c.action(WithdrawApproval { review }).unwrap()["state"],
                "approval_canceled"
            );
            assert!(c.action(WithdrawApproval { review }).is_err());
            assert_eq!(c.action(Approval).unwrap()["state"], "approval_canceled");
            assert!(c.action(transfer(835)).is_err());
            assert!(c.action(OrderStatus).is_err());
        },
    );

    for (status, expected) in [
        (VALID, "card_approved"),
        (r#"{"status":"EXPIRED"}"#, "approval_expired"),
        (WAIT, "pending"),
    ] {
        let mut replies = vec![
            body(CARD),
            body(CARD),
            created(CHALLENGE),
            body(WAIT),
            body(status),
        ];
        if status == WAIT {
            replies.extend([body(""), body(WAIT), body(ended)]);
        }
        exercise(replies, |c| {
            c.action(CardSources).unwrap();
            let draft = c.action(card(2)).unwrap();
            c.action(Submit { review: 2 }).unwrap();
            let reply = c.action(Approval).unwrap();
            assert_eq!(reply["withdrawSummary"], draft["summary"]);
            let review = reply["withdrawReview"].as_u64().unwrap();
            let result = c.action(WithdrawApproval { review }).unwrap();
            assert_eq!(result["state"], expected);
            assert!(result["withdrawReview"].is_null());
            assert!(c.action(WithdrawApproval { review }).is_err());
            if status == WAIT {
                assert_eq!(c.action(Approval).unwrap()["state"], "approval_canceled");
            }
        });
    }
}

const CONTACTS: &str = r#"{"portable":{"preferredCommunicationCanal":"SMS","numeroMasque":"XX 12","numeroCrypte":"opaque"},"telephonesFixes":[{"preferredCommunicationCanal":"OTHER"}]}"#;
fn request_code(review: u64) -> crate::engine::Action {
    RequestOperationCode { review, index: 0 }
}
fn approve_code(review: u64, code: &str) -> crate::engine::Action {
    ConfirmOperationCode {
        review,
        code: code.into(),
    }
}

#[test]
fn operation_code_is_separate_from_login_and_never_automatically_replayed() {
    let setup = || {
        vec![
            body(SOURCE),
            body(SOURCE),
            body(CHECK),
            body(SOURCE),
            created(CREATED),
            body(CHALLENGE.replace("XCANAL", "SMS")),
            body(CONTACTS),
            body("{}"),
        ]
    };
    for outcome in ["approved", "refused", "different"] {
        let mut replies = setup();
        match outcome {
            "approved" => replies.extend([body("{}"), body(VALID)]),
            "different" => replies.push(body(r#"{"operationId":"other"}"#)),
            _ => replies.push(status(403)),
        }
        exercise(replies, |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            let review = c.action(transfer(835)).unwrap();
            let choice = c.action(Submit { review: 1 }).unwrap();
            assert_eq!(choice["codeSummary"], review["summary"]);
            assert_eq!(choice["phones"], json!(["•• 12"]));
            assert!(!choice.to_string().contains("opaque"));
            assert!(c.action(request_code(1)).is_err());
            assert!(
                c.action(RequestOperationCode {
                    review: 2,
                    index: 1
                })
                .is_err()
            );
            assert!(c.action(approve_code(2, "012345")).is_err());
            let prompt = c.action(request_code(2)).unwrap();
            assert_eq!(prompt["phone"], "•• 12");
            assert_eq!(c.action(Approval).unwrap(), prompt);
            assert!(c.action(request_code(2)).is_err());
            assert!(c.action(approve_code(2, "12a456")).is_err());
            assert!(c.action(approve_code(3, "012345")).is_err());
            let result = c.action(approve_code(2, "012345"));
            if outcome == "approved" {
                assert_eq!(result.unwrap()["state"], "transfer_approved");
            } else {
                assert!(result.is_err());
            }
            assert!(c.action(approve_code(2, "012345")).is_err());
            assert!(c.action(request_code(2)).is_err());
            assert!(c.action(transfer(835)).is_err());
        });
    }
}

#[test]
fn virtual_card_code_uses_reviewed_settings_and_reveals_only_the_returned_card() {
    let mut details: Value = serde_json::from_str(DETAILS).unwrap();
    details["active"] = json!(true);
    details["id"] = json!("generated");
    exercise(
        vec![
            body(CARD),
            body(CARD),
            created(CHALLENGE.replace("XCANAL", "SMS")),
            body(CONTACTS),
            created("{}"),
            created(details.to_string()),
            body(details.to_string().replace("generated", "another")),
            body(details.to_string()),
        ],
        |c| {
            c.action(CardSources).unwrap();
            c.action(card(2)).unwrap();
            let choice = c.action(Submit { review: 2 }).unwrap();
            assert_eq!(choice["codeReview"], 3);
            assert!(c.action(Reveal).is_err());
            c.action(request_code(3)).unwrap();
            assert_eq!(
                c.action(approve_code(3, "012345")).unwrap(),
                json!({"state":"card_approved"})
            );
            assert!(c.action(approve_code(3, "012345")).is_err());
            assert!(c.action(Reveal).is_err());
            assert_eq!(c.action(Reveal).unwrap()["code"], "000");
        },
    );
}

#[test]
fn challenge_selection_honors_the_bank_and_refuses_ambiguous_destinations() {
    let setup = |auth: &str| {
        vec![
            body(CARD),
            body(CARD),
            created(CHALLENGE.replace("XCANAL", auth)),
        ]
    };
    exercise(setup(r#"SMS","XCANAL"#), |c| {
        c.action(CardSources).unwrap();
        c.action(card(2)).unwrap();
        assert_eq!(c.action(Submit { review: 2 }).unwrap()["state"], "pending");
        assert!(c.action(request_code(3)).is_err());
        assert!(c.action(approve_code(3, "012345")).is_err());
    });
    let mut duplicate: Value = serde_json::from_str(CONTACTS).unwrap();
    duplicate["portablePro"] = duplicate["portable"].clone();
    for invalid in [
        duplicate.to_string(),
        CONTACTS.replace("XX 12", "123456"),
        "{}".into(),
    ] {
        let mut replies = setup("SMS");
        replies.push(body(invalid));
        exercise(replies, |c| {
            c.action(CardSources).unwrap();
            c.action(card(2)).unwrap();
            assert!(c.action(Submit { review: 2 }).is_err());
            assert!(c.action(request_code(3)).is_err());
        });
    }
    let mut replies = setup("SMS");
    replies.extend([body(CONTACTS), body(r#"{"operationId":"other"}"#)]);
    exercise(replies, |c| {
        c.action(CardSources).unwrap();
        c.action(card(2)).unwrap();
        c.action(Submit { review: 2 }).unwrap();
        assert!(c.action(request_code(3)).is_err());
        assert!(c.action(request_code(3)).is_err());
        assert!(c.action(approve_code(3, "012345")).is_err());
    });
}

#[test]
fn transfer_validation_notices_are_local_single_use_and_never_advance_approval() {
    fn rejected(data: Value, challenge: bool) -> Response {
        http::Response::builder()
            .status(400)
            .header("x-arkea-sca", if challenge { "1" } else { "0" })
            .body(data.to_string().into_bytes())
            .unwrap()
            .into()
    }
    let inputs = |response| {
        vec![
            body(SOURCE),
            body(SOURCE),
            body(CHECK),
            body(SOURCE),
            response,
        ]
    };
    for (code, phrase) in [
        ("DUPLICATE_FORCING_REQUIRED", "possible duplicate"),
        ("END_USAGE_MANDATORY", "Destination des fonds"),
        ("AVAILABLE_BALANCE_CARD_LIMIT", "insufficient"),
        ("LEGAL_CAPACITY_UNAUTHORIZED", "profile"),
        ("IP_PROCESSING_NOT_ALLOWED", "instant transfer"),
    ] {
        let reply = rejected(
            json!({"errors":[{"code":code,"message":"untrusted text"}]}),
            false,
        );
        exercise(inputs(reply), |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            let review = c.action(transfer(835)).unwrap();
            let notice = c.action(Submit { review: 1 }).unwrap();
            assert_eq!(notice["state"], "transfer_notice");
            assert!(notice["notice"].as_str().unwrap().contains(phrase));
            assert_eq!(notice["summary"], review["summary"]);
            assert!(!notice.to_string().contains("untrusted text"));
            assert!(c.action(Submit { review: 1 }).is_err());
            assert!(c.action(Approval).is_err());
        });
    }
    let known = json!({"code":"END_USAGE_MANDATORY"});
    for reply in [
        rejected(json!({"errors":[known]}), true),
        rejected(json!({"errors":[known,known]}), false),
        rejected(json!({"errors":[known],"id":"test-order"}), false),
        rejected(json!({"errors":[{"code":"unknown"}]}), false),
        rejected(json!({"errors":[]}), false),
    ] {
        exercise(inputs(reply), |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            c.action(transfer(835)).unwrap();
            assert!(
                matches!(c.action(Submit{review:1}),Err(ReadError::Unavailable(message)) if message.contains("Outcome unknown"))
            );
            assert!(c.action(Submit { review: 1 }).is_err());
        });
    }
}

#[test]
fn historical_virtual_card_purchases_stay_bound_to_one_report() {
    fn empty() -> Response {
        http::Response::builder()
            .status(204)
            .body("")
            .unwrap()
            .into()
    }
    let source = || body(CARD.replace("{},", ""));
    let item = |id: &str, minor: &str| {
        json!({
            "card":{"contractId":id,"maxAvailableAmount":{"currency":"EUR","value":"10.00"},"maskedPan":"0000********1234567"},
            "transaction":{"date":"2026-03-16","amount":{"value":minor,"currency":"EUR"}},
            "merchant":{"name":"Store"}
        })
    };
    let purchases = |id: &str| body(json!([item(id, "2.75"), item(id, "1.19")]).to_string());
    let lookup = || CardPurchases { selection: 1 };
    exercise(
        vec![
            source(),
            body(json!([item("historical", "2.75"), item("../bad", "1.50")]).to_string()),
            purchases("historical"),
            empty(),
            purchases("different"),
            body(json!([item("historical", "11.00")]).to_string()),
            source(),
            empty(),
            source(),
            empty(),
            source(),
            empty(),
        ],
        |c| {
            assert!(c.action(lookup()).is_err());
            let reply =
                serde_json::to_value(c.service_info(ServiceQuery::VirtualActivity).unwrap())
                    .unwrap();
            assert_eq!(reply["report"][0]["purchases"], 1);
            assert!(reply["report"][1].get("purchases").is_none());
            assert!(!reply.to_string().contains("historical"));
            assert!(c.action(CardPurchases { selection: 2 }).is_err());
            let result = c.action(lookup()).unwrap();
            assert_eq!(
                result["totals"],
                json!({"initial":1000,"purchases":394,"remaining":606})
            );
            assert_eq!(result["rows"].as_array().unwrap().len(), 2);
            assert!(!result.to_string().contains("historical"));
            assert_eq!(c.action(lookup()).unwrap(), json!({"rows":[]}));
            assert!(c.action(lookup()).is_err());
            assert_eq!(c.action(lookup()).unwrap()["totals"]["remaining"], 0);
            for query in [ServiceQuery::VirtualActivity, ServiceQuery::VirtualCards] {
                let empty = serde_json::to_value(c.service_info(query).unwrap()).unwrap();
                assert_eq!(empty["report"], json!([]));
                assert!(c.action(lookup()).is_err());
            }
            assert_eq!(c.action(manage()).unwrap()["rows"], json!([]));
        },
    );
}

fn own_session(steps: Vec<Response>, run: impl FnOnce(&mut Connection)) {
    let account = |id: &str| json!({"id":id,"balance":{"amount":"50","currency":"EUR"}});
    let portfolio = json!({"data":{"equipment":{"banking":{
        "current":{"accounts":[account("checking")]},
        "savings":{"accounts":[account("savings")]}
    }}}});
    let mut replies = replies()
        .into_iter()
        .take(FIRST_ACCOUNT)
        .chain([body(portfolio.to_string()), body("[]"), body("[]")])
        .chain(steps)
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, reply) = replies.next().unwrap();
        if i > FIRST_HISTORY + 1 {
            let req = builder.build().unwrap();
            let url = req.url();
            assert_eq!(url.host_str(), Some("api.fortuneo.fr"));
            assert_eq!(req.headers()["apikey"], "fixture");
            match url.path() {
                "/payment-request/v1/payment-requests/products" => {
                    assert_eq!(req.method(), reqwest::Method::GET);
                    let args = url.query_pairs().collect::<BTreeMap<_, _>>();
                    if args["limits"] == "true" {
                        assert_eq!(args["src-provider"], "ACC");
                        assert_eq!(args["tgt-provider"], "ACC");
                        assert_ne!(args["src-product-id"], args["tgt-product-id"]);
                    }
                }
                "/account-api/v2/accounts" | "/security/pending-operations/test-op/status" => {
                    assert_eq!(req.method(), reqwest::Method::GET);
                }
                "/payment-request/v1/payment-requests" => {
                    assert_eq!(req.method(), reqwest::Method::POST);
                    let data: Value =
                        serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                    assert_eq!(
                        data["sourceProduct"],
                        json!({"id":"checking","provider":"ACC"})
                    );
                    assert_eq!(
                        data["targetProduct"],
                        json!({"id":"savings","provider":"ACC"})
                    );
                    assert_eq!(data["fastExecution"], false);
                    assert_eq!(data["duplicateForcing"], false);
                    assert_eq!(data["paymentMean"], "CREDIT_ACCOUNT");
                    assert_eq!(
                        data["paymentValue"]["amount"],
                        json!({"value":8.35,"currency":"EUR"})
                    );
                }
                "/payment-request/v1/payment-requests/sensitive-operation/test-order/state" => {
                    assert_eq!(req.method(), reqwest::Method::POST);
                    let data: Value =
                        serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
                    assert_eq!(data, json!({"type":"SUBMITTED"}));
                }
                _ => panic!("unexpected request during internal transfer"),
            }
        }
        Ok(reply)
    });
    let mut c = bank.connect(&mut synthetic_answer).unwrap();
    c.refresh().unwrap();
    run(&mut c);
    drop(c);
    assert!(replies.next().is_none());
}

fn internal(reverse: bool) -> Value {
    let mut current =
        json!({"id":"checking","type":"current-account","provider":"ACC","label":"Primary"});
    let mut savings =
        json!({"id":"savings","type":"a-savings-account","provider":"ACC","label":"Livret"});
    if reverse {
        std::mem::swap(&mut current, &mut savings);
    }
    savings["limits"] = json!(
        ["UNITARY", "FAST_UNITARY", "SCHEDULED"]
            .map(|kind| json!({"type":kind,"maxAmount":{"value":20,"currency":"EUR"}}))
    );
    current["balance"] = json!({"value":50,"currency":"EUR"});
    current["targetProductLimits"] = json!([savings]);
    json!([current])
}

fn held() -> Value {
    let info = |id: &str, kind: &str, last: &str| {
        json!({
            "id":id,"productType":kind,"status":"OK","currency":"EUR","visible":true,
            "restricted":false,"pendingForFirstCredit":false,"maskedAccountNumber":format!("****{last}"),
            "associatedUsers":[{"role":"main","isMe":true}]
        })
    };
    json!([
        info("checking", "current-account", "1000"),
        info("savings", "a-savings-account", "2000")
    ])
}

fn internal_order() -> Value {
    let mut order: Value = serde_json::from_str(CREATED).unwrap();
    order["sourceProduct"] = json!({"id":"checking","type":"current-account","provider":"ACC"});
    order["targetProduct"] = json!({"id":"savings","type":"a-savings-account","provider":"ACC"});
    order
}

#[test]
fn own_transfers_bind_the_review_to_both_held_accounts_and_bank_order() {
    use crate::engine::TransferTiming;
    let date = time::OffsetDateTime::now_utc()
        .date()
        .next_day()
        .unwrap()
        .to_string();
    for scheduled in [false, true] {
        let listing = || body(internal(false).to_string());
        let accounts = || body(held().to_string());
        let mut order = internal_order();
        let kind = if scheduled {
            order["trigger"] = json!({"firstExecutionDate":format!("{date}T00:00:00Z"),"type":"CALENDAR","calendar":{"period":"MONTHLY"}});
            TransferTiming::Calendar {
                date: date.clone(),
                period: Some(crate::engine::Period::Monthly),
            }
        } else {
            TransferTiming::Standard
        };
        own_session(
            vec![
                listing(),
                listing(),
                listing(),
                accounts(),
                listing(),
                accounts(),
                created(order.to_string()),
                body(CHALLENGE),
                body(VALID),
            ],
            |c| {
                let directory =
                    serde_json::to_value(c.service_info(ServiceQuery::Directory).unwrap()).unwrap();
                let row = &directory["directory"]["sources"][0]["recipients"][0];
                assert_eq!(row["own_account"], true);
                assert_eq!(row["can_check_limits"], true);
                assert!(
                    c.action(Verify {
                        version: 1,
                        source: 0,
                        target: 0
                    })
                    .is_err()
                );
                let limits = serde_json::to_value(
                    c.service_info(ServiceQuery::Limits {
                        version: 1,
                        source: 0,
                        target: 0,
                    })
                    .unwrap(),
                )
                .unwrap();
                assert_eq!(limits["limits"].as_array().unwrap().len(), 2);
                assert!(!limits.to_string().contains("instant"));
                assert!(c.action(timed(TransferTiming::Instant)).is_err());
                let draft = c.action(timed(kind)).unwrap();
                let summary = draft["summary"].as_str().unwrap();
                assert!(summary.contains("From Primary · •••• 1000"));
                assert!(summary.contains("To Livret · •••• 2000"));
                assert!(summary.contains("Between your Fortuneo accounts"));
                assert!(summary.contains("8,35\u{a0}€"));
                assert!(!summary.contains("checking"));
                assert_eq!(c.action(Submit { review: 1 }).unwrap()["state"], "pending");
                assert!(c.action(Submit { review: 1 }).is_err());
                assert_eq!(c.action(Approval).unwrap()["state"], "transfer_approved");
            },
        );
    }
}

#[test]
fn own_transfers_reject_unheld_accounts_and_changed_details() {
    let list = || body(internal(false).to_string());
    let accounts = || body(held().to_string());
    for (field, invalid) in [
        ("id", json!("checking")),
        ("id", json!("unknown")),
        ("type", json!("current-account")),
        ("type", json!("external-account")),
        ("active", json!(false)),
    ] {
        let mut products = internal(false);
        products[0]["targetProductLimits"][0][field] = invalid;
        own_session(vec![body(products.to_string())], |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            assert!(
                c.service_info(ServiceQuery::Limits {
                    version: 1,
                    source: 0,
                    target: 0
                })
                .is_err()
            );
            assert!(c.action(transfer(835)).is_err());
        });
    }
    let mut changed = held();
    changed[1]["maskedAccountNumber"] = json!("****3333");
    let mut restricted = held();
    restricted[0]["restricted"] = json!(true);
    let mut delegate = held();
    delegate[1]["associatedUsers"][0]["role"] = json!("proxy");
    let mut wrong_order = internal_order();
    wrong_order["targetProduct"]["type"] = json!("external-account");
    let mut alert = internal(false);
    alert[0]["targetProductLimits"][0]["alertMessages"] = json!([{"key":"UNKNOWN"}]);
    for after in [
        vec![list(), body(changed.to_string())],
        vec![list(), body(restricted.to_string())],
        vec![list(), body(delegate.to_string())],
        vec![body(alert.to_string())],
        vec![list(), accounts(), created(wrong_order.to_string())],
    ] {
        let mut steps = vec![list(), list(), accounts()];
        steps.extend(after);
        own_session(steps, |c| {
            c.service_info(ServiceQuery::Directory).unwrap();
            c.action(transfer(835)).unwrap();
            assert!(c.action(Submit { review: 1 }).is_err());
            assert!(c.action(Submit { review: 1 }).is_err());
        });
    }
    let reverse = || body(internal(true).to_string());
    own_session(vec![reverse(), reverse(), reverse(), accounts()], |c| {
        c.service_info(ServiceQuery::Directory).unwrap();
        let limits = serde_json::to_value(
            c.service_info(ServiceQuery::Limits {
                version: 1,
                source: 0,
                target: 0,
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(limits["limits"].as_array().unwrap().len(), 1);
        assert_eq!(limits["limits"][0]["kind"], "standard");
        let draft = c.action(transfer(835)).unwrap();
        assert!(
            draft["summary"]
                .as_str()
                .unwrap()
                .contains("From Livret · •••• 2000")
        );
        c.action(Discard).unwrap();
        assert!(c.action(Submit { review: 1 }).is_err());
    });
}
