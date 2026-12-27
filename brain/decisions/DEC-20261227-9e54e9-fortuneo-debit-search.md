# DEC-20261227-9e54e9 Fortuneo debit search

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Check direct debit searches against the current creditor directory.

**Why** A mandate is only valid for its listed creditor.

**Where** `src/fortuneo/actions.rs`, `app/lib/src/workflow.dart`, `src/fortuneo/actions/forms.rs`, `src/engine.rs`

**Tests** Synthetic service exchanges in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The web form links mandated references by creditor and validates integer amounts.

**Revisit** Revisit when the bank supports decimal ranges.

**Alternatives** Local filtering could hide results omitted from the first response.

**Consequences** Each search reads the directory and submits the bank form. No mandates are changed.
