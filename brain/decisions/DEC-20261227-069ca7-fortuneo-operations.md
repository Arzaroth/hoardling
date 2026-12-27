# DEC-20261227-069ca7 Fortuneo operations

**Kind** ADR

**Status** active

**Who** The owner requested native Fortuneo parity with explicit confirmation and no live tests.

**When** 2026-12-27

**What** Allow transfer timing, bank-provided purposes, beneficiary name and label edits, card controls and virtual card management through the separate operation channel. Offer statement PDF export only after an affirmative bank response. The owner reviews each change.

**Why** Fortuneo distributes form controls and payment state transitions in the client. A selected option, request creation and bank approval have different meanings.

**Where** `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt`, `app/lib/src/fortuneo_services.dart`, `app/lib/src/operation.dart`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/cards.rs`, `src/fortuneo/actions/forms.rs`, `src/fortuneo/reports.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/operations.rs`

**Tests** Use `app/test/personal_test.dart`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs` to verify date and recurrence echoes, reachability, status transitions, stale form data, timed reveal and post-change checks with synthetic data.

**Evidence** Static inspection of the owner-supplied website clients, forms and response schemas. The instant probes in the capture were unsuccessful. Neither schedule submission nor a successful live update was tested by Hoardling.

**Revisit** Revisit on any contract change or evidence of additional approval and recovery flows.

**Alternatives** Treating all positive limits as instant eligibility or treating a selected radio button as completed activation can misreport bank state.

**Consequences** Only enable applicable actions. Reject ambiguous cards, stale forms and changed order details. Active orders still require Fortuneo for cancellation and changes. Do not retry on uncertain delivery.
