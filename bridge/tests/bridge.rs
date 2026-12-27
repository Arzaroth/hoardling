use hoardling_bridge::hoardling_free;
use serde_json::Value;
use std::ffi::CStr;

#[test]
fn free_accepts_null() {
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
