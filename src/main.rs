#![forbid(unsafe_code)]

mod fortuneo;
#[cfg(test)]
mod provider_tests;

use console::Term;
use hoardling::{
    Failure,
    provider::{Ask, Options, Provider, Question},
};
use std::{
    ffi::OsString,
    io::{self, IsTerminal},
    process::ExitCode,
};
use zeroize::Zeroizing;

const TERMINAL: &str = "Use a private interactive terminal. No connection made.";

fn prompt(question: Question) -> Result<Zeroizing<String>, Failure> {
    let label = match question {
        Question::Visible(label) | Question::Hidden(label) => label,
    };
    let terminal = Term::stderr();
    terminal
        .write_str(label)
        .map_err(|_| "Cannot write to terminal.")?;
    if matches!(question, Question::Visible(_)) {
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

fn live(
    options: Options,
    interactive: bool,
    ask: &mut Ask<'_>,
    provider: &mut dyn Provider,
) -> Result<(), Failure> {
    if !interactive {
        return Err(TERMINAL);
    }
    let info = provider.info();
    if options.reuse_session && info.forget.is_none() {
        return Err("This provider does not support local sessions.");
    }
    eprintln!(
        "Hoardling / {} / single read-only session. Press Enter on an empty field to cancel.",
        info.name
    );
    let count = provider.probe(options, ask)?;
    eprintln!(
        "Both reads agree on the account, balance and {count} returned rows. Pending activity may be included."
    );
    Ok(())
}

fn help(providers: &[&mut dyn Provider]) -> String {
    let mut usage = String::from(
        "Usage: ./probe --live <provider> [--session] [--verify-balance]\n       ./probe --forget-session [provider]\nCompare two read-only snapshots. No automatic retries.\n",
    );
    for provider in providers {
        let info = provider.info();
        usage.push_str(&format!("\n  {}  {}\n", info.id, info.help));
    }
    usage
}

fn execute(
    args: &[OsString],
    providers: &mut [&mut dyn Provider],
    interactive: bool,
    ask: &mut Ask<'_>,
) -> ExitCode {
    let result = match args {
        [flag] if flag == "-h" || flag == "--help" => {
            print!("{}", help(providers));
            return ExitCode::SUCCESS;
        }
        [flag, selector @ ..] if flag == "--forget-session" && selector.len() <= 1 => {
            let mut candidates = providers
                .iter()
                .map(|p| p.info())
                .filter(|p| selector.first().is_none_or(|id| id == p.id))
                .filter_map(|info| info.forget.map(|forget| (info.name, forget)));
            let Some((name, forget)) = candidates.next() else {
                eprint!("{}", help(providers));
                return ExitCode::from(2);
            };
            if candidates.next().is_some() {
                eprintln!("Specify which provider's session to clear.");
                return ExitCode::from(2);
            }
            forget().map(|()| {
                eprintln!("Local {name} session cleared. No bank request made.");
            })
        }
        [mode, bank, flags @ ..]
            if mode == "--live"
                && flags.len() <= 2
                && flags
                    .iter()
                    .all(|f| f == "--verify-balance" || f == "--session")
                && !matches!(flags, [a,b] if a == b) =>
        {
            let Some(provider) = providers.iter_mut().find(|p| bank == p.info().id) else {
                eprint!("{}", help(providers));
                return ExitCode::from(2);
            };
            let options = Options {
                verify_balance: flags.iter().any(|f| f == "--verify-balance"),
                reuse_session: flags.iter().any(|f| f == "--session"),
            };
            live(options, interactive, ask, *provider)
        }
        _ => {
            eprint!("{}", help(providers));
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    execute(
        &std::env::args_os().skip(1).collect::<Vec<_>>(),
        &mut [&mut fortuneo::provider()],
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        &mut prompt,
    )
}
