# DEC-20261227-98607d Fortuneo operation code

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Use XCANAL for app approval and support simple SMS when explicitly offered without XCANAL.

**Why** The enrollment marker alone does not identify the bank-selected approval flow. A sign-in code cannot approve an operation.

**Where** `src/engine.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/operations.rs`, `src/fortuneo/transfers/codes.rs`, `app/lib/src/operation.dart`, `app/lib/src/otp.dart`

**Tests** Synthetic tests in `src/fortuneo/tests/operations.rs` and `app/test/personal_test.dart`.

**Evidence** Both customer web clients prioritize XCANAL, use the encrypted contact reference and bind SMS validation to the submitted operation. Captures confirm app approval only.

**Revisit** Revisit with verified voice, security question or additional delivery contracts.

**Alternatives** A login-code listener cannot safely identify an operation approval.

**Consequences** Delivery and confirmation each have a two-minute local window. Unknown outcomes require checking the original operation. No live tests.
