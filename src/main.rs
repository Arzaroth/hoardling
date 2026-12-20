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

const HELP: &str = "Usage: ./probe --live fortuneo [--session] [--verify-balance]
       ./probe --forget-session
--session reuses a Linux keyring session for at most five minutes from sign-in.
--forget-session clears only the local copy.
Attempt one private, direct sign-in and compare two current account reads.
Customer ID and SMS code are visible while typing. Password and balance stay hidden.
No browser. Confirm at most one sign-in SMS. No retries.";
const TERMINAL: &str = "Use a private interactive terminal. No connection made.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    CustomerId,
    Password,
    ConfirmSms,
    SmsCode,
    Balance,
}

fn prompt(field: Field) -> Result<Zeroizing<String>, Failure> {
    let label = match field {
        Field::CustomerId => "Fortuneo customer ID (visible): ",
        Field::Password => "Fortuneo password (hidden): ",
        Field::ConfirmSms => "Request one Fortuneo sign-in SMS? Type yes to continue (hidden): ",
        Field::SmsCode => "Sign-in SMS code (visible, Enter cancels): ",
        Field::Balance => "Expected EUR balance (hidden): ",
    };
    let terminal = Term::stderr();
    terminal
        .write_str(label)
        .map_err(|_| "Cannot write to terminal.")?;
    if matches!(field, Field::CustomerId | Field::SmsCode) {
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line);
        let _ = terminal.clear_last_lines(1);
        line.truncate(line.trim_end_matches(['\r', '\n']).len());
        input(read.map(|_| line))
    } else {
        input(terminal.read_secure_line())
    }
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
    reuse: bool,
    prompt: impl FnMut(Field) -> Result<Zeroizing<String>, Failure>,
    transport: impl FnMut(RequestBuilder) -> Result<Response, Failure>,
) -> Result<(), Failure> {
    if !interactive {
        return Err(TERMINAL);
    }
    eprintln!(
        "Hoardling / Fortuneo / single read-only session. Press Enter on an empty field to cancel."
    );
    let count = if reuse {
        fortuneo::persistent(verify, prompt, transport)?
    } else {
        fortuneo::run(verify, prompt, transport)?
    };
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
        [flag] if flag == "--forget-session" => match fortuneo::forget() {
            Ok(()) => {
                eprintln!("Local Fortuneo session cleared. No bank request made.");
                ExitCode::SUCCESS
            }
            Err(reason) => {
                eprintln!("{reason}");
                ExitCode::FAILURE
            }
        },
        [mode, bank, flags @ ..]
            if mode == "--live"
                && bank == "fortuneo"
                && flags.len() <= 2
                && flags
                    .iter()
                    .all(|f| f == "--verify-balance" || f == "--session")
                && !matches!(flags, [a,b] if a == b) =>
        {
            match live(
                flags.iter().any(|f| f == "--verify-balance"),
                io::stdin().is_terminal() && io::stderr().is_terminal(),
                flags.iter().any(|f| f == "--session"),
                prompt,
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
