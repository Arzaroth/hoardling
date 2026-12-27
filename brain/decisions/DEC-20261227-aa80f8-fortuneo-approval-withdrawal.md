# DEC-20261227-aa80f8 Fortuneo approval withdrawal

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Offer withdrawal after a pending approval check, bind confirmation to the reviewed operation and recheck before and after submission.

**Why** Approval can arrive while a confirmation dialog is open.

**Where** `src/engine.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/operations.rs` and `app/lib/src/operation.dart`

**Tests** Synthetic tests in `src/fortuneo/tests/operations.rs` and `app/test/personal_test.dart`.

**Evidence** Both captured web clients check for expired and cancelled states and request withdrawal on the pending operation resource.

**Revisit** Revisit when a provider documents order cancellation or different terminal states.

**Alternatives** Clearing a local warning cannot withdraw a bank request.

**Consequences** Withdrawal leaves reconciliation in place and cannot be retried automatically. No live submissions were made.
