# DEC-20261226-3ac15e App unlock

**Kind** ADR

**Status** active

**Who** The maintainer requires biometrics even while a bank token is valid. The implementer chose the Android lock marker and interpreted opening the app to include returning from the background.

**When** 2026-12-26

**What** With protection enabled, require a fresh biometric unlock on launch, after manual lock and after backgrounding outside the [sign-in grace period](DEC-20261227-91fe37-sign-in-grace-and-sms.md). Apply this across providers regardless of session age. Keep accounts and refresh controls unavailable while locked. Once unlocked, do not repeat the prompt on each refresh. The bank independently decides whether to accept the session.

**Why** A bank token may remain valid for weeks while another person has access to the unlocked phone. Neither a valid token nor the loss of a saved reading authorizes opening Hoardling.

**Where** `app/lib/main.dart#HoardlingApp`, `app/lib/src/protection.dart#Access`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt#requiresUnlock`

**Tests** `app/test/protection_test.dart` simulates a 30-day authorization, rejects access before biometric success, verifies a fresh read on day 15, requires a new sign-in for refresh on day 31, and covers a missing snapshot.

**Evidence** The maintainer explicitly separated app access from bank authentication on 2026-12-26. The [monthly password requirement](DEC-20261226-6c5bd6-biometric-access.md) still applies.

**Revisit** The [private reader](DEC-20261226-582d94-private-reader.md) pauses the bank connection on lock under the [bank-controlled session rule](DEC-20261227-33323a-fortuneo-foreground-session.md). A [paused input prompt](DEC-20261226-3c220b-sign-in-resume.md) can resume without a biometric prompt for under 30 seconds while the device remains unlocked and the screen stays on. Before storing any real provider authorization, require protected token storage and ensure reset discards every retained authorization before the app can return to demo mode. No live token is present in the demo.

**Alternatives** Tying the lock to token expiry would leave a valid session accessible. Inferring enrollment only from a saved balance would silently unlock the app if that file disappeared.

**Consequences** An empty marker in Android's private no-backup directory records protection separately. An existing encrypted snapshot enables the marker on upgrade. A missing or unreadable snapshot leaves the demo locked until recovery or explicit deletion.
