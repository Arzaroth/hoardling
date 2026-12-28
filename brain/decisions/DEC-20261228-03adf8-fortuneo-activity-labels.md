# DEC-20261228-03adf8 Fortuneo activity labels

**Kind** ADR

**Status** active

**Who** The account holder requested native activity parity. Codex implemented the additional transaction fields.

**When** 2026-12-28

**What** Keep the displayed name and include distinct original and simplified labels and complete card notices in live replies.

**Why** Bank references can differ from the display name. A card warning can explain a pending transaction.

**Where** `app/lib/src/account_page.dart`, `app/lib/src/model.dart`, `app/test/personal_test.dart`, `bridge/src/wire.rs`, `src/engine.rs`, `src/fortuneo/account.rs`, `src/fortuneo/tests.rs`

**Tests** Synthetic feeds in `src/fortuneo/tests.rs`, wire assertions in `bridge/src/wire.rs` and local search and storage checks in `app/test/personal_test.dart` cover the change.

**Evidence** The captured transaction feed includes original and simplified names. The client also renders cardOperationWarning when title and message are present.

**Revisit** Revisit if bank notices change format or the account holder requests offline access to references.

**Alternatives** Replacing the displayed label could lose familiar names. Persisting every reference would expand the protected snapshot.

**Consequences** Search can match additional names on fresh reads. A restored balance continues to use the original snapshot format.
