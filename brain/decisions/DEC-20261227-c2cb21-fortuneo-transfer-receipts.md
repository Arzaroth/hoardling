# DEC-20261227-c2cb21 Fortuneo transfer receipts

**Kind** ADR

**Status** active

**Who** The account holder requested direct native Fortuneo workflows. Codex implemented receipt export.

**When** 2026-12-27

**What** Offer receipt generation for a booked payment only when the bank returns a recognized receipt link for the same payment. Ask for explicit confirmation and use Android's document picker.

**Why** Customers need proof of a transfer without importing sensitive payment references into the saved reading.

**Where** `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt`, `app/lib/src/account_page.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/activity.rs`, `src/fortuneo/actions/receipt.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`

**Tests** Synthetic Rust tests in `src/fortuneo/tests/workflows.rs` check same-payment binding, job status, expiry by replacement, PDF validation and replay prevention. `app/test/personal_test.dart` covers confirmation, cancellation, interruption and export.

**Evidence** The captured customer client posts to payment.href under the payment request API, appends the returned job ID, checks up to ten times at 1.5 second intervals and reads downloadUrl. No live job or link format was observed.

**Revisit** Revisit the link filters when a verified receipt contract is available.

**Alternatives** Constructing a path from the transaction ID alone would invent a bank endpoint. Accepting arbitrary paths could dispatch an unrelated request.

**Consequences** Only bank-provided links passing conservative filters are usable. The feature may remain unavailable for actual bank responses. Exported files remain outside biometric protection.
