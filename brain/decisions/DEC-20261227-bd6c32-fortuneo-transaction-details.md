# DEC-20261227-bd6c32 Fortuneo transaction details

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Constrain bank-linked activity details to a verified relative path for the same account and original operation.

**Why** A history response can include account identifiers and arbitrary link text.

**Where** `src/fortuneo/account.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/activity.rs`, `src/engine.rs`, `bridge/src/wire.rs`, `app/lib/src/account_page.dart`, `app/lib/src/model.dart`

**Tests** Synthetic exchanges in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The supplied transaction list contains dated card and transfer detail links. The customer client reads both on demand.

**Revisit** Revisit with evidence for receipt generation, additional link forms or new detail schemas.

**Alternatives** Passing bank URLs to Android would expose private identifiers outside the worker.

**Consequences** Unsupported links remain ordinary history entries. A saved reading cannot request bank details.
