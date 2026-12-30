#![forbid(unsafe_code)]

#[cfg(test)]
mod provider_tests;
mod terminal;

use hoardling::{
    Failure, fortuneo,
    provider::{self, Ask, Options, Provider},
};
use std::{
    ffi::OsString,
    io::{self, IsTerminal},
    process::ExitCode,
};
use terminal::{live, prompt};

fn help(providers: &[&mut dyn Provider]) -> String {
    let mut usage = String::from(
        "Usage: hoardling --live <provider> [--session] [--verify-balance]\n       hoardling --forget-session [provider]\nCompare two read-only snapshots. No automatic retries.\n",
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
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(target_os = "linux")]
    if args.first().is_some_and(|arg| arg == "--live") {
        use nix::sys::resource::{Resource, setrlimit};

        if setrlimit(Resource::RLIMIT_CORE, 0, 0).is_err() {
            eprintln!("Cannot disable core dumps. No connection made.");
            return ExitCode::FAILURE;
        }
        for name in ["SSLKEYLOGFILE", "RUST_LOG", "RUST_BACKTRACE"] {
            if std::env::var_os(name).is_some_and(|value| {
                !value.is_empty() && (name != "RUST_BACKTRACE" || value != "0")
            }) {
                eprintln!("Unset {name} before signing in. No connection made.");
                return ExitCode::FAILURE;
            }
        }
    }
    execute(
        &args,
        &mut [&mut fortuneo::provider()],
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        &mut prompt,
    )
}
