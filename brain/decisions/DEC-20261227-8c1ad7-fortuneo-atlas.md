# DEC-20261227-8c1ad7 Fortuneo atlas

**Kind** ADR

**Status** active

**Who** The owner asked for a complete redesign, a new logo and native Fortuneo website capabilities. They chose the banknote direction and English with original bank labels.

**When** 2026-12-27

**What** Use one engraved identity across Android, preserve the bank session and protected portfolio, and make each available service discoverable by name. Add explicit reads for cards, virtual cards, virtual card transactions, bank alerts, forecasts, account details, message subjects and request status.

**Why** Customers need to distinguish their last reading from a current bank response. Routing entries in a directory are not recipients. The bank website also exposes separate information services that do not require a mutation.

**Where** `app/lib/src/**`, `app/assets/dragon.webp`, `app/android/app/src/main/res/**`, `src/engine.rs`, `src/fortuneo/mod.rs`, `src/fortuneo/transfers.rs`, `src/fortuneo/reports.rs`, `bridge/src/live.rs`, `bridge/src/lib.rs`, `PRODUCT.md`, `DESIGN.md`, `.impeccable/surfaces/app-lib-main-dart.md`, `.impeccable/design.json`

**Tests** `app/test/personal_test.dart`, `src/fortuneo/tests.rs`, `bridge/src/live/tests.rs` use synthetic data for service isolation, routing, presentation, session checks and errors.

**Evidence** Private captures were inspected locally for field structure and request shapes. No credentials, account values or traffic archives are needed in the repository. See [the connector notes](../architecture/connectors.md).

**Revisit** Recheck service responses on an authorized device and review separate authorization, verification and recovery requirements before any bank changes.

**Alternatives** An embedded browser would require a separate sign-in surface and would not meet the native interface requirement.

**Consequences** Only the main reading persists. Service details are ephemeral. The virtual service depends on already authorized cookies at the bank origin. A capture does not establish a general payment contract.
