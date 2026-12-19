# DEC-20261219-67e005 Browser-free access

**Kind** ADR

**Status** superseded

**Supersedes** DEC-20261219-5ee792 DEC-20261219-d1ef79

**Who** The maintainer requires standalone Rust with no browser, Woob or intermediary.

**When** 2026-12-19

**What** Remove the WebKit session and its dependencies. Explicit live commands report unavailability before prompting for credentials or making any requests. Keep the offline snapshot comparisons for synthetic tests.

**Why** Interactive page reading does not test whether Hoardling can authenticate and read accounts directly. The published Arkéa account information flow is for accredited providers. Personal client access remains unverified.

**Where** `src/main.rs`, `src/lib.rs#Snapshot`, `probe`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.mise.toml`, `.gitignore`, `icon.svg`, `.agents/skills/*`, `.github/workflows/*`, `mise-tasks/**`, `.repo/**`

**Tests** `tests/cli.rs` checks the live and help commands. `tests/account.rs` covers synthetic balances, account identity and payment multiplicity. `.repo/test` enforces 98% application line coverage.

**Evidence** The maintainer saw the browser open on a live run. [Arkéa’s published account information API](https://getarkea.com/fr/usecase/5ab94d4a-cf04-41c9-a710-07599b42546c/) describes accredited access.

**Revisit** When a direct authentication method for personal clients is established.

**Alternatives** Both visible and headless browser automation conflict with the requested client. Statement imports cannot prove direct access.

**Consequences** No live account read is available. Offline tests can still establish comparison behavior. Licensing remains undecided and the sleeping dragon stays provisional.
