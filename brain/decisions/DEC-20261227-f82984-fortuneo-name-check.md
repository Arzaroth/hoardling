# DEC-20261227-f82984 Fortuneo name check

**Kind** ADR

**Status** active

**Who** The account holder authorized verified native actions with confirmation. Codex implemented this change.

**When** 2026-12-27

**What** Offer the bank's suggested name for an eligible active external beneficiary after a close name match. Require a separate confirmation.

**Why** An exact match is required before transfer review. A saved beneficiary can have a spelling discrepancy that Fortuneo can resolve.

**Where** `app/lib/src/fortuneo_services.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/tests/workflows.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/name_check.rs`

**Tests** Synthetic workflow tests in `src/fortuneo/tests/workflows.rs` check freshness, request shape, failed reconciliation and single use. `app/test/personal_test.dart` covers cancellation, confirmation and reload.

**Evidence** The captured customer client posts matchedName and beneficiaryAccountId against the verification reference and reads vopResponse. Only the exact match check was observed in a bank response. No live change was tested.

**Revisit** Revisit on verified changes to the name check response or further bank approval requirements.

**Alternatives** The existing manual editor remains available. Accepting free text in the suggested-name action could apply an unverified spelling.

**Consequences** The review expires after two minutes or an intervening request. A changed identity blocks submission. Missing post-change evidence leaves the result unconfirmed and requires checking Fortuneo. No transfer starts automatically.
