# DEC-20261227-c7bca6 Fortuneo action origin

**Kind** ADR

**Status** active

**Who** The maintainer requested direct native Fortuneo integration and agreed unverified operations can remain unavailable.

**When** 2026-12-27

**What** Remove the former customer site launcher in favor of native services. Make the transfer directory, pair limits and current account card indicator explicit native reads through the signed-in worker. Keep product references in Rust. Bind each limit read to the current directory and compare returned identifiers. Present only local transfer checks. Do not send instructions, open a browser from this flow or present an unverified approval.

**Why** Website menus and the sign-in flow alone cannot establish that an independent payment will be authorized or reconciled. The read-only parts have distinct requests in the public client.

**Where** `app/lib/src/banks.dart#BankPicker`, `app/android/app/build.gradle.kts`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#MainActivity`, `app/lib/src/services.dart#LimitQuery`, `app/lib/src/engine.dart#FortuneoReader`, `app/lib/src/account.dart#Account`, `app/lib/src/account_page.dart#AccountPage`, `app/lib/src/fortuneo_services.dart#FortuneoServices`, `src/engine.rs#ServiceQuery`, `src/fortuneo/mod.rs#connect`, `src/fortuneo/transfers.rs#WebReader`, `bridge/src/lib.rs#hoardling_free`, `bridge/src/live.rs#hoardling_transfer_limits`, `bridge/src/wire.rs#Reply`

**Tests** `app/test/personal_test.dart` covers the native service views and lifecycle. `src/fortuneo/tests.rs` and `bridge/src/live/tests.rs` cover synthetic reads, stale selections, errors and pausing.

**Evidence** The [website review](../architecture/fortuneo-web-actions.md) distinguishes approval from account access. The existing [scope](DEC-20261227-0e9101-native-payment-scope.md) still applies.

**Revisit** When the bank response shapes can be confirmed or there is a supported environment to test approval, submission and recovery.

**Alternatives** Automatically downloading beneficiary details during refresh would make ordinary account reads depend on an optional service. Storing them would extend the sensitive snapshot.

**Consequences** Opening the tools requires a live session. Results and amounts are transient. The app cannot submit any payment or change a beneficiary or card.
