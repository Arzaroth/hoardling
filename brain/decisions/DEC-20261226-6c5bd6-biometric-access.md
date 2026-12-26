# DEC-20261226-6c5bd6 Biometric access

**Kind** ADR

**Status** active

**Who** The maintainer set the maximum frequency of manual password entry with biometrics enabled. The implementer chose the Android storage design and the proposed validation window.

**When** 2026-12-26

**What** Require at most one manual bank password entry per month with biometric access enabled. Treat this as a condition for offering live mobile login. The offline demo can save synthetic readings with explicit consent. Require a biometric cryptographic operation to configure or open the copy. Never save a bank password, cookie, SMS code or enrollment secret in it. Never start a bank sign-in on unlock or after a failed refresh.

**Why** Opening the last good reading must work independently of server availability and authentication. A successful local unlock gives no evidence that a provider will accept new requests.

**Where** `app/android/app/src/main/AndroidManifest.xml`, `app/android/app/src/main/kotlin/io/github/arzaroth/hoardling/MainActivity.kt#MainActivity`, `app/android/app/src/main/kotlin/io/github/arzaroth/hoardling/SnapshotStore.kt#SnapshotStore`, `app/lib/main.dart#HoardlingApp`, `app/lib/src/protection.dart#Access`, `app/lib/src/home.dart#Home`, `app/lib/src/account.dart#Account`, `app/lib/src/account_page.dart#AccountPage`, `app/lib/src/model.dart#Reading`, `brain/impact.json`

**Tests** `app/test/protection_test.dart` covers the storage channel, cold starts, cancellation, stale completions, deletion, lock and error paths with synthetic data. `app/test/app_test.dart` covers refresh and sign-in.

**Evidence** The maintainer specified the monthly limit on 2026-12-26. [Fortuneo's app](../architecture/fortuneo-mobile.md) can ask for more verification. [Android biometric authentication](https://developer.android.com/identity/sign-in/biometric-auth) supports authorizing individual cryptographic operations.

**Revisit** The [private reader](DEC-20261226-582d94-private-reader.md) is a maintainer-approved exception for a separate experiment with explicit sign-in. Before admitting a live provider, test fresh reads across expired sessions for at least 31 days. Count manual password entries separately from biometric and SMS prompts. Include restarts, user cancellations and unavailable credentials. Never count a cache hit as a fresh read.

**Alternatives** A longer local cookie timeout cannot compel the bank to accept it. Saving a reusable bank password inside Hoardling would require separate authorization and review. Prefer provider-supported renewal or an explicitly selected password manager.

**Consequences** The user can lose the local copy after changing enrolled biometrics. They can delete it without unlocking and start a fresh demo. Only synthetic account IDs are stable enough for this storage format. Live providers still need identity binding, a private input path and evidence of the required sign-in frequency.
