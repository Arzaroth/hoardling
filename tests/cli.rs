#![cfg(feature = "desktop")]
use std::process::Command;

#[test]
fn explicit_arguments_and_display_required() {
    for (args, code, message) in [
        ("--help", 0, "Usage"),
        ("--live other", 2, "Usage"),
        ("--live fortuneo", 1, "Cannot open"),
        ("--live fortuneo --verify-balance", 1, "Cannot open"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_hoardling"))
            .env("GDK_BACKEND", "invalid")
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        let text = if code == 0 { out.stdout } else { out.stderr };
        assert!(String::from_utf8_lossy(&text).contains(message));
    }
}
