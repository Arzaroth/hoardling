# DEC-20261226-582d94 Private reader

**Kind** ADR

**Status** active

**Who** The maintainer approved more frequent explicit sign-in in a separate Android prototype. The implementer chose the session and credential boundaries.

**When** 2026-12-26

**What** Allow a private read-only experiment with one foreground Fortuneo connection. Keep the existing five-minute limit. Use a short-lived native input buffer for one answer at a time. Never include answers in JSON. Drop the local session on lock and check for cancellation before each further request. Disable live bridge transport outside Android.

**Why** The maintainer wants actual current account reads on Android. The probe already handles the website's password and optional SMS sequence. A phone trial can exercise that path without claiming monthly renewal or mobile enrollment.

**Where** `src/fortuneo/mod.rs#cancellable`, `bridge/src/live.rs#hoardling_answer`, `bridge/src/lib.rs#hoardling_free`, `bridge/src/wire.rs#Reply`, `bridge/Cargo.toml`, `Cargo.lock`

**Tests** `bridge/src/live/tests.rs` covers the prompt sequence, stale handles, cancellation and reads. `bridge/tests/bridge.rs` exercises the exported functions on Linux. `src/fortuneo/tests.rs` exercises the website exchanges with synthetic responses.

**Evidence** The maintainer explicitly accepted a separate prototype on 2026-12-26. [Monthly password entry](DEC-20261226-6c5bd6-biometric-access.md) remains a condition for normal live use.

**Revisit** Before general use, verify sign-in frequency and bank support. Keep the official app for approvals and unsupported operations.

**Alternatives** Offline imports require another way to retrieve each update. Extending the local session limit gives no assurance of acceptance by the bank.

**Consequences** An in-flight request may finish after cancellation. Managed input strings may survive until garbage collection. No password, code or session is written to storage.
