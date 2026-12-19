# DEC-20261219-5ee792 Compare visible Fortuneo statements

**Kind** ADR

**Status** superseded

**Who** The maintainer requested a standalone Rust Fortuneo experiment. The agent chose to compare rendered account pages.

**When** 2026-12-19

**What** Process visible current-account text in Rust, in memory. Compare the displayed account reference, signed integer cents and the sorted dated payment rows including repeated rows.

**Why** Personal API entitlement has not been established. A bank-rendered account page provides a narrowly scoped test without a second implementation of bank authentication.

**Where** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs#Snapshot`, `src/main.rs`, `probe`

**Tests** `tests/account.rs` tests exact cents, ambiguity, account matching, duplicate retention and origin checks. `src/browser_tests.rs` and `tests/cli.rs` cover browser and launcher behavior.

**Evidence** The previous offline experiment found identical payments without stable IDs. The page layouts in these tests are synthetic.

**Alternatives** Direct API access would require a supported access path. A manual file import cannot test an active bank session.

**Consequences** The program can miss unsupported formats, frames or unloaded history. A matching pair of pages only establishes agreement between those two views.

**Revisit** After a private live run or a change to the bank UI.
