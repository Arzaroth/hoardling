use super::*;
use hoardling::{
    engine::Connection,
    provider::{Ask, Info, Options},
};
use serde_json::{Value, json};
use std::{ffi::CStr, ptr};

struct Synthetic;

impl Provider for Synthetic {
    fn info(&self) -> &'static Info {
        unreachable!()
    }

    fn connect(&mut self, ask: &mut Ask<'_>) -> Result<Connection<'_>, Failure> {
        for field in [
            Field::CustomerId,
            Field::Password,
            Field::ConfirmSms,
            Field::SmsCode,
        ] {
            let value = ask(field.question())?;
            assert_eq!(value.as_str(), "invented-é");
        }
        Ok(Connection::new("synthetic", |_| {
            Err(hoardling::engine::ReadError::SignInRequired)
        }))
    }

    fn probe(&mut self, _: Options, _: &mut Ask<'_>) -> Result<usize, Failure> {
        unreachable!()
    }
}

fn reply(id: u64, refresh: bool) -> Value {
    let ptr = hoardling_next(id, refresh);
    unsafe {
        let value = serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()).unwrap();
        crate::hoardling_free(ptr);
        value
    }
}

fn answer(id: u64) -> bool {
    let data = "invented-é".as_bytes();
    unsafe { hoardling_answer(id, data.as_ptr(), data.len()) }
}

#[test]
fn only_the_current_foreground_attempt_accepts_an_answer() {
    let previous = start(|_| Box::new(Synthetic));
    assert_eq!(reply(previous, false), json!({"prompt": "customer"}));
    let id = start(|_| Box::new(Synthetic));
    hoardling_close(previous);
    assert!(!answer(previous));
    assert!(!answer(id));
    assert_eq!(reply(previous, false)["error"]["kind"], "stopped");
    assert_eq!(reply(id, true)["error"]["kind"], "stopped");
    for name in ["customer", "password", "confirm", "code"] {
        assert_eq!(reply(id, false), json!({"prompt":name}));
        assert!(!unsafe { hoardling_answer(id, ptr::null(), 0) });
        assert!(!unsafe { hoardling_answer(id, [255].as_ptr(), 1) });
        assert!(answer(id));
        assert!(!answer(id));
    }
    assert_eq!(reply(id, false), "done");
    hoardling_pause(id, true);
    hoardling_pause(previous, false);
    assert_eq!(reply(id, true)["error"]["kind"], "unavailable");
    for ptr in [
        hoardling_transfer_sources(id),
        hoardling_transfer_limits(id, 1, 0, 0),
        hoardling_card_status(id, 0),
    ] {
        unsafe {
            let value: Value = serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()).unwrap();
            crate::hoardling_free(ptr);
            assert_eq!(value["error"]["kind"], "unavailable");
        }
    }
    for kind in 0..=8 {
        unsafe {
            crate::hoardling_free(hoardling_report(id, kind, 0));
        }
    }
    hoardling_pause(id, false);
    for input in [b"{}".as_slice(), br#"{"op":"open","page":"inbox"}"#] {
        unsafe {
            let reply = hoardling_action(id, input.as_ptr(), input.len());
            let data: Value = serde_json::from_slice(CStr::from_ptr(reply).to_bytes()).unwrap();
            crate::hoardling_free(reply);
            assert!(data.get("error").is_some());
        }
    }
    unsafe {
        let ptr = hoardling_transfer_sources(id);
        let value: Value = serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()).unwrap();
        crate::hoardling_free(ptr);
        assert_eq!(value["error"]["message"], "Transfer accounts unavailable.");
    }
    assert_eq!(reply(id, true)["error"]["kind"], "sign_in_required");
    hoardling_close(id);
    assert!(!answer(id));

    let cancelled = start(|_| Box::new(fortuneo::cancellable(|| true)));
    assert_eq!(
        reply(cancelled, false)["error"]["message"],
        "Sign-in or refresh cancelled."
    );
    hoardling_close(cancelled);
}
