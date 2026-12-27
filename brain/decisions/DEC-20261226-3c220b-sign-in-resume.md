# DEC-20261226-3c220b Sign-in resume

**Kind** ADR

**Status** active

**Who** The maintainer requested the MarcDown application ID and a working password manager round trip. The implementer chose the demo suffix and the in-memory resume behavior.

**When** 2026-12-26

**What** Install the private build as dev.marcdown.hoardling. Give the offline demo the .demo suffix. Treat them as fresh installations with separate data. Group both credential fields and require an explicit submission. During a prompt only, preserve the mounted form and waiting handle behind a hidden navigator for up to five minutes from opening the prompt. Clear on cancellation, timeout or process loss. Pause an authenticated connection on lock under the [bank-controlled session rule](DEC-20261227-33323a-fortuneo-foreground-session.md).

**Why** Android and password managers distinguish installations by package. The private reader is the main app. Password managers can temporarily take the foreground and deliver values to the original Android input connection. Disposing that form loses the result.

**Where** `app/android/app/build.gradle.kts`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#MainActivity`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt#SnapshotStore`, `app/lib/main.dart#HoardlingApp`, `app/lib/src/home.dart#Home`, `app/lib/src/protection.dart#duringInput`, `app/lib/src/sign_in.dart#askSignIn`, `app/lib/src/engine.dart#FortuneoReader`

**Tests** Check both release manifests built with `mise-tasks/apk` for the expected package, launch activity and internet permission. `app/test/personal_test.dart` covers synthetic platform autofill during lock, manual switching, SMS, cancelled unlock, expiry, prompt ordering and late responses.

**Evidence** The maintainer reported that opening a password manager cancelled sign-in on the private build.

**Revisit** Before distribution or changes to sign-in lifetime or device protection.

**Alternatives** Keeping the private suffix would give the main app a different ID from the one requested. A global grace period would expose the account after switching apps. Recreating fields would lose the autofill connection.

**Consequences** Android cannot upgrade the former package in place. Enroll the new app separately. A paused sign-in retains the masked draft and hidden navigator in memory. The phone clears its working key on stop except during the [sign-in grace period](DEC-20261227-91fe37-sign-in-grace-and-sms.md). No draft enters the encrypted copy.
