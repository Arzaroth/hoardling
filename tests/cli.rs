use std::process::Command;

fn cli(args: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hoardling"));
    command
        .args(args.split_whitespace())
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("BROWSER")
        .env_remove("SSLKEYLOGFILE")
        .env_remove("RUST_LOG")
        .env_remove("RUST_BACKTRACE");
    command
}

#[test]
fn live_commands_exit_without_a_display_or_input() {
    for args in [
        "--live fortuneo",
        "--live fortuneo --verify-balance",
        "--live fortuneo --session",
        "--live fortuneo --session --verify-balance",
        "--live fortuneo --verify-balance --session",
    ] {
        let out = cli(args).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert_eq!(
            out.stderr,
            b"Use a private interactive terminal. No connection made.\n"
        );
    }
}

#[test]
fn help_and_invalid_arguments_are_distinct() {
    for args in ["--help", "-h"] {
        let out = cli(args).output().unwrap();
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert!(out.stdout.starts_with(b"Usage: hoardling --live "));
    }
    for args in [
        "",
        "--live other",
        "--live fortuneo --browser",
        "--live fortuneo extra",
        "--live fortuneo --session --session",
        "--live fortuneo --verify-balance --verify-balance",
        "--live fortuneo --forget-session",
        "--forget-session --session",
    ] {
        let out = cli(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(out.stderr.starts_with(b"Usage: hoardling --live "));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn live_commands_reject_diagnostics_before_connecting() {
    for name in ["SSLKEYLOGFILE", "RUST_LOG", "RUST_BACKTRACE"] {
        let out = cli("--live fortuneo").env(name, "1").output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert_eq!(
            out.stderr,
            format!("Unset {name} before signing in. No connection made.\n").as_bytes()
        );
    }
    let out = cli("--live fortuneo")
        .env("RUST_BACKTRACE", "0")
        .output()
        .unwrap();
    assert_eq!(
        out.stderr,
        b"Use a private interactive terminal. No connection made.\n"
    );
}
