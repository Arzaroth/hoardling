use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use url::form_urlencoded;

const ENV: &str = r#"{"apigeeUrl":"https://api.fortuneo.fr/","apigeeApiKey":"fixture"}"#;
const RETURN: &str = "https://mabanque.fortuneo.fr/mon-espace";
const FORMAT: usize = 4;
const FIRST_ACCOUNT: usize = 5;
const FIRST_HISTORY: usize = 6;
const SECOND_ACCOUNT: usize = 7;
const SECOND_HISTORY: usize = 8;
const ACCOUNT: &str = r#"{"id":"item-3","balance":{"amount":"-12.40","currency":"EUR"}}"#;

fn equipment(accounts: &str) -> Response {
    body(format!(
        r#"{{"data":{{"equipment":{{"banking":{{"current":{{"accounts":[{accounts}]}}}}}}}}}}"#
    ))
}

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
        body(r#"{"firstAccess":"false","redirection":false}"#),
        body(r#"{"enabled":false}"#),
    ];
    for rows in [
        format!("[{ROW},{ROW},{PENDING}]"),
        format!("[{PENDING},{ROW},{ROW}]"),
    ] {
        replies.extend([equipment(ACCOUNT), body(rows)]);
    }
    replies
}

#[test]
fn single_interactive_session() {
    let mut asks = ["local user", "example&?", "-12,40"].into_iter();
    let mut responses = replies().into_iter();
    let mut challenge = String::new();
    let mut step = 0;
    let result = crate::terminal::live(
        Options {
            verify_balance: true,
            reuse_session: false,
        },
        true,
        &mut |_| crate::terminal::input(Ok(asks.next().unwrap().into())),
        &mut Fortuneo(|builder: RequestBuilder| {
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
                FORMAT => (API, "/flag-bff/flags/RESTIT_SOLDE_DISTRI"),
                FIRST_ACCOUNT | SECOND_ACCOUNT => {
                    let query: Value = serde_json::from_slice(data).unwrap();
                    assert_eq!(query["operationName"], "Equipment");
                    assert_eq!(
                        query["query"],
                        "query Equipment { equipment { banking { current { accounts { id balance { amount currency } } } } } }"
                    );
                    assert_eq!(query["variables"], serde_json::json!({}));
                    (API, "/account-items-bff/graphql")
                }
                FIRST_HISTORY | SECOND_HISTORY => {
                    assert_eq!(url.query_pairs().count(), 2);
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
                if matches!(step, 2 | 3 | FIRST_ACCOUNT | SECOND_ACCOUNT) {
                    "POST"
                } else {
                    "GET"
                }
            );
            assert_eq!(
                request.headers().contains_key("apikey"),
                step >= FIRST_ACCOUNT
            );
            if step != 2 {
                assert!(!fields.contains_key("password"));
            }
            step += 1;
            Ok(responses.next().unwrap())
        }),
    );
    assert_eq!(result, Ok(()));
    assert_eq!(step, SECOND_HISTORY + 1);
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
    assert!(stop(3, body(r#"{"redirection":true}"#)).contains("legacy"));
    assert_eq!(stop(3, body(r#"{"redirection":"unknown"}"#)), UNEXPECTED);
    stop(FORMAT, body(r#"{"enabled":"false"}"#));
    stop(FIRST_ACCOUNT, body(r#"{"hasNext":true}"#));
    stop(3, body(r#"{"error":"rejected"}"#));
    stop(FORMAT, redirect("https://example.invalid/"));
    assert_eq!(stop(3, body(r#"{"challenge":"required"}"#)), CHALLENGE);
    assert_eq!(stop(FORMAT, body(r#"{"scaRequired":true}"#)), CHALLENGE);
    assert_eq!(
        stop(SECOND_ACCOUNT, body("<form><input type=password></form>")),
        CHALLENGE
    );
    assert_eq!(
        stop(SECOND_ACCOUNT, body(r#"{"error":"rejected"}"#)),
        DENIED
    );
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
        stop(FIRST_ACCOUNT, body("<div id=div_secu_forte_otp></div>")),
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
    for response in [
        body(b"<html>\xe9</html>".to_vec()),
        equipment(""),
        equipment(&format!("{ACCOUNT},{ACCOUNT}")),
        equipment(&ACCOUNT.replace("item-3", "..")),
        equipment(&ACCOUNT.replace("item-3", "a/b")),
        equipment(&ACCOUNT.replace("EUR", "GBP")),
        equipment(r#"{"id":"item-3"}"#),
        equipment(r#"{"id":"item-3","balance":{"currency":"EUR"}}"#),
    ] {
        stop(FIRST_ACCOUNT, response);
    }
    for rows in [
        "[]",
        "{}",
        r#"[{"label":{"originalLabel":"No dates"}}]"#,
        "[{}]",
    ] {
        stop(FIRST_HISTORY, body(rows));
    }
    stop(
        FIRST_HISTORY,
        body(format!("[{}]", ROW.replace("2026-03-17", "invalid"))),
    );
    stop(SECOND_HISTORY, body(format!("[{ROW},{PENDING}]")));
    stop(
        SECOND_ACCOUNT,
        equipment(&ACCOUNT.replace("item-3", "item-4")),
    );
}

#[test]
fn cancellation_and_balance_mismatch_stop_early() {
    assert_eq!(
        crate::terminal::input(Ok(String::new())).unwrap_err(),
        "Cancelled."
    );
    assert!(crate::terminal::input(Err(std::io::Error::other("private"))).is_err());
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
    assert_eq!(calls, SECOND_ACCOUNT);
    let mut scenario = replies().into_iter();
    run(
        false,
        |_| Err("Cancelled."),
        |_| Ok(scenario.next().unwrap()),
    )
    .unwrap_err();
    assert_eq!(scenario.len(), SECOND_HISTORY - 1);
    assert!(send(Client::new().get("invalid url")).is_err());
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
            assert_eq!(
                crate::terminal::prompt(field.question()).unwrap().as_str(),
                expected
            );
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
        "account_not_found_after_sms_stops_without_fallback",
        "sms_attempt_ends_on_cancellation_or_failure",
        "sms_success_still_requires_one_valid_callback",
        "sms_callback_errors_are_private_and_terminal",
        "sms_stops_at_untrusted_or_incomplete_responses",
        "stop_on_protocol_changes",
        "setup_or_incomplete_responses_stop_before_another_request",
        "history_and_balance_ambiguity_stop_the_read",
        "modern_account_requires_a_complete_current_balance",
        "modern_reads_only_compare_returned_current_accounts",
        "paged_history_never_compares_incomplete_data",
        "history_formats_preserve_dates_labels_and_duplicates",
        "transaction_timestamps_and_plain_labels_survive_both_reads",
        "history_reports_the_failed_field_without_disclosing_the_value",
        "authenticated_parse_failures_keep_the_session_without_retrying",
        "history_encodes_account_ids_once_for_both_formats",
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
            "item+3==",
            "item%2B3%3D%3D",
            "sample",
            "test+1",
            "synthetic private detail",
            "synthetic-only",
            "1773619200123",
            "synthetic-result",
            "session owner",
            "synthetic-private-grant",
            "synthetic-passphrase",
            "synthetic-operation",
            "synthetic-cursor",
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
        assert!(
            stop(SECOND_HISTORY, body(format!("[{ROW},{changed},{PENDING}]"))).contains("changed")
        );
    }
    let mut scenario = replies();
    scenario[SECOND_ACCOUNT] = equipment(&ACCOUNT.replace("-12.40", "-12.41"));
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
    responses[FORMAT] = body(r#"{"enabled":true}"#);
    responses[FIRST_HISTORY] = body(format!(
        r#"{{"transactions":[{ROW}],"nextCursor":"synthetic-cursor+&="}}"#
    ));
    responses[SECOND_HISTORY] = body(format!(
        r#"{{"transactions":[{PENDING},{ROW}],"nextCursor":42}}"#
    ));
    responses.insert(
        SECOND_HISTORY + 1,
        body(format!(r#"{{"transactions":[{ROW}],"nextCursor":null}}"#)),
    );
    responses.insert(
        FIRST_HISTORY + 1,
        body(format!(r#"{{"transactions":[{ROW},{PENDING}]}}"#)),
    );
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
            crate::terminal::input(Ok(answer.into()))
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
                7 | 10 => {
                    assert_eq!(request.method(), "POST");
                    assert_eq!(
                        request.url().as_str(),
                        "https://api.fortuneo.fr/account-items-bff/graphql"
                    );
                    assert_eq!(request.headers()["apikey"], "fixture");
                    assert_eq!(request.headers()["content-type"], "application/json");
                    let query: Value = serde_json::from_slice(data).unwrap();
                    assert_eq!(query["operationName"], "Equipment");
                }
                8 | 9 | 11 | 12 => {
                    let url = request.url();
                    assert_eq!(url.origin().ascii_serialization(), API);
                    assert_eq!(
                        url.path(),
                        "/fto-transaction-api/v2/accounts/item-3/transactions"
                    );
                    assert_eq!(request.method(), "GET");
                    assert_eq!(request.headers()["apikey"], "fixture");
                    let query = url.query_pairs().collect::<BTreeMap<_, _>>();
                    assert_eq!(query["transactionType"], "CAV,PENDING");
                    assert_eq!(query["metadata"], "true");
                    assert_eq!(query["breakDownLevel"], "TRANSACTIONS");
                    assert_eq!(
                        query["state"],
                        "INITIATED,RESERVED,PENDING,PREBOOKED,BOOKED"
                    );
                    assert_eq!(
                        query["family"],
                        "CARD_PAYMENT_IMM,CARD_REFUND_IMM,ATM_WITHDRAWAL"
                    );
                    assert_eq!(
                        query["expands"],
                        "BOOKED_TRANSACTION,LABELS,MERCHANT_METADATA,MARKETING_METADATA,PRODUCT_CONTEXT,SCHEDULED_TRANSACTION,INITIATED_TRANSACTION"
                    );
                    let cursor = match step {
                        9 => Some("synthetic-cursor+&="),
                        12 => Some("42"),
                        _ => None,
                    };
                    assert_eq!(query.get("nextCursor").map(|v| v.as_ref()), cursor);
                    assert_eq!(url.query_pairs().count(), 6 + usize::from(cursor.is_some()));
                }
                _ => assert!(!fields.contains_key("password")),
            }
            step += 1;
            Ok(replies.next().unwrap())
        },
    );
    assert_eq!(result, Ok(3));
    assert_eq!(step, 13);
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
        |_| crate::terminal::input(Ok(answers.next().expect("unexpected prompt").into())),
        |_| Ok(replies.next().expect("unexpected extra request")),
    );
    assert!(replies.next().is_none());
    assert!(answers.next().is_none());
    result.unwrap_err()
}

#[test]
fn account_not_found_after_sms_stops_without_fallback() {
    let grant = http::Response::builder()
        .status(200)
        .header("Location", format!("{RETURN}#code=synthetic-result"))
        .body("")
        .unwrap();
    let reply = stop_sms(
        vec![
            body(""),
            grant.into(),
            body(r#"{"firstAccess":false,"redirection":false}"#),
            body(r#"{"enabled":false}"#),
            status(404),
        ],
        &["yes", "001234"],
    );
    assert_eq!(reply, UNEXPECTED);
    assert_eq!(stop(SECOND_ACCOUNT, status(404)), UNEXPECTED);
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
    for stage in [
        0,
        1,
        3,
        FORMAT,
        FIRST_ACCOUNT,
        FIRST_HISTORY,
        SECOND_ACCOUNT,
        SECOND_HISTORY,
    ] {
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
    for stage in [FORMAT, FIRST_ACCOUNT, FIRST_HISTORY] {
        for reply in [
            "unrecognized",
            r#"{"success":false}"#,
            r#"{"error_code":"synthetic private detail"}"#,
        ] {
            stop(stage, body(reply));
        }
    }
    for (stage, data) in [
        (3, r#"{"firstAccess":false}"#),
        (FIRST_ACCOUNT, ACCOUNT),
        (FIRST_HISTORY, "[]"),
    ] {
        let partial = http::Response::builder().status(206).body(data).unwrap();
        assert_eq!(stop(stage, partial.into()), UNEXPECTED);
    }
}

#[test]
fn history_and_balance_ambiguity_stop_the_read() {
    for accounts in ["".to_owned(), format!("{ACCOUNT},{ACCOUNT}")] {
        assert!(stop(FIRST_ACCOUNT, equipment(&accounts)).contains("exactly one"));
    }
    let partial = format!(r#"{{"transactions":[{ROW}],"nextCursor":"synthetic private detail"}}"#);
    for stage in [FIRST_HISTORY, SECOND_HISTORY] {
        assert!(stop(stage, body(partial.clone())).contains("partial page"));
    }
    for reply in [
        "null".to_owned(),
        r#"{"transactions":{}}"#.to_owned(),
        format!(r#"{{"transactions":[{ROW}],"errors":["synthetic private detail"]}}"#),
        format!(r#"{{"transactions":[{ROW}],"challenge":"pending"}}"#),
    ] {
        stop(FIRST_HISTORY, body(reply));
    }
}

#[test]
fn history_encodes_account_ids_once_for_both_formats() {
    let account = ACCOUNT.replace("item-3", "item+3==");
    for (paged, version) in [(false, "v1"), (true, "v2")] {
        let mut scenario = replies();
        scenario[FORMAT] = body(format!(r#"{{"enabled":{paged}}}"#));
        for stage in [FIRST_ACCOUNT, SECOND_ACCOUNT] {
            scenario[stage] = equipment(&account);
        }
        for stage in [FIRST_HISTORY, SECOND_HISTORY] {
            scenario[stage] = body(format!(r#"{{"transactions":[{ROW}]}}"#));
        }
        let mut responses = scenario.into_iter().enumerate();
        let result = run(
            false,
            |_| Ok(Zeroizing::new("synthetic".into())),
            |builder| {
                let (stage, reply) = responses.next().unwrap();
                if matches!(stage, FIRST_HISTORY | SECOND_HISTORY) {
                    assert_eq!(
                        builder.build().unwrap().url().path(),
                        format!(
                            "/fto-transaction-api/{version}/accounts/item%2B3%3D%3D/transactions"
                        )
                    );
                }
                Ok(reply)
            },
        );
        assert_eq!(result, Ok(1));
        assert!(responses.next().is_none());
    }
}

fn compare_history(first: String, second: String) -> Result<usize> {
    let mut scenario = replies();
    scenario[FIRST_HISTORY] = body(first);
    scenario[SECOND_HISTORY] = body(second);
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

#[test]
fn modern_account_requires_a_complete_current_balance() {
    for reply in [
        r#"{"data":{"equipment":{"banking":{"savings":{"accounts":[]}}}}}"#,
        r#"{"data":{"equipment":{"banking":{"current":null}}}}"#,
        r#"{"data":null,"errors":[{"message":"synthetic private detail"}]}"#,
        r#"{"incremental":[]}"#,
        r#"{"pending":[{"id":"item-3"}]}"#,
    ] {
        stop(FIRST_ACCOUNT, body(reply));
    }
    for account in [
        r#"{"id":"item-3","balance":null}"#,
        r#"{"id":"item-3","balance":{"currency":"EUR","amount":false}}"#,
        r#"{"id":"item-3","balance":{"currency":"EUR","amount":"0.001"}}"#,
        r#"{"accountNumber":"item-3","balance":{"currency":"EUR","amount":5}}"#,
    ] {
        stop(FIRST_ACCOUNT, equipment(account));
    }
    for id in [
        "",
        ".",
        "..",
        "%2e%2e",
        "a#frag",
        "a?b",
        "a b",
        "a\\\\b",
        &"x".repeat(513),
    ] {
        assert!(
            stop(FIRST_ACCOUNT, equipment(&ACCOUNT.replace("item-3", id))).contains("identifier")
        );
    }
    let complete =
        format!(r#""data":{{"equipment":{{"banking":{{"current":{{"accounts":[{ACCOUNT}]}}}}}}}}"#);
    for marker in [
        r#""hasNext":true"#,
        r#""errors":[{"message":"synthetic private detail"}]"#,
        r#""pending":[] "#,
    ] {
        stop(FIRST_ACCOUNT, body(format!("{{{complete},{marker}}}")));
    }
}

fn paged_failure(pages: Vec<Response>) -> Failure {
    let mut scenario = replies();
    scenario[FORMAT] = body(r#"{"enabled":true}"#);
    scenario.truncate(FIRST_HISTORY);
    let mut responses = scenario.into_iter().chain(pages);
    let reason = run(
        false,
        |_| Ok(Zeroizing::new("synthetic".into())),
        |_| {
            Ok(responses
                .next()
                .expect("continued after incomplete history"))
        },
    )
    .unwrap_err();
    assert!(responses.next().is_none());
    reason
}

#[test]
fn paged_history_never_compares_incomplete_data() {
    let page = |cursor: &str| {
        body(format!(
            r#"{{"transactions":[{ROW}],"nextCursor":{cursor}}}"#
        ))
    };
    for cursor in [
        "true",
        r#""""#,
        r#"" ""#,
        "{}",
        "-1",
        "1.5",
        &format!(r#""{}""#, "x".repeat(2049)),
    ] {
        assert!(paged_failure(vec![page(cursor)]).contains("partial page"));
    }
    assert!(
        paged_failure(vec![body(r#"{"transactions":[],"nextCursor":"abc"}"#)])
            .contains("partial page")
    );
    assert!(paged_failure(vec![page("1"), page("2"), page("1")]).contains("partial page"));
    assert_eq!(
        paged_failure(vec![page("1"), body(r#"{"challenge":"required"}"#)]),
        CHALLENGE
    );
    assert!(paged_failure(vec![body(format!("[{ROW}]"))]).contains("transaction response"));
    assert!(paged_failure((1..=16).map(|n| page(&n.to_string())).collect()).contains("limit"));
}

#[test]
fn modern_reads_only_compare_returned_current_accounts() {
    let mut responses = replies();
    responses[3] = body(r#"{"firstAccess":false}"#);
    responses[FIRST_ACCOUNT] = body(format!(
        r#"{{"hasNext":false,"data":{{"equipment":{{"banking":{{"current":{{"accounts":[{ACCOUNT}]}},"savings":{{"accounts":[{{"id":"synthetic private detail"}}]}}}}}}}}}}"#
    ));
    responses[SECOND_ACCOUNT] = equipment(&ACCOUNT.replace(r#""-12.40""#, "-12.4"));
    let mut responses = responses.into_iter();
    let mut answers = ["session owner", "synthetic-passphrase", "-12,40"].into_iter();
    let result = run(
        true,
        |_| crate::terminal::input(Ok(answers.next().unwrap().into())),
        |_| Ok(responses.next().unwrap()),
    );
    assert_eq!(result, Ok(3));
    assert!(answers.next().is_none());
    assert!(responses.next().is_none());
}

#[test]
fn local_session_survives_a_missing_route_and_stops_on_denial() {
    use reqwest::cookie::CookieStore;
    let vault = local::Vault::isolated();
    let jar = Arc::new(vault.take().unwrap());
    let mut replies = replies().into_iter().enumerate();
    let result = run_session(
        false,
        |_| crate::terminal::input(Ok("synthetic".into())),
        |builder| {
            let (stage, reply) = replies.next().unwrap();
            let request = builder.build().unwrap();
            if stage == 3 {
                jar.set_cookies(
                    &mut [&HeaderValue::from_static(
                        "test=synthetic; Secure; HttpOnly; Path=/",
                    )]
                    .into_iter(),
                    request.url(),
                );
            }
            Ok(if stage == FIRST_ACCOUNT {
                status(404)
            } else {
                reply
            })
        },
        &vault,
        jar.clone(),
    );
    assert_eq!(result, Err(UNEXPECTED));
    for denied in [false, true] {
        let jar = Arc::new(vault.take().unwrap());
        assert!(jar.resumed());
        let mut responses = self::replies()
            .into_iter()
            .enumerate()
            .filter(|(stage, _)| *stage == 0 || *stage >= FORMAT);
        let result = run_session(
            true,
            |field| {
                assert_eq!(field, Field::Balance);
                crate::terminal::input(Ok("-12,40".into()))
            },
            |builder| {
                let (stage, reply) = responses.next().unwrap();
                let request = builder.build().unwrap();
                assert!(!request.url().path().contains("oauth"));
                if stage != 0 {
                    assert_eq!(jar.cookies(request.url()).unwrap(), "test=synthetic");
                }
                Ok(if denied && stage == FIRST_ACCOUNT {
                    status(401)
                } else {
                    reply
                })
            },
            &vault,
            jar.clone(),
        );
        if denied {
            assert_eq!(result, Err(DENIED));
            assert_eq!(responses.next().unwrap().0, FIRST_HISTORY);
        } else {
            assert_eq!(result, Ok(3));
            assert!(responses.next().is_none());
        }
    }
    assert!(!vault.take().unwrap().resumed());
}

#[test]
fn separate_process_resumes_only_the_synthetic_session() {
    use reqwest::cookie::CookieStore;
    const CHILD: &str = "HOARDLING_SYNTHETIC_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut replies = replies()
            .into_iter()
            .enumerate()
            .filter(|(stage, _)| *stage == 0 || *stage >= FORMAT);
        crate::terminal::live(
            Options {
                verify_balance: false,
                reuse_session: true,
            },
            true,
            &mut |_| panic!("unexpected sign-in"),
            &mut Fortuneo(|builder: RequestBuilder| {
                let (stage, reply) = replies.next().unwrap();
                let request = builder.build().unwrap();
                if stage == FORMAT {
                    assert!(request.url().path().starts_with("/flag-bff/"));
                }
                Ok(reply)
            }),
        )
        .unwrap();
        assert!(replies.next().is_none());
        return;
    }
    {
        let vault = local::Vault::open().unwrap();
        let jar = local::Cookies::default();
        let url = url::Url::parse(&format!("{API}/oauth-pkce/token")).unwrap();
        jar.set_cookies(
            &mut [&HeaderValue::from_static(
                "test=synthetic-only; Secure; HttpOnly; Path=/",
            )]
            .into_iter(),
            &url,
        );
        vault.save(&jar, local::now()).unwrap();
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .env(CHILD, "1")
        .args([
            "--exact",
            "fortuneo::tests::separate_process_resumes_only_the_synthetic_session",
            "--nocapture",
        ])
        .output()
        .unwrap();
    forget().unwrap();
    assert!(output.status.success());
    let diagnostics = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
    assert!(diagnostics.contains("Using the local Fortuneo session."));
    assert!(diagnostics.contains("Both reads agree"));
    assert!(!diagnostics.contains("synthetic-only"));
}

#[test]
fn transaction_timestamps_and_plain_labels_survive_both_reads() {
    let entry = r#"{"transactionDate":1773619200123,"bookingDate":"2026-03-16T08:12:34.123Z","accountingDate":"2026-03-16T10:12:34+0200","valueDate":"2026-03-16T10:12:34","label":"synthetic private detail","amount":{"value":-1.23}}"#;
    let first = format!("[{entry},{ROW},{entry}]");
    let other = entry.replace(
        r#""label":"synthetic private detail""#,
        r#""label":{"label":"synthetic private detail"}"#,
    );
    assert_eq!(
        compare_history(
            first.clone(),
            format!(r#"{{"transactions":[{other},{entry},{ROW}]}}"#)
        ),
        Ok(3)
    );
    for changed in [
        entry.replace("1773619200123", "1773619200124"),
        entry.replace(".123Z", ".124Z"),
        entry.replace("+0200", "+0300"),
        entry.replace("10:12:34\"", "10:12:35\""),
        entry.replace("private detail", "changed"),
    ] {
        assert!(
            compare_history(first.clone(), format!("[{entry},{ROW},{changed}]"))
                .unwrap_err()
                .contains("changed")
        );
    }
    let mut scenario = replies();
    scenario[FORMAT] = body(r#"{"enabled":true}"#);
    let offset = entry
        .replace("10:12:34+0200", "10:12:34+02:00")
        .replace("10:12:34\"", "10:12:34.567\"");
    for stage in [FIRST_HISTORY, SECOND_HISTORY] {
        scenario[stage] = body(format!(r#"{{"transactions":[{offset}]}}"#));
    }
    let mut responses = scenario.into_iter();
    assert_eq!(
        run(
            false,
            |_| crate::terminal::input(Ok("synthetic".into())),
            |_| Ok(responses.next().unwrap())
        ),
        Ok(1)
    );
    assert!(responses.next().is_none());
}

#[test]
fn history_reports_the_failed_field_without_disclosing_the_value() {
    let blank = ROW.replace("2026-03-17", " ");
    assert_eq!(
        compare_history(format!("[{blank}]"), format!("[{blank}]")),
        Ok(1)
    );
    for (field, invalid) in [
        ("transactionDate", serde_json::json!("2026-02-29")),
        ("bookingDate", serde_json::json!("synthetic private detail")),
        ("accountingDate", serde_json::json!("2026-03-16T33:00:00Z")),
        ("valueDate", serde_json::json!(i64::MAX)),
        ("transactionDate", serde_json::json!(1.5)),
        ("transactionDate", serde_json::json!({})),
    ] {
        let mut row: Value = serde_json::from_str(ROW).unwrap();
        row[field] = invalid;
        let error = stop(FIRST_HISTORY, body(format!("[{ROW},{row}]")));
        assert!(error.contains(field));
    }
    for (bad, expected) in [
        ("null", "transaction object"),
        (r#"{"label":" ","transactionDate":"2026-01-01"}"#, "label"),
        (
            r#"{"label":"synthetic private detail","valueDate":""}"#,
            "no date",
        ),
    ] {
        assert!(stop(FIRST_HISTORY, body(format!("[{ROW},{bad}]"))).contains(expected));
    }
}

#[test]
fn authenticated_parse_failures_keep_the_session_without_retrying() {
    use reqwest::cookie::CookieStore;
    let vault = local::Vault::isolated();
    let mut signed_in = false;
    for (stage, response) in [
        (
            FIRST_HISTORY,
            body(format!(
                "[{}]",
                ROW.replace("2026-03-17", "synthetic private detail")
            )),
        ),
        (FORMAT, body("{}")),
        (FIRST_ACCOUNT, equipment("{}")),
        (FIRST_HISTORY, body(r#"{"transactions":{}}"#)),
        (SECOND_HISTORY, body("[{}]")),
    ] {
        let jar = Arc::new(vault.take().unwrap());
        assert_eq!(jar.resumed(), signed_in);
        let mut scenario = replies();
        scenario[stage] = response;
        let mut responses = scenario
            .into_iter()
            .enumerate()
            .take(stage + 1)
            .filter(|(i, _)| !signed_in || *i == 0 || *i >= FORMAT);
        let result = run_session(
            false,
            |_| {
                assert!(!signed_in);
                crate::terminal::input(Ok("synthetic".into()))
            },
            |builder| {
                let (i, response) = responses.next().expect("continued after parse error");
                let request = builder.build().unwrap();
                if i == 3 {
                    jar.set_cookies(
                        &mut [&HeaderValue::from_static(
                            "test=synthetic-only; Secure; HttpOnly; Path=/",
                        )]
                        .into_iter(),
                        request.url(),
                    );
                }
                if signed_in && i >= FORMAT {
                    assert!(!request.url().path().contains("oauth"));
                    assert_eq!(jar.cookies(request.url()).unwrap(), "test=synthetic-only");
                }
                Ok(response)
            },
            &vault,
            jar.clone(),
        );
        assert!(result.is_err());
        assert!(responses.next().is_none());
        signed_in = true;
    }
    assert!(vault.take().unwrap().resumed());
}

#[test]
fn untrusted_responses_never_retain_an_authenticated_session() {
    use reqwest::cookie::CookieStore;
    let vault = local::Vault::isolated();
    for response in [
        status(401),
        status(403),
        redirect(RETURN),
        body("<input type=password>"),
        body(r#"{"challenge":"required"}"#),
        body(r#"{"errors":[{}]}"#),
        body("broken"),
        http::Response::builder()
            .status(404)
            .header("X-Arkea-sca", "1")
            .body("")
            .unwrap()
            .into(),
    ] {
        let jar = Arc::new(vault.take().unwrap());
        let mut steps = [
            body(ENV),
            body(r#"{"enabled":false}"#),
            equipment(ACCOUNT),
            response,
        ]
        .into_iter();
        let url = url::Url::parse(&format!("{API}/oauth-pkce/token")).unwrap();
        jar.set_cookies(
            &mut [&HeaderValue::from_static(
                "test=synthetic-only; Secure; HttpOnly; Path=/",
            )]
            .into_iter(),
            &url,
        );
        vault.save(&jar, local::now()).unwrap();
        let restored = Arc::new(vault.take().unwrap());
        assert!(restored.resumed());
        let result = run_session(
            false,
            |_| panic!("unexpected sign-in"),
            |_| Ok(steps.next().unwrap()),
            &vault,
            restored,
        );
        assert!(result.is_err());
        assert!(steps.next().is_none());
        assert!(!vault.take().unwrap().resumed());
    }
}

fn synthetic_answer(_: Question) -> Result<Zeroizing<String>> {
    Ok(Zeroizing::new("synthetic".into()))
}

#[test]
fn one_sign_in_can_refresh_without_reprompting_or_mixing_cache_and_live_results() {
    use crate::engine::{HistoryScope, Product, TransactionDate};
    let mut replies = replies().into_iter().take(FIRST_HISTORY + 1).chain([
        body(r#"{"enabled":true}"#),
        equipment(&ACCOUNT.replace("-12.40", "999.99")),
        body(format!(r#"{{"transactions":[{ROW}],"nextCursor":"more"}}"#)),
        body(r#"{"transactions":[{"valueDate":1773619200123,"coming":true,"description":{"type":"Carte"},"metadata":{"category":{"label":"Transport"}},"label":{"originalLabel":"raw","simplifiedLabel":"short","label":"display"},"cardOperationWarning":{"title":"Pending","message":"Merchant notice"},"amount":{"value":0.04,"currency":"EUR"}}]}"#),
        body(r#"{"enabled":false}"#),
        equipment(ACCOUNT),
        body("[]"),
        status(401),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(replies.next().expect("unexpected request")));
    let mut prompts = 0;
    let mut connection = bank
        .connect(&mut |q| {
            prompts += 1;
            synthetic_answer(q)
        })
        .unwrap();
    assert_eq!(connection.provider_id(), "fortuneo");
    assert!(connection.cached().is_none());
    let first = &connection.refresh().unwrap().account;
    assert_eq!(first.balance_minor, -1240);
    assert_eq!(first.currency.code, "EUR");
    assert_eq!(first.currency.minor_digits, 2);
    assert!(first.product == Product::Current);
    assert!(first.scope == HistoryScope::ReturnedActivity);
    assert_eq!(first.transactions.len(), 3);
    for row in &first.transactions[..2] {
        assert_eq!(row.label, "Market");
        assert!(row.original_label.is_none());
        assert!(row.simplified_label.is_none());
        assert!(row.card_warning.is_none());
        assert_eq!(row.amount_minor, -960);
        assert!(row.transaction_date == Some(TransactionDate::Iso("2026-03-16".into())));
        assert!(row.booking_date == Some(TransactionDate::Iso("2026-03-17".into())));
        assert!(row.value_date == Some(TransactionDate::Iso("2026-03-18".into())));
        assert!(row.accounting_date.is_none());
    }
    assert_eq!(first.transactions[2].label, "Order");
    let second = &connection.refresh().unwrap().account;
    assert!(second.scope == HistoryScope::CardsAndAtms);
    assert_eq!(second.balance_minor, 99999);
    assert_eq!(second.transactions.len(), 2);
    assert_eq!(second.transactions[1].label, "display");
    assert_eq!(
        second.transactions[1].original_label.as_deref(),
        Some("raw")
    );
    assert_eq!(
        second.transactions[1].simplified_label.as_deref(),
        Some("short")
    );
    assert_eq!(
        second.transactions[1].card_warning,
        Some(("Pending".into(), "Merchant notice".into()))
    );
    assert_eq!(second.transactions[1].pending, Some(true));
    assert_eq!(second.transactions[1].kind.as_deref(), Some("Carte"));
    assert_eq!(
        second.transactions[1].category.as_deref(),
        Some("Transport")
    );
    assert_eq!(second.transactions[0].pending, None);
    assert_eq!(second.transactions[1].amount_minor, 4);
    assert!(second.transactions[1].value_date == Some(TransactionDate::UnixMillis(1773619200123)));
    let last = connection.refresh().unwrap();
    assert!(last.account.transactions.is_empty());
    let received_at = last.received_at;
    for _ in 0..2 {
        assert!(matches!(
            connection.refresh(),
            Err(ReadError::SignInRequired)
        ));
        assert_eq!(connection.cached().unwrap().received_at, received_at);
    }
    connection.disconnect();
    assert!(connection.cached().is_none());
    drop(connection);
    assert_eq!(prompts, 2);
    assert!(replies.next().is_none());
}

#[test]
fn an_incomplete_refresh_cannot_replace_the_last_good_reading() {
    let foreign = ROW.replace(r#""value":"#, r#""currency":"USD","value":"#);
    let mut replies = replies().into_iter().take(FIRST_HISTORY + 1).chain([
        body(r#"{"enabled":true}"#),
        equipment(&ACCOUNT.replace("-12.40", "999.99")),
        body(format!(r#"{{"transactions":[{ROW}],"nextCursor":"more"}}"#)),
        body(format!(r#"{{"transactions":[{foreign}]}}"#)),
        body(r#"{"enabled":false}"#),
        equipment(&ACCOUNT.replace("item-3", "item-4")),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(replies.next().expect("unexpected request")));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let received_at = connection.refresh().unwrap().received_at;
    assert!(matches!(
        connection.refresh(),
        Err(ReadError::Unavailable("Unsupported transaction currency."))
    ));
    assert_eq!(connection.cached().unwrap().received_at, received_at);
    assert_eq!(connection.cached().unwrap().account.balance_minor, -1240);
    assert!(matches!(
        connection.refresh(),
        Err(ReadError::AccountChanged)
    ));
    assert!(matches!(
        connection.refresh(),
        Err(ReadError::SignInRequired)
    ));
    assert_eq!(connection.cached().unwrap().account.reference, "item-3");
    drop(connection);
    assert!(replies.next().is_none());
}

#[test]
fn cancelled_sign_in_and_terminal_read_errors_never_retry() {
    let mut steps = replies().into_iter().take(2);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(steps.next().unwrap()));
    assert!(matches!(
        bank.connect(&mut |_| Ok(Zeroizing::new(String::new()))),
        Err("Cancelled.")
    ));
    assert_eq!(steps.len(), 0);

    let mut steps = replies().into_iter().take(FORMAT).chain([status(400)]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(steps.next().unwrap()));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    assert!(matches!(connection.refresh(), Err(ReadError::Stopped(_))));
    assert!(connection.cached().is_none());
    assert!(matches!(
        connection.refresh(),
        Err(ReadError::SignInRequired)
    ));
}

#[test]
fn interrupted_and_transient_reads_leave_the_session_available_until_bank_denial() {
    let mut replies = replies().into_iter().take(FORMAT).map(Ok).chain([
        Err(NETWORK),
        Err(CANCELLED),
        Ok(status(429)),
        Ok(status(503)),
        Ok(body(r#"{"enabled":false}"#)),
        Ok(equipment(ACCOUNT)),
        Ok(body("[]")),
        Ok(status(403)),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| replies.next().expect("unexpected request"));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    for reason in [NETWORK, CANCELLED, RATE_LIMIT, UNAVAILABLE] {
        assert!(
            matches!(connection.refresh(), Err(ReadError::Unavailable(message)) if message == reason)
        );
    }
    assert_eq!(connection.refresh().unwrap().account.balance_minor, -1240);
    for _ in 0..2 {
        assert!(matches!(
            connection.refresh(),
            Err(ReadError::SignInRequired)
        ));
    }
    assert_eq!(connection.cached().unwrap().account.balance_minor, -1240);
}

#[test]
fn portfolio_keeps_products_separate_and_checks_every_reference_before_history() {
    use crate::engine::{HistoryScope, Product};
    let holdings = |savings: &str| {
        let group = |id: &str| serde_json::json!({"accounts":[{"id":id,"balance":{"amount":"0.51","currency":"EUR"}}]});
        body(serde_json::json!({"data":{"equipment":{
            "banking":{"current":group("checking"),"savings":group(savings),"external":group("elsewhere")},
            "financialPortfolio":{
                "mortgages":group("loan"), "ordinarySecurities":group("securities"),
                "cash":group("cash"), "lifeInsurance":group("life"), "external":group("other"),
                "shareSavingsPlan":group("shares"), "retirementSavingsPlan":group("retirement")
            }
        }}}).to_string())
    };
    let mut responses = replies().into_iter().take(FIRST_ACCOUNT).chain([
        holdings("savings"),
        body(format!("[{ROW}]")),
        body(format!("[{PENDING}]")),
        body(r#"{"enabled":false}"#),
        holdings("different"),
    ]);
    let mut paths = Vec::new();
    let mut bank = Fortuneo(|request: RequestBuilder| {
        let request = request.build().unwrap();
        paths.push(request.url().path().to_owned());
        if request.url().path().ends_with("/graphql") {
            let query = std::str::from_utf8(request.body().unwrap().as_bytes().unwrap()).unwrap();
            assert!(query.contains("savings") && query.contains("remainingCapital"));
            assert!(!query.contains("accountNumber"));
        }
        Ok(responses.next().expect("unexpected request"))
    });
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let reading = connection.refresh().unwrap();
    assert_eq!(reading.accounts().count(), 10);
    assert_eq!(reading.account.transactions[0].label, "Market");
    assert!(reading.others[0].product == Product::Savings);
    assert_eq!(reading.others[0].transactions[0].label, "Order");
    assert!(
        reading.others[1..]
            .iter()
            .all(|a| a.scope == HistoryScope::BalanceOnly && a.transactions.is_empty())
    );
    assert!(matches!(
        connection.refresh(),
        Err(ReadError::AccountChanged)
    ));
    assert_eq!(connection.cached().unwrap().others[0].reference, "savings");
    drop(connection);
    assert!(paths[FIRST_HISTORY].ends_with("/checking/transactions"));
    assert!(paths[FIRST_HISTORY + 1].ends_with("/savings/transactions"));
    assert!(responses.next().is_none());
}

#[test]
fn multiple_current_accounts_stay_ordered_and_a_partial_refresh_never_mixes_balances() {
    let second = ACCOUNT.replace("item-3", "item-1");
    let mut responses = replies().into_iter().take(FIRST_ACCOUNT).chain([
        equipment(&format!("{ACCOUNT},{second}")),
        body("[]"),
        body(format!("[{ROW}]")),
        body(r#"{"enabled":false}"#),
        equipment(&format!("{second},{ACCOUNT}")),
        body("[]"),
        body("[]"),
        body(r#"{"enabled":false}"#),
        equipment(&format!("{second},{second}")),
        body(r#"{"enabled":false}"#),
        equipment(""),
        body(r#"{"enabled":false}"#),
        equipment(&format!("{second},{ACCOUNT}").replace("-12.40", "999")),
        body("[]"),
        status(503),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(responses.next().unwrap()));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    assert_eq!(connection.refresh().unwrap().account.reference, "item-1");
    let previous = connection.refresh().unwrap().received_at;
    for _ in 0..3 {
        assert!(matches!(
            connection.refresh(),
            Err(ReadError::Unavailable(_))
        ));
        let cached = connection.cached().unwrap();
        assert_eq!(cached.received_at, previous);
        assert!(
            cached
                .accounts()
                .all(|account| account.balance_minor == -1240)
        );
    }
}

#[test]
fn application_history_follows_cursors_beyond_the_probe_limit() {
    let mut responses = replies()
        .into_iter()
        .take(FORMAT)
        .chain([body(r#"{"enabled":true}"#), equipment(ACCOUNT)])
        .chain((1..=17).map(|n| body(format!(r#"{{"transactions":[{ROW}],"nextCursor":{n}}}"#))))
        .chain([body(format!(r#"{{"transactions":[{PENDING}]}}"#))]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(responses.next().unwrap()));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let rows = &connection.refresh().unwrap().account.transactions;
    assert_eq!(rows.len(), 18);
    assert_eq!(rows[17].label, "Order");
}

const PRODUCTS: &str = r#"[{"id":"ref/A","label":"First","provider":"local","targetProductLimits":[
 {"id":"ref-1","label":"Joint","bankLabel":"","provider":"local"},
 {"id":"ref+2","label":"Ada","bankLabel":"Demo bank","provider":"partner"}
]}]"#;
const LIMITS: &str = r#"[{"id":"ref/A","provider":"local","targetProductLimits":[
 {"id":"ref+2","provider":"partner","limits":[
 {"type":"UNITARY","minAmount":{"value":"0.01"},"maxAmount":{"value":900.25,"currency":"EUR"}},
 {"type":"FAST_UNITARY","maxAmount":{"value":0,"origin":"BENEFICIARY_NOT_ACTIVE"}},
 {"type":"SCHEDULED","maxAmount":{"value":200}},
 {"type":"UNKNOWN"}]}
]}]"#;

#[test]
fn transfer_reads_are_explicit_pair_bound_and_never_serialize_references() {
    use crate::engine::ServiceQuery::*;
    let mut responses = replies()
        .into_iter()
        .take(FIRST_HISTORY + 1)
        .chain([
            body(PRODUCTS),
            body(LIMITS),
            body(LIMITS.replace("ref+2", "other")),
            body(PRODUCTS),
            status(503),
            status(401),
        ])
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (index, reply) = responses.next().unwrap();
        if index > FIRST_HISTORY {
            let req = builder.build().unwrap();
            assert_eq!(req.method(), reqwest::Method::GET);
            assert_eq!(
                req.url().path(),
                "/payment-request/v1/payment-requests/products"
            );
            assert!(req.body().is_none());
            assert_eq!(req.headers()["apikey"], "fixture");
            let args = req.url().query_pairs().collect::<BTreeMap<_, _>>();
            if args["limits"] == "true" {
                assert_eq!(args["src-product-id"], "ref/A");
                assert_eq!(args["tgt-product-id"], "ref+2");
                assert_eq!(args["src-provider"], "local");
                assert_eq!(args["tgt-provider"], "partner");
            } else {
                assert_eq!(args.len(), 1);
            }
        }
        Ok(reply)
    });
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let time = connection.refresh().unwrap().received_at;
    let check = |version| Limits {
        version,
        source: 0,
        target: 1,
    };
    let read = |v| serde_json::to_value(v).unwrap();
    let directory = read(connection.service_info(Directory).unwrap());
    assert_eq!(
        directory["directory"]["sources"][0]["recipients"][1]["bank"],
        "Demo bank"
    );
    assert!(!directory.to_string().contains("ref"));
    assert!(!directory.to_string().contains("provider"));
    assert!(connection.service_info(check(0)).is_err());
    let data = read(connection.service_info(check(1)).unwrap());
    assert_eq!(data["limits"][0]["minimum"], 1);
    assert_eq!(data["limits"][0]["maximum"], 90025);
    assert_eq!(data["limits"][1]["inactive"], true);
    assert_eq!(data["limits"][2]["kind"], "scheduled");
    assert_eq!(data["limits"].as_array().unwrap().len(), 3);
    assert!(connection.service_info(check(1)).is_err());
    assert!(connection.service_info(check(1)).is_err());
    assert_eq!(
        read(connection.service_info(Directory).unwrap())["directory"]["version"],
        2
    );
    assert!(matches!(
        connection.service_info(check(2)),
        Err(ReadError::Unavailable(_))
    ));
    assert!(matches!(
        connection.service_info(Directory),
        Err(ReadError::SignInRequired)
    ));
    assert!(connection.service_info(Directory).is_err());
    assert_eq!(connection.cached().unwrap().received_at, time);
    drop(connection);
    assert!(responses.next().is_none());
}

#[test]
fn malformed_products_and_limits_never_become_usable_options() {
    use crate::engine::ServiceQuery::*;
    let mut responses = replies().into_iter().take(FORMAT).chain([
        body(PRODUCTS.replace("First", " ")),
        body(
            PRODUCTS
                .replace("ref+2", "ref-1")
                .replace("partner", "local"),
        ),
        body(PRODUCTS.replace("Ada", "A\\u202eda")),
        body(format!("[{0},{0}]", &PRODUCTS[1..PRODUCTS.len() - 1])),
        body(PRODUCTS),
        body("[]"),
        body("[{}]"),
        body(LIMITS.replace("EUR", "GBP")),
        body(LIMITS.replace("900.25", "-10")),
        body(LIMITS.replace("900.25", "true")),
        body(LIMITS.replace("FAST_UNITARY", "UNITARY")),
        body(LIMITS.replace("900.25", "5.002")),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(responses.next().unwrap()));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    assert!(matches!(
        connection.service_info(Directory),
        Err(ReadError::Unavailable(_))
    ));
    for version in 2..=4 {
        let data = serde_json::to_value(connection.service_info(Directory).unwrap()).unwrap();
        assert_eq!(data["directory"]["partial"], true);
        let recipients = &data["directory"]["sources"][0]["recipients"];
        if version == 3 {
            assert_eq!(recipients.as_array().unwrap().len(), 1);
            assert_eq!(recipients[0]["label"], "Joint");
        } else {
            assert_eq!(recipients[0]["can_check_limits"], false);
            assert!(
                connection
                    .service_info(Limits {
                        version,
                        source: 0,
                        target: 0
                    })
                    .is_err()
            );
        }
    }
    assert!(connection.service_info(Directory).is_ok());
    for _ in 0..7 {
        assert!(matches!(
            connection.service_info(Limits {
                version: 5,
                source: 0,
                target: 1
            }),
            Err(ReadError::Unavailable(_))
        ));
    }
    drop(connection);
    assert!(responses.next().is_none());
}

#[test]
fn card_lookup_uses_only_a_current_live_account() {
    use crate::engine::{ServiceInfo, ServiceQuery::CardStatus};
    let mut responses = replies()
        .into_iter()
        .take(FIRST_HISTORY + 1)
        .chain([
            body(r#"{"data":{"accountAdditionalInfos":{"hasActiveCard":false}}}"#),
            body("{}"),
        ])
        .enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (index, reply) = responses.next().unwrap();
        if index > FIRST_HISTORY {
            let req = builder.build().unwrap();
            assert_eq!(req.url().path(), "/account-items-bff/graphql");
            let value: Value =
                serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
            assert_eq!(value["operationName"], "hasActiveCard");
            assert_eq!(value["variables"]["accountId"], "item-3");
            assert!(value["query"].as_str().unwrap().starts_with("query "));
        }
        Ok(reply)
    });
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    assert!(connection.service_info(CardStatus { account: 0 }).is_err());
    connection.refresh().unwrap();
    assert!(connection.service_info(CardStatus { account: 1 }).is_err());
    assert!(matches!(
        connection.service_info(CardStatus { account: 0 }),
        Ok(ServiceInfo::ActiveCard(false))
    ));
    assert!(matches!(
        connection.service_info(CardStatus { account: 0 }),
        Err(ReadError::Unavailable(_))
    ));
}

#[test]
fn beneficiary_names_survive_missing_metadata_and_siblings() {
    use crate::engine::ServiceQuery::*;
    let mut responses = replies().into_iter().take(FORMAT).chain([
        body(r#"[null,{"label":"Savings","targetProductLimits":null},{"label":"Bad","targetProductLimits":{}},{"label":"Main","id":123,"provider":"local","targetProductLimits":[{},{"label":"Alex","bankLabel":"  "},{"label":"Other","id":1,"provider":"local"}]}]"#),
        body(r#"[{"id":123,"provider":"local","targetProductLimits":[{"id":1,"provider":"local","limits":[]}]}]"#),
        body("{}"),
        body("[]"),
    ]);
    let mut bank = Fortuneo(|_: RequestBuilder| Ok(responses.next().unwrap()));
    let mut connection = bank.connect(&mut synthetic_answer).unwrap();
    let data = serde_json::to_value(connection.service_info(Directory).unwrap()).unwrap();
    let rows = &data["directory"]["sources"];
    assert_eq!(data["directory"]["partial"], true);
    assert_eq!(rows[0]["recipients"], serde_json::json!([]));
    let recipients = &rows[1]["recipients"];
    assert_eq!(recipients[0]["label"], "Alex");
    assert!(recipients[0]["bank"].is_null());
    assert_eq!(recipients[0]["can_check_limits"], false);
    assert_eq!(recipients[1]["can_check_limits"], true);
    let query = |target| Limits {
        version: 1,
        source: 1,
        target,
    };
    assert!(connection.service_info(query(0)).is_err());
    assert!(connection.service_info(query(1)).is_ok());
    assert!(connection.service_info(Directory).is_err());
    assert!(connection.service_info(query(1)).is_err());
    let data = serde_json::to_value(connection.service_info(Directory).unwrap()).unwrap();
    assert_eq!(data["directory"]["partial"], false);
}

#[test]
fn service_reports_are_minimal_get_only_and_not_persisted() {
    use crate::engine::ServiceQuery::*;
    let cards = r#"[{"contractId":"local/key","id":"other"},{"contractId":"local/key"}]"#;
    let mut responses=replies().into_iter().take(FIRST_HISTORY+1).chain([
        body(r#"[{"description":{"name":"Copper","network":"Bank","paymentMode":"DEFERRED"},"services":[{"paymentServiceId":"Online","state":"ON"}],"cardNumber":"synthetic0912","associatedUsers":[{"label":"private"}]}]"#),
        body(r#"[{"type":"Balance","media":[{"type":"SMS"}],"status":"Enabled","threshold":{"value":"12.34","ccy":"EUR"}}]"#),
        body(r#"[{"visible":true,"restricted":false,"label":{"label":"Savings"},"maskedIban":"synthetic0021","maskedAccountNumber":"synthetic2356","currency":"EUR"},{"visible":true,"restricted":true}]"#),
        body(r#"{"date":"2026-01-03","amount":{"value":-4.1,"currency":"EUR"},"familyBreakdown":[{"family":"Pending","amount":{"value":-5,"currency":"EUR"}}]}"#),
        body(cards),body(r#"{"activeCardsList":[{"maskedPan":"synthetic7744","availableAmount":{"value":7,"currency":"EUR"},"maxAmount":{"value":10,"currency":"EUR"},"expiryDate":"2027-01-01","lastTransactionMerchant":{"name":"Cafe"}}]}"#),
        body(cards),body(r#"[{"merchant":{"name":"Cafe"},"card":{"maskedPan":"synthetic7744"},"transaction":{"date":"2026-01-02","amount":{"value":3,"currency":"EUR"}}}]"#),
        body(r#"[{"label":"Main","id":"src","provider":"test","targetProductLimits":[{"type":"router","provider":"test"},{"label":"River","active":false,"id":"dest","provider":"test","maskedIban":"synthetic5667"}]}]"#),
        body(r#"{"amount":{"currency":"USD","value":2}}"#),
        body(r#"[{"contractId":".."}]"#),
        body("[]"),
        body("[]"),
    ]).enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (i, reply) = responses.next().unwrap();
        if i > FIRST_HISTORY {
            let req = builder.build().unwrap();
            assert_eq!(req.method(), reqwest::Method::GET);
            assert!(req.body().is_none());
            if req.url().host_str() == Some("mabanque.fortuneo.fr") {
                assert!(req.headers().get("apikey").is_none());
                assert!(
                    req.url()
                        .path()
                        .starts_with("/carte-virtuelle/api/virtual-card-api/v1/cards")
                );
                if req.url().path().contains("/virtual-cards") {
                    assert!(req.url().path().contains("/local%2Fkey/"));
                }
            } else {
                assert_eq!(req.headers()["apikey"], "fixture");
            }
        }
        Ok(reply)
    });
    let mut conn = bank.connect(&mut synthetic_answer).unwrap();
    assert!(conn.service_info(Forecast { account: 0 }).is_err());
    let time = conn.refresh().unwrap().received_at;
    for (query, expected) in [
        (Cards, "0912"),
        (Alerts, "1234"),
        (AccountDetails, "0021"),
        (Forecast { account: 0 }, "-410"),
        (VirtualCards, "700"),
        (VirtualActivity, "Cafe"),
    ] {
        let text = serde_json::to_string(&conn.service_info(query).unwrap()).unwrap();
        assert!(text.contains(expected));
        for forbidden in [
            "synthetic",
            "private",
            "local/key",
            "contractId",
            "cardNumber",
        ] {
            assert!(!text.contains(forbidden));
        }
    }
    let data = serde_json::to_value(conn.service_info(Directory).unwrap()).unwrap();
    assert_eq!(data["directory"]["partial"], false);
    let recipient = &data["directory"]["sources"][0]["recipients"][0];
    assert_eq!(recipient["active"], false);
    assert_eq!(recipient["ending"], "5667");
    assert!(conn.service_info(Forecast { account: 0 }).is_err());
    assert!(conn.service_info(VirtualCards).is_err());
    assert!(conn.service_info(VirtualCards).is_ok());
    assert!(conn.service_info(Cards).is_ok());
    assert_eq!(conn.cached().unwrap().received_at, time);
    drop(conn);
    assert!(responses.next().is_none());
}

#[test]
fn inbox_and_requests_read_summaries_only() {
    use crate::engine::ServiceQuery::*;
    let mut replies=replies().into_iter().take(FORMAT).chain([
        body(r#"{"data":{"cockpit":{"messages":{"list":{"content":[{"subject":"Hello","isRead":false,"startDate":"2026-01-03","id":"hidden"}]}}}}}"#),
        body(r#"{"data":{"cockpit":{"requests":[{"description":"Change","status_label":"Open","created":"2026-01-04"}]}}}"#),
        body(r#"{"errors":[{}]}"#)
    ]).enumerate();
    let mut bank = Fortuneo(|builder: RequestBuilder| {
        let (index, reply) = replies.next().unwrap();
        if index >= FORMAT {
            let req = builder.build().unwrap();
            assert_eq!(req.url().path(), "/cockpit-bff/graphql");
            let body: Value =
                serde_json::from_slice(req.body().unwrap().as_bytes().unwrap()).unwrap();
            assert!(body["query"].as_str().unwrap().starts_with("query "));
        }
        Ok(reply)
    });
    let mut conn = bank.connect(&mut synthetic_answer).unwrap();
    for (q, expected) in [(Messages, "Unread"), (Requests, "Open")] {
        let text = serde_json::to_string(&conn.service_info(q).unwrap()).unwrap();
        assert!(text.contains(expected));
        assert!(!text.contains("hidden"));
    }
    assert!(conn.service_info(Messages).is_err());
}

mod workflows;

mod operations;

#[test]
fn web_duration_is_an_optional_hint_from_configuration() {
    for (duration, expected) in [(27, Some(27)), (0, None), (-1, None), (1441, None)] {
        let mut responses = replies();
        let mut env: Value = serde_json::from_str(ENV).unwrap();
        env["sessionDuration"] = duration.into();
        env["durationBeforeKeepalive"] = 12.into();
        responses[0] = body(env.to_string());
        let mut replies = responses.into_iter();
        let mut bank = Fortuneo(|_| Ok(replies.next().unwrap()));
        let mut connection = bank.connect(&mut synthetic_answer).unwrap();
        assert_eq!(connection.session_minutes(), expected);
        connection.refresh().unwrap();
        assert_eq!(connection.session_minutes(), expected);
    }
}

#[test]
fn web_reports_bind_masked_sources_and_preserve_distinct_balance_types() {
    use crate::engine::ServiceQuery::*;
    let accounts = r#"[{"visible":true,"restricted":false,"label":{"label":"Savings"},"usage":"INDIVIDUAL","holderLink":"private","pendingForFirstCredit":true,"balances":[{"name":"Solde","status":"CLBD","amount":{"currency":"EUR","value":"-12.40"}},{"name":"Available","amount":{"currency":"EUR","value":0}},{"name":"Foreign","amount":{"currency":"USD","value":90}},{"amount":{"currency":"EUR","value":42}}]},{"visible":false,"restricted":false,"label":{"label":"private"}}]"#;
    let sources = r#"[{"contractId":"first","cardNumber":"private1122"},{"contractId":"second","cardNumber":"private3344"}]"#;
    let active = r#"{"activeCardsList":[{"maskedPan":"private7777","creationDate":"2026-03-01","availableAmount":{"value":8,"currency":"EUR"},"maxAmount":{"value":10,"currency":"EUR"}}]}"#;
    let purchase = r#"[{"merchant":{"name":"Store"},"card":{"maskedPan":"private0000","expirationDate":"2027-01-01","maxAvailableAmount":{"currency":"EUR","value":10}},"transaction":{"amount":{"currency":"EUR","value":2}}}]"#;
    let mut replies = replies().into_iter().take(FIRST_HISTORY + 1).chain([
        body(accounts),
        body(sources),
        body(active),
        body(active),
        body(sources),
        body(purchase),
        body(purchase.replacen("EUR", "GBP", 1)),
        body(sources.replace("second", "first")),
        body(active),
    ]);
    let mut bank = Fortuneo(|_| Ok(replies.next().unwrap()));
    let mut conn = bank.connect(&mut synthetic_answer).unwrap();
    let time = conn.refresh().unwrap().received_at;
    let mut report = |query| {
        let data = serde_json::to_value(conn.service_info(query).unwrap()).unwrap();
        assert!(!data.to_string().contains("private"));
        data["report"].clone()
    };
    let accounts = report(AccountDetails);
    assert_eq!(accounts.as_array().unwrap().len(), 1);
    assert_eq!(
        accounts[0]["amounts"],
        serde_json::json!([["Solde · CLBD", -1240], ["Available", 0]])
    );
    assert!(accounts.to_string().contains("Pending"));
    assert!(accounts.to_string().contains("Unavailable"));
    let cards = report(VirtualCards);
    assert!(cards[0].to_string().contains("2026-03-01"));
    assert!(cards[0].to_string().contains("•••• 1122"));
    assert!(cards[1].to_string().contains("•••• 3344"));
    let purchases = report(VirtualActivity);
    assert!(purchases[0].to_string().contains("2027-01-01"));
    assert!(purchases[0].to_string().contains("•••• 1122"));
    assert_eq!(
        purchases[0]["amounts"][1],
        serde_json::json!(["Initial limit", 1000])
    );
    assert!(purchases[1].to_string().contains("Unavailable"));
    assert!(!report(VirtualCards).to_string().contains("Source card"));
    assert_eq!(conn.cached().unwrap().received_at, time);
}
