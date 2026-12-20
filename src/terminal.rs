use crate::{
    Failure,
    provider::{Ask, Options, Provider, Question},
};
use console::Term;
use std::io;
use zeroize::Zeroizing;

const TERMINAL: &str = "Use a private interactive terminal. No connection made.";

pub(crate) fn prompt(question: Question) -> Result<Zeroizing<String>, Failure> {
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

pub(crate) fn input(line: io::Result<String>) -> Result<Zeroizing<String>, Failure> {
    let value = Zeroizing::new(line.map_err(|_| "Cannot read private input.")?);
    if value.is_empty() {
        return Err("Cancelled.");
    }
    Ok(value)
}

pub(crate) fn live(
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
