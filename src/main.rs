#![forbid(unsafe_code)]

use std::process::ExitCode;

const HELP: &str = "Usage: ./probe --live fortuneo [--verify-balance]
Direct Fortuneo sign-in is unavailable. No bank connection will be made.";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        [mode, bank, flags @ ..]
            if mode == "--live"
                && bank == "fortuneo"
                && (flags.is_empty() || matches!(flags, [flag] if flag == "--verify-balance")) =>
        {
            eprintln!(
                "Direct Fortuneo sign-in is unavailable. No connection made or balance checked."
            );
            ExitCode::FAILURE
        }
        _ => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
    }
}
