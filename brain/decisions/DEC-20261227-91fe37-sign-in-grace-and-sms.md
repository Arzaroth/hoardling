# DEC-20261227-91fe37 Sign-in grace and SMS

**Kind** ADR

**Status** active

**Who** The maintainer reported a blank code after approving Google's consent prompt and requested a grace period for password manager switches. The implementer chose 30 seconds during sign-in only and a less template-dependent parser.

**When** 2026-12-27

**What** On backgrounding, hide the form and block submission. During an active private sign-in prompt, retain the unlocked working key for a return in under 30 seconds. Check elapsed time on Android before revealing the form. Expiry, screen off, device lock, manual lock and failure to confirm the return require biometrics. The five-minute prompt deadline and immediate account-screen lock still apply. After explicit message consent, offer one six-digit code including groups separated by spaces or dashes. Exclude ambiguous codes and known payment, transfer, purchase and recipient wording. Indicate the result without showing message content. Always require explicit verification.

**Why** Android can switch activities during password entry and SMS consent. Immediately dropping the working key prevents a subsequent reading from being saved even if the form survives. Requiring the bank name and a particular login term rejects codes when the brand is only in the sender or the body uses different wording.

**Where** `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#onStop`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt#resumeInput`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SignInGrace.kt#SignInGrace`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/FortuneoCode.kt#fortuneoCode`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/SmsConsent.kt#onResult`, `app/lib/main.dart#HoardlingApp`, `app/lib/src/protection.dart#Access`, `app/lib/src/otp.dart#OtpFields`, `app/lib/src/sign_in.dart#askSignIn`

**Tests** `app/test/personal_test.dart` covers quick return, failed and stale checks, manual fallback, SMS delivery during return, saving a reading and immediate relock outside sign-in. `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/SignInGraceTest.kt` covers the cutoff, duplicate stops and cancellation. `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/FortuneoCodeTest.kt` exercises synthetic message formats and exclusions.

**Evidence** Google delivered a consent prompt on the maintainer's device. The old parser rejected synthetic codes with no brand or login word. The actual message and its rejection reason remain unknown. [Android elapsed time](https://developer.android.com/reference/android/os/SystemClock#elapsedRealtime()) includes time spent asleep.

**Revisit** Reassess the time window if normal password manager use exceeds it. Keep message fixtures synthetic and never collect real messages.

**Alternatives** A global grace period would leave the account available on a quick return. A Dart-only delay would still lose the Android working key. Reading the inbox is unnecessary.

**Consequences** Anyone holding the unlocked device can resume the active prompt in that interval, regardless of which app was opened. The code suggestion cannot authenticate a sender or purpose. Check the message before sharing it with Hoardling and before verification. Only the candidate or a fixed failure indicator crosses into Flutter. No message or code is saved.
