# DEC-20261227-21a0d4 Fortuneo controls

**Kind** ADR

**Status** active

**Who** The owner requested native Fortuneo parity, explicit approval for verified changes and no live tests.

**When** 2026-12-27

**What** Expose beneficiary activation, limit notices and linked cards. Show the bank's weekly card choices. Retain the reviewed transfer for on-demand approval and order status checks.

**Why** The owner needs to identify the right beneficiary and card, see restrictions and check an existing request without submitting another one.

**Where** `app/lib/src/fortuneo_services.dart`, `app/lib/src/operation.dart`, `app/lib/src/services.dart`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions/forms.rs`, `src/fortuneo/reports.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/operations.rs`

**Tests** Synthetic directory, form, card, order and widget checks in `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs` and `app/test/personal_test.dart`.

**Evidence** The supplied web client defines payment request state retrieval, order status values and separate instant delivery tracking. Standard and scheduled state responses were absent. Card limit forms distinguish baseline values from requestable options. No live queries were made.

**Revisit** Verify the non-instant order response in an authorized test environment. Require reliable confirmation and reconciliation contracts for limit changes, beneficiary creation or deletion and edits to orders.

**Alternatives** A successful authentication does not establish payment execution. The initial beneficiary and limit forms alone cannot confirm a completed change.

**Consequences** An order status check requires the approved order in the same session and fails on contradictory data. A lost session still needs manual reconciliation. Card options remain informational.
