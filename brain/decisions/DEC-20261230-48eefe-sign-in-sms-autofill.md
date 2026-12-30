# DEC-20261230-48eefe Sign-in SMS autofill

**Kind** ADR

**Status** active

**Who** The owner requested opt-in automatic Fortuneo sign-in code entry for the personal APK.

**When** 2026-12-30

**What** Extend [one-message sharing](DEC-20261227-66f497-optional-sms-consent.md) with a remembered opt-in on the Fortuneo sign-in confirmation. Request RECEIVE_SMS only after the user selects it. Register a permission-protected receiver for at most two minutes per requested sign-in, while visible. Accept only one unambiguous six-digit suggestion with both Fortuneo and login indicators. The user must verify explicitly. Keep bank operation approval manual.

**Why** One-message sharing asks again for every delivery. The website controls the message template and cannot be assumed to include this app’s hash.

**Where** `app/android/app/src/personal/AndroidManifest.xml`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/AutomaticSms.kt`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/FortuneoCode.kt`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/SmsConsent.kt`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt`, `app/lib/src/sms.dart`, `app/lib/src/engine.dart`, `app/lib/src/home.dart`, `app/lib/src/sign_in.dart`, `app/lib/src/otp.dart`, `app/lib/src/operation.dart`, `app/lib/src/workflow.dart`, `app/android/app/build.gradle.kts`

**Tests** `app/test/personal_test.dart` covers the sign-in and operation boundaries. `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/FortuneoCodeTest.kt` covers synthetic messages. `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/AutomaticSmsTest.kt` exercises permissions, broadcast delivery and teardown with synthetic Android messages.

**Evidence** Android documents the [installer restriction](https://developer.android.com/reference/android/Manifest.permission#RECEIVE_SMS), [incoming SMS broadcast](https://developer.android.com/reference/android/provider/Telephony.Sms.Intents#SMS_RECEIVED_ACTION) and [Android 17 OTP delays](https://developer.android.com/about/versions/17/behavior-changes-17).

**Revisit** Reassess before targeting API 37 or distributing through a store. Test only with synthetic messages.

**Alternatives** Keyboard suggestions, manual entry and one-message sharing remain available without this permission. Call history cannot supply SMS contents.

**Consequences** Android grants access to incoming texts across senders. Hoardling limits collection in code. The receiver retains only the matched digits in memory for the active prompt. Sender and wording are filters and cannot authenticate a message. The user can disable the preference or revoke Android SMS access. Deleting saved data clears the preference.
