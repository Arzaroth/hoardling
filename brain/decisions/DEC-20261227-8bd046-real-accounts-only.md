# DEC-20261227-8bd046 Real accounts only

**Kind** ADR

**Status** active

**Supersedes** DEC-20261227-62ade8

**Who** The maintainer requested only bank data and accessible Fortuneo menus.

**When** 2026-12-27

**What** Ship only Hoardling Private. Restore only configured banks. Open transfers, beneficiaries and cards directly from the account. Preserve safe labels in partial directories and allow limit checks only for unique bank references.

**Why** Fictional balances and simulated controls could be confused with real ones. One unsupported product could hide every beneficiary. An inline card result could be missed.

**Where** `app/android/app/build.gradle.kts`, `mise-tasks/apk`, `app/lib/main.dart`, `app/lib/src/**`, `bridge/src/lib.rs`, `bridge/src/wire.rs`, `src/engine.rs`, `src/fortuneo/transfers.rs`

**Tests** `bridge/src/live/tests.rs`, `bridge/tests/bridge.rs`, `app/test/**`, `src/fortuneo/tests.rs` cover lock, expiry, partial responses, card states and retries using synthetic inputs.

**Evidence** The [service contracts](../architecture/fortuneo-web-actions.md) establish which information can be requested. Automated checks cannot confirm a live response.

**Revisit** Revisit when a provider documents another directory format or verifies additional native operations.

**Alternatives** Keeping a separate simulation in the installed app still exposes fictional data.

**Consequences** Previously saved bank readings keep the same Keystore alias. Retired entries disappear on the next save. A card check reports presence only. Payment submission and changes remain unavailable.
