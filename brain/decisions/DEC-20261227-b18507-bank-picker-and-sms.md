# DEC-20261227-b18507 Bank picker and SMS

**Kind** ADR

**Status** active

**Who** The maintainer requested bank selection, SMS autofill and six separate inputs. The implementer chose Android SMS User Consent and explicit verification.

**When** 2026-12-27

**What** Show registered banks after unlock and open only the chosen bank's saved reading. Pause its session on return to the picker under the [bank-controlled session rule](DEC-20261227-33323a-fortuneo-foreground-session.md). Fortuneo is the sole live reader. When the user chooses [optional SMS consent](DEC-20261227-66f497-optional-sms-consent.md) in the private build, start listening before sending the request. Offer Android consent for one incoming SMS during the code prompt. Return only a single six-digit candidate or a fixed failure indicator to Flutter. The [updated parser](DEC-20261227-91fe37-sign-in-grace-and-sms.md) does not assume fixed message wording. Preserve manual edits and require a tap to verify.

**Why** Selecting a bank should never contact it. Fortuneo controls the SMS template. The user can approve access to one message without granting inbox access. A code is a suggestion and cannot establish the purpose or sender of a message.

**Where** `app/lib/main.dart#HoardlingApp`, `app/lib/src/banks.dart#BankPicker`, `app/lib/src/account.dart#Account`, `app/lib/src/account_page.dart#AccountPage`, `app/lib/src/home.dart#Home`, `app/lib/src/protection.dart#Locked`, `app/lib/src/engine.dart#BankReader`, `app/lib/src/sign_in.dart#askSignIn`, `app/lib/src/otp.dart#OtpFields`, `app/lib/src/sms.dart#SmsConsent`, `app/android/app/build.gradle.kts`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#MainActivity`, `app/android/app/src/demo/kotlin/dev/marcdown/hoardling/SmsConsent.kt#installSms`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/SmsConsent.kt#SmsConsent`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/FortuneoCode.kt#fortuneoCode`, `brain/impact.json`

**Tests** `app/test/personal_test.dart` uses synthetic readers and messages for switching, offline access, cancellation, lock, input, paste and autofill. `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/FortuneoCodeTest.kt` checks ambiguity, leading zeros and unrelated actions.

**Evidence** [Google's API comparison](https://developers.google.com/identity/sms-retriever/choose-an-api) and [consent flow](https://developers.google.com/identity/sms-retriever/user-consent/request). The real SMS template has not been tested.

**Revisit** Before adding a bank with a different login flow or changing the recognized message format.

**Alternatives** Silent retrieval requires a matching app hash in the bank's message. Inbox access is excessive. A single input would miss the request for individually editable digits.

**Consequences** Android may offer an unrelated incoming code. The user must check the message before sharing it and again before verification. Declining, missing Play services or a template mismatch leaves manual entry and paste available. No SMS or code is saved in snapshots.
