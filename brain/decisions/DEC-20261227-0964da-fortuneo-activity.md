# DEC-20261227-0964da Fortuneo activity

**Kind** ADR

**Status** active

**Who** The owner requested native parity with Fortuneo and offline testing.

**When** 2026-12-27

**What** Show bank-provided pending markers, category and type on recent entries. List enrolled devices and pending registration on demand.

**Why** A dated item may still be pending. A device report can help the owner identify the phone to check for approvals.

**Where** `app/lib/src/account_page.dart`, `app/lib/src/model.dart`, `app/lib/src/workflow.dart`, `app/test/app_test.dart`, `app/test/personal_test.dart`, `bridge/src/wire.rs`, `src/engine.rs`, `src/fortuneo/account.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/tests.rs`, `src/fortuneo/tests/workflows.rs`

**Tests** Synthetic fixtures in `src/fortuneo/tests.rs`, `src/fortuneo/tests/workflows.rs` and `bridge/src/wire.rs`. Search, cache round trip and report tests in `app/test/app_test.dart` and `app/test/personal_test.dart`.

**Evidence** The captured transaction and enrollment responses define optional activity fields and per-device registration details.

**Revisit** Check handling of additional enrollment types and inconsistent pending markers if the response shape changes.

**Alternatives** Inferring settlement from dates is unreliable. Device identifiers add no value to this report.

**Consequences** The encrypted reading can retain categories, transaction types and pending status. Device serial numbers stay outside the interface and no enrollment action is enabled.
