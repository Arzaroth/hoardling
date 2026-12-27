# DEC-20261227-cd3ac9 Fortuneo correspondence

**Kind** ADR

**Status** active

**Who** The owner requested native Fortuneo parity with explicit confirmation and offline verification.

**When** 2026-12-27

**What** Support attachment downloads, reviewed inbox deletion, contact files and replies to pending requests for missing documents.

**Why** The web client separates contact submissions, request responses and inbox operations. Each has a different success signal.

**Where** `Cargo.lock`, `Cargo.toml`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/AttachmentPicker.kt`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt`, `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/AttachmentPickerTest.kt`, `app/lib/src/fortuneo_services.dart`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `bridge/src/live.rs`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/mail.rs`, `src/fortuneo/tests/workflows.rs`

**Tests** Synthetic fixtures in `src/fortuneo/tests/workflows.rs`, `app/test/personal_test.dart` and `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/AttachmentPickerTest.kt` cover limits, cancellation, changed messages, request steps and accepted responses.

**Evidence** The supplied client code defines attachment retrieval, the exact message deletion mutation, the upload flag, accepted formats and the two multipart flows. The contact send uses HTTP 202 and request responses use HTTP 204. No live bank tests.

**Revisit** Verify each route in an authorized bank test environment if one becomes available. Recheck supported files when the bank changes its limits.

**Alternatives** Uploading files as soon as the user selects them would send private data before confirmation. Storing drafts locally would expand the protected cache.

**Consequences** The worker holds reviewed files in memory and serializes uploads after confirmation. A partial failure may leave files at the bank. Saved files remain outside the app lock.
