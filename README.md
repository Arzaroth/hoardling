# Hoardling

<img src="icon.svg" width="220" alt="A sleeping dragon guarding its coins">

A standalone Rust experiment for direct, browser-free access to a Fortuneo
current account. No Woob, intermediary or hosted backend.

**Live access is unavailable.** A personal sign-in method has yet to be
verified. Both forms of `./probe --live fortuneo` (with or without
`--verify-balance`) exit with status 1. Neither opens a browser, prompts for
credentials, contacts the bank or checks a balance.

The Rust library compares synthetic account snapshots locally. Tests cover
exact cents, matching account references, changes in the balance or history,
and duplicate purchases. These tests establish no live access.

## Development

Use rustup and a C linker. Repository checks also use mise and Python.
Setup fetches locked Cargo dependencies. The launcher and tests run offline.

```sh
mise trust
mise install
mise run setup
./probe --help
cargo install cargo-llvm-cov --version 0.9.1 --locked
mise run check
.repo/test
mise run audit
```

The coverage floor is 98% of application lines. Run the audit on clean,
committed history. Keep the project private. Licensing is undecided.

[Roadmap](ROADMAP.md) · [Technical index](brain/BRAIN.md) · [Open items](TODO.md)
