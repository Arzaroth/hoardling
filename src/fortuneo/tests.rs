use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use url::form_urlencoded;

const ENV: &str = r#"{"apigeeUrl":"https://api.fortuneo.fr/","apigeeApiKey":"fixture"}"#;
const RETURN: &str = "https://mabanque.fortuneo.fr/mon-espace";
const DETAIL: &str = "/fr/prive/mes-comptes/compte-courant/consulter-situation/consulter-solde.jsp";
const PORTAL: &str = "/oauth/portal-sso";
const SUMMARY: &str = r#"<div class="compte"><ul><li>
<a id="historique">No link</a>
<a id="historique" href="/autre.jsp">Other</a>
<a id="consulter_solde_1" href="/fr/prive/mes-comptes/compte-courant/consulter-situation/consulter-solde.jsp?index=2&amp;section=active">Balance</a>
</li></ul></div>"#;
const ACCOUNT: &str = "<script>const item = {accountId: 'item-3'};</script>";
const BALANCE: &str = r#"{"currency":"EUR","balances":[{"amount":{"value":"-12.40"}}]}"#;
const ROW: &str = r#"{"transactionDate":"2026-03-16","bookingDate":"2026-03-17","valueDate":"2026-03-18","label":{"originalLabel":"Market"},"amount":{"value":"-9.60"}}"#;
const PENDING: &str =
    r#"{"transactionDate":"2026-03-21","label":{"simplifiedLabel":"Order"},"amount":{"value":0}}"#;

fn body(value: impl Into<Vec<u8>>) -> Response {
    http::Response::new(value.into()).into()
}

fn status(code: u16) -> Response {
    http::Response::builder()
        .status(code)
        .body("synthetic private detail")
        .unwrap()
        .into()
}

fn redirect(location: &str) -> Response {
    http::Response::builder()
        .status(302)
        .header("Location", location)
        .body("")
        .unwrap()
        .into()
}

fn replies() -> Vec<Response> {
    let mut replies = vec![
        body(ENV),
        redirect(&format!("{RETURN}#session_id=test%2B1")),
        redirect(&format!("{RETURN}#code=T%3D%2B")),
        body(r#"{"access_token":"sample"}"#),
        body(""),
    ];
    for rows in [
        format!("[{ROW},{ROW},{PENDING}]"),
        format!("[{PENDING},{ROW},{ROW}]"),
    ] {
        replies.extend([
            body(SUMMARY),
            body(ACCOUNT),
            body(""),
            body(BALANCE),
            body(""),
            body(rows),
        ]);
    }
    replies
}

#[test]
fn single_interactive_session() {
    let mut asks = ["local user", "example&?", "-12,40"].into_iter();
    let mut responses = replies().into_iter();
    let mut challenge = String::new();
    let mut step = 0;
    let result = crate::live(
        true,
        true,
        |_| crate::input(Ok(asks.next().unwrap().into())),
        |builder| {
            let request = builder.build().unwrap();
            let url = request.url();
            let query = url.query_pairs().collect::<BTreeMap<_, _>>();
            let data = request
                .body()
                .and_then(|b| b.as_bytes())
                .unwrap_or_default();
            let fields = form_urlencoded::parse(data).collect::<BTreeMap<_, _>>();
            let (origin, path) = match step {
                0 => (SITE, "/env.json"),
                1 => {
                    assert_eq!(query["client_id"], "fixture");
                    assert_eq!(query["redirect_uri"], RETURN);
                    assert_eq!(query["code_challenge_method"], "S256");
                    challenge = query["code_challenge"].to_string();
                    (API, "/oauth-pkce/authorize")
                }
                2 => {
                    assert_eq!(query["session_id"], "test+1");
                    assert_eq!(fields["space"], "PART");
                    assert_eq!(fields["access_code"], "local user");
                    assert_eq!(fields["password"], "example&?");
                    (API, "/oauth-pkce/authorization-code")
                }
                3 => {
                    assert_eq!(fields["code"], "T=+");
                    assert_eq!(fields["rememberMe"], "false");
                    assert_eq!(
                        challenge,
                        STANDARD.encode(Sha256::digest(fields["code_verifier"].as_bytes()))
                    );
                    (API, "/oauth-pkce/token")
                }
                4 => (SITE, "/checkacces"),
                5 | 11 => (SITE, "/fr/prive/default.jsp"),
                6 | 12 => {
                    assert_eq!(query["section"], "active");
                    (SITE, DETAIL)
                }
                7 | 9 | 13 | 15 => (SITE, PORTAL),
                8 | 14 => (API, "/account-api/v2/accounts/item-3"),
                10 | 16 => {
                    assert_eq!(query["transactionType"], "CAV,PENDING");
                    assert_eq!(query["metadata"], "true");
                    (API, "/fto-transaction-api/v1/accounts/item-3/transactions")
                }
                _ => panic!("unexpected additional request"),
            };
            assert_eq!(url.origin().ascii_serialization(), origin);
            assert_eq!(url.path(), path);
            assert_eq!(request.headers()["referer"], format!("{SITE}/"));
            assert_eq!(
                request.method(),
                if (2..=4).contains(&step) {
                    "POST"
                } else {
                    "GET"
                }
            );
            assert_eq!(
                request.headers().contains_key("apikey"),
                path == PORTAL || (step >= 5 && origin == API)
            );
            if step != 2 {
                assert!(!fields.contains_key("password"));
            }
            step += 1;
            Ok(responses.next().unwrap())
        },
    );
    assert_eq!(result, Ok(()));
    assert_eq!(step, 17);
    assert!(asks.next().is_none());
}

fn stop(index: usize, change: Response) -> Failure {
    let mut scenario = replies();
    scenario[index] = change;
    scenario.truncate(index + 1);
    let mut responses = scenario.into_iter();
    let mut prompts = 0;
    let err = run(
        false,
        |_| {
            prompts += 1;
            Ok(Zeroizing::new("synthetic".into()))
        },
        |_| Ok(responses.next().expect("continued after failure")),
    )
    .unwrap_err();
    assert!(responses.next().is_none());
    assert_eq!(prompts, if index < 2 { 0 } else { 2 });
    assert!(!err.contains("synthetic"));
    err
}

#[test]
fn stop_on_protocol_changes() {
    for code in [400, 401, 403, 429, 503] {
        stop(2, status(code));
    }
    for value in [
        body("{}"),
        body("not json"),
        body(ENV.replace("api.fortuneo.fr", "example.invalid")),
        body(ENV.replace("fixture", "")),
        body(vec![0; MAX_BODY as usize + 1]),
    ] {
        stop(0, value);
    }
    for url in [
        "https://example.invalid/mon-espace#session_id=other",
        "https://mabanque.fortuneo.fr@invalid.example/mon-espace#session_id=x",
        "https://mabanque.fortuneo.fr/mon-espace#session_id=a&session_id=b",
        "https://mabanque.fortuneo.fr/mon-espace#extra=value",
        "https://mabanque.fortuneo.fr/mon-espace#error=denied",
        "https://mabanque.fortuneo.fr/mon-espace#challenge=required",
    ] {
        stop(1, redirect(url));
    }
    stop(2, status(200));
    stop(3, body(r#"{"error":"rejected"}"#));
    stop(4, redirect("https://example.invalid/"));
    assert_eq!(stop(3, body(r#"{"challenge":"required"}"#)), CHALLENGE);
    assert_eq!(stop(4, body(r#"{"scaRequired":true}"#)), CHALLENGE);
    assert_eq!(
        stop(7, body("<form><input type=password></form>")),
        CHALLENGE
    );
    assert_eq!(stop(7, body(r#"{"error":"rejected"}"#)), DENIED);
    stop(
        1,
        http::Response::builder()
            .status(302)
            .header("Location", &b"\xff"[..])
            .body("")
            .unwrap()
            .into(),
    );
    let sca = http::Response::builder()
        .header("X-Arkea-sca", "1")
        .body("")
        .unwrap();
    assert_eq!(stop(2, sca.into()), CHALLENGE);
    assert_eq!(
        stop(5, body("<div id=div_secu_forte_otp></div>")),
        CHALLENGE
    );
}

#[test]
fn denied_sign_in_never_continues() {
    let refusal = |code, data: &str| {
        http::Response::builder()
            .status(code)
            .body(data.to_owned())
            .unwrap()
            .into()
    };
    let sms = r#"{"error_code":"SCA_REQUESTED","sca_medias":[{"type_media":"SMS_MFA2"}],"error":"synthetic private detail"}"#;
    assert_eq!(stop(2, refusal(403, sms)), SCA_SMS);
    assert_eq!(
        stop(2, refusal(403, r#"{"error_code":"SCA_REQUESTED"}"#)),
        SCA
    );
    for data in [
        r#"{"scaRequired":true,"message":"synthetic private detail"}"#,
        r#"{"challenge":{"id":"synthetic private detail"}}"#,
        r#"{"challenge":"required"}"#,
        r#"{"challenge":true}"#,
        "  <div id=div_secu_forte_otp>synthetic private detail</div>",
    ] {
        assert_eq!(stop(2, refusal(403, data)), CHALLENGE);
    }
    for data in [
        "",
        r#"{"challenge":false,"scaRequired":false}"#,
        r#"{"challenge":null}"#,
        r#"{"challenge":{}}"#,
        r#"{"challenge":"  "}"#,
        r#"{"message":"SMS"}"#,
        r#"{"scaRequired":true"#,
        "<input type=password>",
        "<html>synthetic private detail</html>",
    ] {
        assert_eq!(stop(2, refusal(403, data)), DENIED);
    }
    let large = format!(
        r#"{{"scaRequired":true,"padding":"{}"}}"#,
        "x".repeat(MAX_DENIAL as usize)
    );
    assert_eq!(stop(2, refusal(403, &large)), DENIED);
    assert_eq!(stop(2, refusal(401, r#"{"scaRequired":true}"#)), CHALLENGE);
    assert_eq!(stop(3, body(r#"{"challenge":null}"#)), UNEXPECTED);
    for (location, expected) in [
        (format!("{RETURN}#otp=synthetic"), CHALLENGE),
        (format!("{RETURN}#code=synthetic"), DENIED),
        (
            "https://example.invalid/mon-espace#challenge=synthetic".into(),
            DENIED,
        ),
    ] {
        let response = http::Response::builder()
            .status(403)
            .header("Location", location)
            .body("")
            .unwrap();
        assert_eq!(stop(2, response.into()), expected);
    }
}

#[test]
fn sms_requires_explicit_sca_and_a_listed_method() {
    for (code, media, expected) in [
        (
            "SCA_REQUESTED",
            r#"[null,{"type_media":"SMS_MFA2"}]"#,
            SCA_SMS,
        ),
        ("SCA_REQUESTED", r#"[{"type_media":"OTHER"}]"#, SCA),
        ("SCA_REQUESTED", r#"{"type_media":"SMS_MFA2"}"#, SCA),
        ("SCA_REQUESTED", "null", SCA),
        ("OTHER", r#"[{"type_media":"SMS_MFA2"}]"#, DENIED),
    ] {
        let data = format!(r#"{{"error_code":"{code}","sca_medias":{media}}}"#);
        let response = http::Response::builder().status(403).body(data).unwrap();
        assert_eq!(stop(2, response.into()), expected);
    }
    let response = http::Response::builder()
        .status(403)
        .header("X-Arkea-sca", "1")
        .body(r#"{"error_code":"SCA_REQUESTED","sca_medias":[{"type_media":"SMS_MFA2"}]}"#)
        .unwrap();
    assert_eq!(stop(2, response.into()), SCA_SMS);
    let response = http::Response::builder()
        .status(403)
        .header("X-Arkea-sca", "1")
        .body("")
        .unwrap();
    assert_eq!(stop(2, response.into()), CHALLENGE);
    assert_eq!(stop(3, body(r#"{"error_code":"SCA_REQUESTED"}"#)), SCA);
}

#[test]
fn pending_verification_cannot_authorize_a_session() {
    let challenge = http::Response::builder()
        .status(403)
        .header("Location", format!("{RETURN}#code=synthetic-result"))
        .body(r#"{"error_code":"SCA_REQUESTED","sca_medias":[{"type_media":"SMS_MFA2"}]}"#)
        .unwrap();
    assert_eq!(stop(2, challenge.into()), SCA_SMS);

    for fields in [
        "code=synthetic-result&otp=required",
        "challenge=pending&code=synthetic-result",
    ] {
        assert_eq!(stop(2, redirect(&format!("{RETURN}#{fields}"))), CHALLENGE);
    }
}

#[test]
fn reject_ambiguous_accounts_and_financial_data() {
    for page in [
        body(vec![0xe9]),
        body(SUMMARY.repeat(2)),
        body(SUMMARY.replace(DETAIL, &format!("https://example.invalid{DETAIL}"))),
        body(SUMMARY.replace("compte\"", "compte selected\"")),
    ] {
        stop(5, page);
    }
    stop(6, body(ACCOUNT.replace("item-3", "..")));
    stop(
        6,
        body(format!("{ACCOUNT}{}", ACCOUNT.replace("item-3", "item-4"))),
    );
    stop(8, body(BALANCE.replace("EUR", "GBP")));
    stop(8, body(r#"{"currency":"EUR"}"#));
    for rows in [
        "[]",
        "{}",
        r#"[{"label":{"originalLabel":"No dates"}}]"#,
        "[{}]",
    ] {
        stop(10, body(rows));
    }
    stop(
        10,
        body(format!("[{}]", ROW.replace("2026-03-17", "invalid"))),
    );
    stop(16, body(format!("[{ROW},{PENDING}]")));
    stop(12, body(ACCOUNT.replace("item-3", "item-4")));
}

#[test]
fn cancellation_and_balance_mismatch_stop_early() {
    assert_eq!(crate::input(Ok(String::new())).unwrap_err(), "Cancelled.");
    assert!(crate::input(Err(std::io::Error::other("private"))).is_err());
    let mut calls = 0;
    let mut scenario = replies().into_iter();
    let check = run(
        true,
        |_| Ok(Zeroizing::new("0".into())),
        |_| {
            calls += 1;
            Ok(scenario.next().unwrap())
        },
    );
    assert!(check.unwrap_err().starts_with("Balance differs"));
    assert_eq!(calls, 11);
    let mut scenario = replies().into_iter();
    run(
        false,
        |_| Err("Cancelled."),
        |_| Ok(scenario.next().unwrap()),
    )
    .unwrap_err();
    assert_eq!(scenario.len(), 15);
    assert!(crate::send(Client::new().get("invalid url")).is_err());
}

#[test]
fn private_terminal_masks_and_restores_echo() {
    use nix::{
        pty::openpty,
        sys::termios::{LocalFlags, tcgetattr},
        unistd::write,
    };
    use std::{
        process::Command,
        thread::sleep,
        time::{Duration, Instant},
    };

    if std::env::var_os("HOARDLING_TEST_PTY").is_some() {
        for (field, expected) in [
            (Field::CustomerId, "009821"),
            (Field::Password, "synthetic input"),
            (Field::ConfirmSms, "yes"),
            (Field::SmsCode, "004290"),
            (Field::Balance, "-12,40"),
        ] {
            assert_eq!(crate::prompt(field).unwrap().as_str(), expected);
        }
        return;
    }
    let pty = openpty(None, None).unwrap();
    let echo = || {
        tcgetattr(&pty.master)
            .unwrap()
            .local_flags
            .contains(LocalFlags::ECHO)
    };
    assert!(echo());
    let mut child = Command::new(std::env::current_exe().unwrap())
        .env("HOARDLING_TEST_PTY", "1")
        .args([
            "--exact",
            "fortuneo::tests::private_terminal_masks_and_restores_echo",
            "--nocapture",
        ])
        .stdin(pty.slave.try_clone().unwrap())
        .stderr(pty.slave.try_clone().unwrap())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let master = std::fs::File::from(pty.master.try_clone().unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        use std::io::{BufReader, Read};
        for byte in BufReader::new(master)
            .bytes()
            .map_while(std::result::Result::ok)
        {
            if tx.send(byte).is_err() {
                break;
            }
        }
    });
    let mut output = String::new();
    let mut wait_for = |suffix: &str| {
        while !output.ends_with(suffix) {
            output.push(rx.recv_timeout(Duration::from_secs(3)).unwrap() as char);
        }
    };
    for (label, text, visible) in [
        ("customer ID (visible): ", "009821", true),
        ("password (hidden): ", "synthetic input", false),
        ("continue (hidden): ", "yes", false),
        ("SMS code (visible, Enter cancels): ", "004290", true),
        ("balance (hidden): ", "-12,40", false),
    ] {
        wait_for(label);
        let deadline = Instant::now() + Duration::from_secs(3);
        while echo() != visible && Instant::now() < deadline {
            sleep(Duration::from_millis(5));
        }
        assert_eq!(echo(), visible);
        write(&pty.master, text.as_bytes()).unwrap();
        if visible {
            wait_for(text);
        }
        write(&pty.master, b"\n").unwrap();
    }
    assert!(child.wait().unwrap().success());
    assert!(!output.contains("synthetic input"));
    assert!(echo());
}

#[test]
fn diagnostics_keep_private_fields_out_of_both_streams() {
    for case in [
        "single_interactive_session",
        "interactive_sms_session",
        "sms_attempt_ends_on_cancellation_or_failure",
        "sms_success_still_requires_one_valid_callback",
        "sms_callback_errors_are_private_and_terminal",
        "sms_stops_at_untrusted_or_incomplete_responses",
        "stop_on_protocol_changes",
        "setup_or_incomplete_responses_stop_before_another_request",
        "history_and_balance_ambiguity_stop_the_read",
        "history_formats_preserve_dates_labels_and_duplicates",
        "denied_sign_in_never_continues",
        "pending_verification_cannot_authorize_a_session",
    ] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("fortuneo::tests::{case}"),
                "--nocapture",
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
        let messages = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
        assert!(messages.contains("Starting authorization."));
        if case == "single_interactive_session" {
            assert!(messages.contains("3 returned rows"));
        }
        for sensitive in [
            "example&?",
            "local user",
            "example%26",
            "Market",
            "-12.40",
            "-12,40",
            "item-3",
            "sample",
            "test+1",
            "synthetic private detail",
            "synthetic-result",
            "session owner",
            "synthetic-private-grant",
            "synthetic-passphrase",
            "synthetic-operation",
            "synthetic-destination",
            "004290",
            "001234",
            "https://",
        ] {
            assert!(!messages.contains(sensitive));
        }
    }
}

#[test]
fn compare_all_dates_amounts_and_multiplicities() {
    for changed in [
        ROW.replace("2026-03-16", "2026-03-15"),
        ROW.replace("2026-03-17", "2026-03-16"),
        ROW.replace("2026-03-18", "2026-03-17"),
        ROW.replace("Market", "Other"),
        ROW.replace("-9.60", "-9.61"),
    ] {
        assert!(stop(16, body(format!("[{ROW},{changed},{PENDING}]"))).contains("changed"));
    }
    let mut scenario = replies();
    scenario[14] = body(BALANCE.replace("-12.40", "-12.41"));
    let mut scenario = scenario.into_iter();
    assert!(
        run(
            false,
            |_| Ok(Zeroizing::new("synthetic".into())),
            |_| Ok(scenario.next().unwrap())
        )
        .unwrap_err()
        .contains("changed")
    );
}

const SIGN_IN_PROMPT: &str = r#"{
    "error_code":"SCA_REQUESTED",
    "sca_tmp_token":"synthetic-private-grant",
    "operationId":"synthetic-operation",
    "sca_medias":[{"type_media":"SMS_MFA2","numero_crypte":"synthetic-destination"}]
}"#;

fn sms_challenge(data: &str) -> Response {
    http::Response::builder()
        .status(403)
        .body(data.to_owned())
        .unwrap()
        .into()
}

#[test]
fn interactive_sms_session() {
    for (status, reply) in [
        (200, ""),
        (200, r#"{"success":true}"#),
        (302, ""),
        (303, ""),
    ] {
        let response = http::Response::builder()
            .status(status)
            .header("Location", format!("{RETURN}#code=T%3D%2B"))
            .body(reply)
            .unwrap();
        let operation = format!("synthetic-operation+{status}&type=test");
        complete_sms_session(response.into(), &operation);
    }
}

fn complete_sms_session(grant: Response, operation: &str) {
    let mut responses = replies();
    responses[2] = grant;
    let challenge = SIGN_IN_PROMPT.replace("synthetic-operation", operation);
    responses.insert(2, sms_challenge(&challenge));
    responses.insert(3, body(r#"{"success":true}"#));
    let mut replies = responses.into_iter();
    let mut answers = [
        (Field::CustomerId, "session owner"),
        (Field::Password, "synthetic-passphrase"),
        (Field::ConfirmSms, "yes"),
        (Field::SmsCode, "004290"),
        (Field::Balance, "-12,40"),
    ]
    .into_iter();
    let mut step = 0;
    let result = run(
        true,
        |field| {
            let (expected, answer) = answers.next().unwrap();
            assert_eq!(field, expected);
            crate::input(Ok(answer.into()))
        },
        |builder| {
            let request = builder.build().unwrap();
            let data = request
                .body()
                .and_then(|b| b.as_bytes())
                .unwrap_or_default();
            let fields = form_urlencoded::parse(data).collect::<BTreeMap<_, _>>();
            assert!(!request.url().as_str().contains("synthetic-operation"));
            if step != 4 {
                assert!(!fields.contains_key("operationId"));
            }
            if step != 3 {
                assert!(!request.headers().contains_key("authorization"));
                assert!(!String::from_utf8_lossy(data).contains("synthetic-private-grant"));
            }
            match step {
                2 | 4 => {
                    assert_eq!(request.method(), "POST");
                    assert_eq!(request.url().origin().ascii_serialization(), API);
                    assert_eq!(request.url().path(), "/oauth-pkce/authorization-code");
                    assert_eq!(
                        request.url().query_pairs().collect::<BTreeMap<_, _>>()["session_id"],
                        "test+1"
                    );
                    assert_eq!(fields["access_code"], "session owner");
                    assert_eq!(fields["space"], "PART");
                    if step == 2 {
                        assert_eq!(fields["password"], "synthetic-passphrase");
                        assert!(!fields.contains_key("authenticationMethod"));
                    } else {
                        assert_eq!(fields["password"], "004290");
                        assert_eq!(fields["authenticationMethod"], "SMS_MFA2");
                        assert_eq!(fields["operationId"], operation);
                        assert_eq!(form_urlencoded::parse(data).count(), 5);
                        assert!(!String::from_utf8_lossy(data).contains("synthetic-passphrase"));
                    }
                }
                3 => {
                    assert_eq!(request.method(), "POST");
                    assert_eq!(
                        request.url().as_str(),
                        format!("{API}/security/operation/otp")
                    );
                    assert_eq!(request.headers()["apikey"], "fixture");
                    assert_eq!(
                        request.headers()["authorization"],
                        "Bearer synthetic-private-grant"
                    );
                    assert!(request.headers()["authorization"].is_sensitive());
                    assert_eq!(request.headers()["content-type"], "application/json");
                    assert_eq!(
                        serde_json::from_slice::<Value>(data).unwrap(),
                        serde_json::json!({
                            "operationId":operation, "typeMedia":"SMS_MFA2",
                            "valueMedia":"synthetic-destination","template":"FTOFROTP"
                        })
                    );
                }
                5 => assert_eq!(fields["code"], "T=+"),
                _ => assert!(!fields.contains_key("password")),
            }
            step += 1;
            Ok(replies.next().unwrap())
        },
    );
    assert_eq!(result, Ok(3));
    assert_eq!(step, 19);
    assert_eq!(replies.len(), 0);
    assert_eq!(answers.len(), 0);
}

fn stop_sms(replies_after_challenge: Vec<Response>, responses: &[&str]) -> Failure {
    let mut replies = replies()
        .into_iter()
        .take(2)
        .chain([sms_challenge(SIGN_IN_PROMPT)])
        .chain(replies_after_challenge);
    let mut answers = ["session owner", "synthetic-passphrase"]
        .into_iter()
        .chain(responses.iter().copied());
    let result = run(
        false,
        |_| crate::input(Ok(answers.next().expect("unexpected prompt").into())),
        |_| Ok(replies.next().expect("unexpected extra request")),
    );
    assert!(replies.next().is_none());
    assert!(answers.next().is_none());
    result.unwrap_err()
}

#[test]
fn sms_attempt_ends_on_cancellation_or_failure() {
    assert!(stop_sms(vec![], &["no"]).starts_with("Cancelled"));
    assert_eq!(stop_sms(vec![body("")], &["yes", ""]), "Cancelled.");
    assert!(stop_sms(vec![body("")], &["yes", "invalid"]).contains("Nothing submitted"));
    for response in [
        redirect("https://example.invalid"),
        body("not json"),
        body(r#"{"success":false}"#),
    ] {
        assert!(stop_sms(vec![response], &["yes"]).contains("SMS request"));
    }
    assert!(stop_sms(vec![body(""), status(200)], &["yes", "001234"]).contains("SMS verification"));
    assert_eq!(
        stop_sms(
            vec![body(""), sms_challenge(SIGN_IN_PROMPT)],
            &["yes", "001234"]
        ),
        SCA_SMS
    );
    assert_eq!(stop_sms(vec![status(403)], &["yes"]), DENIED);
    assert_eq!(
        stop_sms(vec![body(""), status(401)], &["yes", "001234"]),
        DENIED
    );
}

#[test]
fn only_one_unambiguous_sign_in_destination_can_be_used() {
    for data in [
        SIGN_IN_PROMPT.replace("synthetic-operation", ""),
        SIGN_IN_PROMPT.replace("synthetic-private-grant", ""),
        SIGN_IN_PROMPT.replace("synthetic-destination", ""),
        SIGN_IN_PROMPT.replace("SMS_MFA2", "OTHER"),
        SIGN_IN_PROMPT.replace("SCA_REQUESTED", "OTHER"),
        SIGN_IN_PROMPT.replace(
            "}]",
            r#"},{"type_media":"SMS_MFA2","numero_crypte":"other"}]"#,
        ),
    ] {
        stop(2, sms_challenge(&data));
    }
    for stage in [0, 1, 3, 4, 5, 7, 10] {
        assert_eq!(stop(stage, sms_challenge(SIGN_IN_PROMPT)), SCA_SMS);
    }
}

#[test]
fn sms_stops_at_untrusted_or_incomplete_responses() {
    let conflict = http::Response::builder()
        .status(403)
        .header("Location", format!("{RETURN}#code=synthetic-result"))
        .body(SIGN_IN_PROMPT)
        .unwrap();
    assert_eq!(stop(2, conflict.into()), SCA_SMS);
    let unauthorized = http::Response::builder()
        .status(401)
        .body(SIGN_IN_PROMPT)
        .unwrap();
    assert_eq!(stop(2, unauthorized.into()), SCA_SMS);
    for data in [
        SIGN_IN_PROMPT.replace("synthetic-private-grant", "invalid token"),
        SIGN_IN_PROMPT.replace("synthetic-operation", "invalid operation"),
        SIGN_IN_PROMPT.replace("synthetic-destination", "invalid destination"),
        SIGN_IN_PROMPT.replace("numero_crypte", "unrecognized"),
        SIGN_IN_PROMPT.replace("operationId", r#"operationId":"duplicate","operationId"#),
    ] {
        assert_eq!(stop(2, sms_challenge(&data)), SCA_SMS);
    }
    for delivery in [
        body(r#"{"error":"synthetic private detail"}"#),
        body(r#"{"error_code":"OTHER"}"#),
        body(r#"{"challenge":"required"}"#),
        body(vec![b' '; MAX_DENIAL as usize + 1]),
    ] {
        stop_sms(vec![delivery], &["yes"]);
    }
    for verification in [
        redirect("https://example.invalid/#code=synthetic-result"),
        redirect(&format!("{RETURN}#challenge=pending&code=synthetic-result")),
        redirect(&format!("{RETURN}#code=synthetic-result&code=other")),
        redirect(&format!("{RETURN}#error=synthetic-result")),
        status(429),
    ] {
        stop_sms(
            vec![
                http::Response::builder()
                    .status(204)
                    .body("")
                    .unwrap()
                    .into(),
                verification,
            ],
            &["yes", "001234"],
        );
    }
}

#[test]
fn sms_success_still_requires_one_valid_callback() {
    let verify = |response| stop_sms(vec![body(""), response], &["yes", "001234"]);
    for (content, kind) in [
        ("  ", "empty"),
        (r#"{"code":"synthetic-result"}"#, "JSON"),
        ("<html>synthetic private detail</html>", "markup"),
        ("synthetic private detail", "unknown"),
    ] {
        let reason = verify(body(content));
        assert!(reason.contains(kind));
        assert!(reason.contains("without an authorization callback"));
    }
    assert_eq!(verify(body(SIGN_IN_PROMPT)), SCA_SMS);
    assert!(verify(body(r#"{"error":"synthetic private detail"}"#)).contains("error"));
    let valid = format!("{RETURN}#code=synthetic-result");
    let callback = || http::Response::builder().header("Location", &valid);
    for response in [
        callback().header("Location", &valid).body("").unwrap(),
        callback().body(SIGN_IN_PROMPT).unwrap(),
        callback().body(r#"{"success":false}"#).unwrap(),
        callback()
            .body(r#"{"error":"synthetic private detail"}"#)
            .unwrap(),
        callback().body("synthetic private detail").unwrap(),
        http::Response::builder()
            .header("Location", "https://example.invalid/#code=synthetic-result")
            .body("")
            .unwrap(),
        http::Response::builder()
            .header("Location", format!("{valid}&challenge=1"))
            .body("")
            .unwrap(),
    ] {
        verify(response.into());
    }
    let oversized = callback()
        .body(vec![b' '; MAX_DENIAL as usize + 1])
        .unwrap();
    assert_eq!(verify(oversized.into()), "Response too large.");
}

#[test]
fn sms_callback_errors_are_private_and_terminal() {
    for (fields, expected) in [
        ("error=access_denied", "access_denied"),
        ("error=invalid%5Frequest", "invalid_request"),
        ("error=session_expired", "session_expired"),
        ("error=password_expired", "expired password"),
        ("error=invalid_grant", "invalid_grant"),
        ("error=unauthorized_client", "authorization client"),
        ("error=invalid_scope", "invalid_scope"),
        ("error=unsupported_response_type", "response type"),
        ("error=server_error", "service error"),
        ("error=synthetic-result", "unrecognized"),
        ("error=", "empty error field without"),
        ("error=access_denied&code=", "access_denied"),
        ("error=&code=synthetic-result", "with an empty error field"),
        ("error=access_denied&code=synthetic-result", "conflicting"),
        ("code=synthetic-result&error=access_denied", "conflicting"),
        ("error=access_denied&error=server_error", "multiple"),
        ("error=access_denied&challenge=pending", CHALLENGE),
    ] {
        let callback = http::Response::builder()
            .status(200)
            .header(
                "Location",
                format!("{RETURN}#{fields}&error_description=synthetic+private+detail"),
            )
            .body("")
            .unwrap();
        let reason = stop_sms(vec![body(""), callback.into()], &["yes", "001234"]);
        assert!(reason.contains(expected), "{reason}");
        assert!(!reason.contains("synthetic"));
    }
}

#[test]
fn setup_or_incomplete_responses_stop_before_another_request() {
    for flag in ["true", r#""true""#] {
        let reply = body(format!(
            r#"{{"firstAccess":{flag},"previousAuthenticationDate":"synthetic private detail"}}"#
        ));
        assert!(stop(3, reply).contains("first-time setup"));
    }
    for reply in ["{}", "null", r#"{"firstAccess":0}"#, r#"{"success":false}"#] {
        stop(3, body(reply));
    }
    for stage in [4, 7, 9] {
        for reply in [
            "unrecognized",
            r#"{"success":false}"#,
            r#"{"error_code":"synthetic private detail"}"#,
        ] {
            stop(stage, body(reply));
        }
    }
    for (stage, data) in [(3, r#"{"firstAccess":false}"#), (8, BALANCE), (10, "[]")] {
        let partial = http::Response::builder().status(206).body(data).unwrap();
        assert_eq!(stop(stage, partial.into()), UNEXPECTED);
    }
}

#[test]
fn history_and_balance_ambiguity_stop_the_read() {
    for balances in ["[]", r#"[{"amount":{"value":15}},{"amount":{"value":18}}]"#] {
        assert!(
            stop(
                8,
                body(format!(r#"{{"currency":"EUR","balances":{balances}}}"#))
            )
            .contains("exactly one")
        );
    }
    let partial = format!(r#"{{"transactions":[{ROW}],"nextCursor":"synthetic private detail"}}"#);
    for stage in [10, 16] {
        assert!(stop(stage, body(partial.clone())).contains("partial page"));
    }
    for reply in [
        "null".to_owned(),
        r#"{"transactions":{}}"#.to_owned(),
        format!(r#"{{"transactions":[{ROW}],"errors":["synthetic private detail"]}}"#),
        format!(r#"{{"transactions":[{ROW}],"challenge":"pending"}}"#),
    ] {
        stop(10, body(reply));
    }
}

fn compare_history(first: String, second: String) -> Result<usize> {
    let mut scenario = replies();
    scenario[3] = body(r#"{"firstAccess":"false","redirection":true}"#);
    scenario[10] = body(first);
    scenario[16] = body(second);
    let mut responses = scenario.into_iter();
    let result = run(
        false,
        |_| Ok(Zeroizing::new("synthetic".into())),
        |_| Ok(responses.next().unwrap()),
    );
    assert!(responses.next().is_none());
    result
}

#[test]
fn history_formats_preserve_dates_labels_and_duplicates() {
    let entry = r#"{"accountingDate":"2026-03-19","label":{"label":"synthetic private detail"},"amount":{"value":"0.00"}}"#;
    let first =
        format!(r#"{{"transactions":[{entry},{ROW},{entry}],"nextCursor":null,"errors":[]}}"#);
    assert_eq!(
        compare_history(first, format!("[{entry},{entry},{ROW}]")),
        Ok(3)
    );

    let row = r#"{"transactionDate":"2026-03-15","accountingDate":"2026-03-16","label":{"originalLabel":"Market","simplifiedLabel":"Order","label":"Display"},"amount":{"value":2}}"#;
    let first = format!(r#"{{"transactions":[{row}]}}"#);
    assert_eq!(compare_history(first.clone(), format!("[{row}]")), Ok(1));
    for changed in [
        row.replace("03-16", "03-17"),
        row.replace("Display", "Updated"),
        row.replace("Order", "Other"),
    ] {
        assert!(
            compare_history(first.clone(), format!("[{changed}]"))
                .unwrap_err()
                .contains("changed")
        );
    }
}
