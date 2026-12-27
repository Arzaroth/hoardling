# DEC-20261227-d574c4 Fortuneo parity

**Kind** ADR

**Status** active

**Who** The owner requested native website parity and explicitly authorized implementation with per-action confirmation and no live tests.

**When** 2026-12-27

**What** Use a separate command channel for native services, reviews, bank changes and approval status. Support standard external transfers and virtual card requests only for the captured contracts. Keep reading independent.

**Why** Creating an order can have lasting effects even if the phone loses the reply. A bank approval alone cannot establish settlement.

**Where** `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt`, `app/lib/src/engine.dart`, `app/lib/src/fortuneo_services.dart`, `app/lib/src/operation.dart`, `app/lib/src/services.dart`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `bridge/src/lib.rs`, `bridge/src/live.rs`, `bridge/src/live/tests.rs`, `bridge/src/wire.rs`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/forms.rs`, `src/fortuneo/mod.rs`, `src/fortuneo/reports.rs`, `src/fortuneo/tests.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/operations.rs`

**Tests** Use synthetic transport and device replies in `app/test/personal_test.dart`, `bridge/src/live/tests.rs`, `src/fortuneo/tests.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/tests/workflows.rs`. Check changed echoes, stale selections, duplicate taps, refusal, lost replies and hiding sensitive fields.

**Evidence** Owner-supplied request and response structures show separate bank approval for transfers and virtual cards. No credentials, real account fixtures or captured sessions belong in this repository. No live test was performed.

**Revisit** Revisit when a supported status contract, other approval method or further verified operation is available.

**Alternatives** Replaying the session, assuming success from HTTP status or retrying failed instructions can misidentify or duplicate an operation.

**Consequences** The app can send real instructions after explicit confirmation. Approval may require Fortuneo. Only an unresolved flag persists across restart, so check the bank manually after losing the in-memory operation. User-selected history exports leave protected storage.
