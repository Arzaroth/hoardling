# DEC-20261227-d26f42 Fortuneo transfer responses

**Kind** ADR

**Status** active

**Who** The account holder requested native parity. Codex implemented the response handling.

**When** 2026-12-27

**What** Translate five known transfer creation validation codes into fixed notices. Preserve the unresolved operation flag and one-use submission.

**Why** A possible duplicate requires different checks from a missing purpose. The account holder needs to know what to look for.

**Where** `app/lib/src/operation.dart`, `app/test/personal_test.dart`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/transfers/operations.rs`

**Tests** Synthetic Rust tests in `src/fortuneo/tests/operations.rs` check recognized errors, ambiguous replies and single submission. `app/test/personal_test.dart` covers the warning and manual reconciliation.

**Evidence** The captured transfer client handles these errors on HTTP 400. Tested offline only.

**Revisit** Revisit when a provider status contract supports resolving an unconfirmed creation attempt.

**Alternatives** Automatic fallback would change the reviewed timing. A forced duplicate could pay twice.

**Consequences** Check Fortuneo before clearing any warning. No approval status query appears without an approval handle. Only a fresh review can create another request.
