#![forbid(unsafe_code)]

mod fortuneo;

use console::Term;
use hoardling::Failure;
use reqwest::blocking::{RequestBuilder, Response};
use std::{
    io::{self, IsTerminal},
    process::ExitCode,
};
use zeroize::Zeroizing;

const HELP: &str = "Usage: ./probe --live fortuneo [--verify-balance]
Attempt one private, direct sign-in and compare two current account reads.
No browser. If offered, confirm one sign-in SMS and enter its code privately. No retries.";
const TERMINAL: &str = "Use a private interactive terminal. No connection made.";

fn hidden(label: &str) -> Result<Zeroizing<String>, Failure> {
    let terminal = Term::stderr();
    terminal
        .write_str(label)
        .map_err(|_| "Cannot write to terminal.")?;
    input(terminal.read_secure_line())
}

fn input(line: io::Result<String>) -> Result<Zeroizing<String>, Failure> {
    let value = Zeroizing::new(line.map_err(|_| "Cannot read private input.")?);
    if value.is_empty() {
        return Err("Cancelled.");
    }
    Ok(value)
}

fn send(request: RequestBuilder) -> Result<Response, Failure> {
    request
        .send()
        .map_err(|_| "HTTPS request failed. Check connectivity and TLS. No automatic retry.")
}

fn live(
    verify: bool,
    interactive: bool,
    prompt: impl FnMut(&str) -> Result<Zeroizing<String>, Failure>,
    transport: impl FnMut(RequestBuilder) -> Result<Response, Failure>,
) -> Result<(), Failure> {
    if !interactive {
        return Err(TERMINAL);
    }
    eprintln!(
        "Hoardling / Fortuneo / single read-only session. Press Enter on an empty field to cancel."
    );
    let count = fortuneo::run(verify, prompt, transport)?;
    eprintln!(
        "Both reads agree on the account, balance and {count} returned rows. Pending activity may be included."
    );
    Ok(())
}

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
            match live(
                !flags.is_empty(),
                io::stdin().is_terminal() && io::stderr().is_terminal(),
                hidden,
                send,
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(reason) => {
                    eprintln!("{reason}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
    }
}
