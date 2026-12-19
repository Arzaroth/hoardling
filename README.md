# Hoardling

<img src="icon.svg" width="220" alt="A sleeping dragon guarding its coins">

A standalone Rust experiment for a Fortuneo current account. Can we recognize
the same balance and payments twice in a user-operated browser session?
Hoardling runs locally on Linux with no aggregator or Hoardling server.

**Status** · Tested against synthetic pages only. Fortuneo sign-in, the live
page layout, background refresh and phone support remain unverified. Keep
the project private. Licensing is undecided.

## Run

An existing checkout with the Rust build ready can use the same command.

```sh
./probe --live fortuneo --verify-balance
```

Hoardling opens [Fortuneo’s customer site](https://mabanque.fortuneo.fr/mon-espace)
inside an ephemeral WebKitGTK window. The application hosts the browser, so
you must trust the [Rust code](src/main.rs), WebKit and the machine with the
session. Only proceed on a private desktop if your bank permits this use.
The bank page retains its normal capabilities. Approve only a sign-in you
initiated. Stop if anything unexpected appears.

1. Sign in on the bank page. **There are no terminal credential prompts.**
2. Open one current account and its history. Check the balance independently.
3. Enter the expected amount in the masked toolbar field, for example
   `1234,56`. Omit `--verify-balance` at launch to skip this step.
4. Choose **Read account**. The first accepted read reopens the customer site.
5. Select the same account and dates. Choose **Compare account** and close
   the window when done.

Exit code 0 means both recognized snapshots matched. Code 1 means the run
ended without agreement. Code 2 means invalid arguments. A match cannot
establish freshness, completeness or access outside the browser.

If a page fails, keep the page, credentials, codes, screenshots and logs
private. Only the stage and Hoardling status text are useful for diagnosis.
See [how the comparison works](brain/features/session.md).

## Build

Install Rust through rustup, a C toolchain, pkg-config, GTK 3 and WebKitGTK
4.1 development files (WebKit 2.40 or newer). On Arch the library packages
are `gtk3` and `webkit2gtk-4.1`. On Ubuntu use `libgtk-3-dev` and
`libwebkit2gtk-4.1-dev`. From the project root run

```sh
./mise-tasks/setup
./probe --help
```

Setup fetches locked Cargo dependencies and builds the binary. The launcher
uses Cargo offline. You can also run `target/debug/hoardling` directly.
The probe has no Python or Woob dependency.

## Development

Repository checks use mise and Python. Browser tests also need Xvfb, xauth
and cargo-llvm-cov. Only synthetic pages are used in automated tests.

```sh
mise trust
mise install
mise run setup
cargo install cargo-llvm-cov --version 0.9.1 --locked
mise run check
.repo/test
mise run audit
```

The coverage floor is 98% of application lines. Run the audit on clean,
committed history. For just the portable parser and comparison tests use
`cargo test --locked --no-default-features --test account`.

[Roadmap](ROADMAP.md) · [Technical index](brain/BRAIN.md) · [Open items](TODO.md)
