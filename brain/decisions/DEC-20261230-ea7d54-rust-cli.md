# DEC-20261230-ea7d54 Rust CLI

**Kind** Rule

**Status** active

**Who** The owner requested removal of the root shell script and a new README.

**When** 2026-12-30

**What** Invoke the Rust binary directly. Before live use on Linux, set the core file size limit to zero and refuse enabled diagnostic logging. Keep the read-only CLI separate from Android.

**Why** The root launcher duplicated the binary entry point. Its handling of sensitive input still matters for terminal users.

**Where** `src/main.rs#main`, `Cargo.toml`, `brain/impact.json`, `brain/architecture/connectors.md`, `brain/features/session.md`, `README.md`

**Tests** `tests/cli.rs` checks help and rejection before a connection. `mise-tasks/gate` runs the offline suites.

**Evidence** The deleted shell launcher disabled core files and removed three diagnostic variables before running the binary.

**Revisit** If the terminal interface or supported systems change.
