# DEC-20261227-5c165a Fortuneo documents

**Kind** ADR

**Status** active

**Who** The owner requested native Fortuneo parity with explicit confirmation and offline verification.

**When** 2026-12-27

**What** Offer searchable EUR current account history and handle the separate statement code when Fortuneo requests it.

**Why** An exported file is inconvenient for routine checks. A protected PDF requires its own document access grant.

**Where** `Cargo.lock`, `Cargo.toml`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/archive.rs`, `src/fortuneo/actions/forms.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`

**Tests** Synthetic ZIP, document form and worker tests in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The supplied web client defines the document challenge, validation route and return to the result list. The export format defines dated rows with separate debit and credit columns. No bank session was used for testing.

**Revisit** Recheck the format, document fields and clearance markers if Fortuneo changes the contract.

**Alternatives** Keeping a second account archive would increase the data exposed after export. An automatic download after code validation would skip the bank's selection step.

**Consequences** The archive is bounded and stays outside saved readings. Unknown documents, ambiguous amounts and unsupported challenges fail closed. An exported PDF remains accessible outside the app.
