use hoardling_bridge::{handle, hoardling_call, hoardling_free};
use serde_json::{Value, json};
use std::ffi::{CStr, CString};

fn call(request: Value) -> Value {
    serde_json::from_str(&handle(&request.to_string())).unwrap()
}

fn on(op: &str, id: &str) -> Value {
    call(json!({"op": op, "id": id}))
}

#[test]
fn an_account_reads_fails_and_reconnects() {
    let accounts = call(json!({"op": "accounts"}));
    assert_eq!(accounts["accounts"][0]["id"], "demo-current");
    assert_eq!(accounts["accounts"][1]["name"], "Savings");

    let id = "demo-current";
    assert_eq!(on("refresh", id)["error"]["kind"], "sign_in_required");
    assert_eq!(on("connect", id), "done");
    let first = on("refresh", id);
    let rows = first["reading"]["transactions"].as_array().unwrap().len();

    call(json!({"op": "demo_next", "outcome": "unavailable"}));
    assert_eq!(on("refresh", id)["error"]["kind"], "unavailable");
    let second = on("refresh", id);
    assert_eq!(
        second["reading"]["transactions"].as_array().unwrap().len(),
        rows + 1
    );

    call(json!({"op": "demo_next", "outcome": "sign_in_required"}));
    for _ in 0..2 {
        assert_eq!(on("refresh", id)["error"]["kind"], "sign_in_required");
    }
    assert_eq!(on("connect", id), "done");
    assert_eq!(
        on("refresh", id)["reading"]["balance_minor"],
        first["reading"]["balance_minor"]
    );
    assert_eq!(on("disconnect", id), "done");
    assert_eq!(on("refresh", id)["error"]["kind"], "sign_in_required");
}

#[test]
fn bad_requests_are_reported() {
    assert_eq!(on("connect", "missing")["error"]["kind"], "stopped");
    assert_eq!(call(json!({"op": "pay"}))["error"]["kind"], "stopped");
}

#[test]
fn the_c_interface_round_trips_and_accepts_null() {
    let request = CString::new(r#"{"op":"accounts"}"#).unwrap();
    for (pointer, key) in [(request.as_ptr(), "accounts"), (std::ptr::null(), "error")] {
        let reply = unsafe { hoardling_call(pointer) };
        let value: Value =
            serde_json::from_slice(unsafe { CStr::from_ptr(reply) }.to_bytes()).unwrap();
        assert!(value.get(key).is_some());
        unsafe { hoardling_free(reply) };
    }
    unsafe { hoardling_free(std::ptr::null_mut()) };
}

#[test]
#[cfg(target_os = "linux")]
fn live_bridge_stops_before_network_on_the_test_host() {
    use hoardling_bridge::live::*;
    let id = hoardling_open();
    let reply = hoardling_next(id, false);
    let value: Value = serde_json::from_slice(unsafe { CStr::from_ptr(reply) }.to_bytes()).unwrap();
    unsafe { hoardling_free(reply) };
    assert_eq!(value["error"]["message"], "Sign-in or refresh cancelled.");
    hoardling_close(id);
    assert!(!unsafe { hoardling_answer(id, b"a".as_ptr(), 1) });
}
