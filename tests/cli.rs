use std::process::{Command, Output};

fn probe(args: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hoardling"))
        .args(args.split_whitespace())
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("BROWSER")
        .output()
        .unwrap()
}

#[test]
fn live_commands_exit_without_a_display_or_input() {
    for args in ["--live fortuneo", "--live fortuneo --verify-balance"] {
        let out = probe(args);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert_eq!(
            out.stderr,
            b"Direct Fortuneo sign-in is unavailable. No connection made or balance checked.\n"
        );
    }
}

#[test]
fn help_and_invalid_arguments_are_distinct() {
    for args in ["--help", "-h"] {
        let out = probe(args);
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert!(out.stdout.starts_with(b"Usage:"));
    }
    for args in [
        "",
        "--live other",
        "--live fortuneo --browser",
        "--live fortuneo extra",
    ] {
        let out = probe(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(out.stderr.starts_with(b"Usage:"));
    }
}
