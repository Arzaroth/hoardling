# DEC-20261219-d1ef79 Fortuneo window

**Kind** ADR

**Status** superseded

**Supersedes** DEC-20261219-19f41b DEC-20261219-5cf09e DEC-20261219-779a32 DEC-20261219-c57b9e

**Who** The maintainer required standalone Rust and excluded Woob. The agent selected WebKitGTK for a Linux experiment.

**When** 2026-12-19

**What** Open Fortuneo in an ephemeral WebKit context. Let the account holder operate the bank site. Only read visible text on request, keep the comparison in memory and require a second reading. Retire the Python runtime, both bank modules and archive downloads. Keep the sleeping dragon provisional and licensing undecided.

**Why** Testing an actual browser session lets the site handle interactive authentication. It avoids sending credentials to a connector and requires no account aggregator.

**Where** `src/main.rs#Reader`, `probe`, `Cargo.toml`, `.mise.toml`, `.gitignore`, `icon.svg`, `.agents/skills/*`, `.github/workflows/*`, `mise-tasks/**`, `.repo/**`

**Tests** `src/browser_tests.rs` exercises the embedded engine on synthetic pages. `tests/**` checks parsing, comparisons and CLI handling. `.repo/test` enforces 98% application line coverage.

**Evidence** The earlier connector failed after credential entry with no useful diagnosis. Synthetic tests exercise WebKit, including blocked navigation, read failures and a two-page comparison. No personal session has been verified.

**Alternatives** A supported native API would be preferable if available to an individual. Statement imports cannot answer the live access question.

**Consequences** The user must trust this desktop process and WebKit with the session. The embedded bank page has the normal authority of a signed-in user. Navigation or layout changes can block the test. A working desktop run cannot prove mobile or unattended access.

**Revisit** After a private trial, before adding another institution or before distributing any build.
