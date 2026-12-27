# DEC-20261227-4fdfc5 Fortuneo card purchases

**Kind** ADR

**Status** active

**Who** The account holder requested native virtual card parity. Codex implemented activity lookups.

**When** 2026-12-27

**What** Open per-card purchases from activity and display initial amount, total purchases and calculated remainder. Recognize HTTP 204 as an empty list.

**Why** The activity feed can reference historical cards outside the active list.

**Where** `app/lib/src/fortuneo_services.dart`, `app/lib/src/services.dart`, `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/cards.rs`, `src/fortuneo/mod.rs`, `src/fortuneo/reports.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/transfers.rs`

**Tests** Synthetic Rust tests in `src/fortuneo/tests/operations.rs` check selection expiry, contract mismatches, arithmetic and empty results. `app/test/personal_test.dart` covers the report, purchase dialog and refreshed state.

**Evidence** The captured virtual card client uses the transaction card contract for history lookups, treats 204 as empty and calculates remaining funds from maxAvailableAmount and the sum of purchases.

**Revisit** Revisit if the bank changes its currency or transaction sign conventions.

**Alternatives** Matching active cards by their last four digits could combine unrelated purchases. A contract reference identifies the card.

**Consequences** Only the current report holds lookup references. The remainder is a calculation from the returned transactions. It cannot replace the bank's available amount.
