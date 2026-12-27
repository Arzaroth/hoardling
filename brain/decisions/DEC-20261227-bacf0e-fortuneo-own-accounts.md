# DEC-20261227-bacf0e Fortuneo own accounts

**Kind** ADR

**Status** active

**Who** The account holder authorized verified native actions with confirmation. Codex implemented internal transfers in the private prototype.

**When** 2026-12-27

**What** Bind the bank's ACC products to two distinct eligible accounts in the signed-in portfolio. Require a reviewed transfer and the existing approval and reconciliation flow.

**Why** The web client offers internal destinations and applies beneficiary checks only to external targets. Internal destinations require an independent ownership check.

**Where** `app/lib/src/fortuneo_services.dart`, `app/lib/src/services.dart`, `app/test/personal_test.dart`, `src/engine.rs`, `src/fortuneo/tests/operations.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/transfers/name_check.rs`, `src/fortuneo/transfers/operations.rs`, `src/fortuneo/transfers/own.rs`

**Tests** Synthetic Rust tests in `src/fortuneo/tests/operations.rs` cover transfers in both directions, a monthly order, changed ownership, bank warnings, mismatched orders and duplicate attempts. `app/test/personal_test.dart` covers the review, cancellation and cache isolation.

**Evidence** The supplied web client sends the selected providers on the credit account request, limits instant eligibility to BEN and excludes savings sources from scheduling. The supplied bank exchanges show matching current account IDs, main holder metadata and the request echo for an external destination. No internal transfer was captured or tested live.

**Revisit** Revisit when the provider confirms more account types, scheduling rules, approval methods or changes to its product schema.

**Alternatives** Treating every ACC target as owned would omit a portfolio check. Requiring an external beneficiary record would exclude internal transfers.

**Consequences** Both accounts must pass the bank ownership and visibility checks at review and submission. Only current and recognized savings accounts are supported. At least one account must be current. Unknown approval outcomes require manual verification and cannot trigger automatic retries.
