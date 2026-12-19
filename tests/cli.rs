use std::process::Command;

#[test]
fn explicit_live_requests_report_unavailable() {
    for (args, code, message) in [
        ("--help", 0, "Usage"),
        ("--live other", 2, "Usage"),
        (
            "--live fortuneo",
            1,
            "Direct Fortuneo sign-in is unavailable",
        ),
        (
            "--live fortuneo --verify-balance",
            1,
            "Direct Fortuneo sign-in is unavailable",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_hoardling"))
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        let text = if code == 0 { out.stdout } else { out.stderr };
        assert!(String::from_utf8_lossy(&text).contains(message));
    }
}
