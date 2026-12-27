# DEC-20261227-66f497 Optional SMS consent

**Kind** ADR

**Status** active

**Who** The maintainer requested fewer prompts when receiving sign-in codes. The implementer chose Android autofill by default and optional consent for one message per request.

**When** 2026-12-27

**What** Start each sign-in SMS request with Fill from SMS off. With it off, skip the app's SMS listener and consent flow completely. Offer a whole-code autofill hint on the first field and Android position hints on all six. Accept suggestions, manual entry and paste. If the user selects Fill from SMS before requesting a code, start the existing listener for that request only. Verification remains explicit.

**Why** The sender controls the SMS body and silent retrieval requires an identifier for the receiving app. An autofill service can skip code suggestions while an app is already listening. Keeping the two paths separate removes unsolicited prompts without granting inbox access.

**Where** `app/lib/src/engine.dart#FortuneoReader`, `app/lib/src/home.dart#Home`, `app/lib/src/sign_in.dart#askSignIn`, `app/lib/src/otp.dart#OtpFields`

**Tests** `app/test/personal_test.dart` delivers whole and split codes over Flutter's platform autofill channel, checks that no SMS method runs by default, exercises the consent fallback and checks that the choice resets.

**Evidence** [Google's API comparison](https://developers.google.com/identity/sms-retriever/choose-an-api), [autofill service request detection](https://developers.google.com/android/reference/com/google/android/gms/auth/api/phone/SmsCodeAutofillClient) and [Android OTP hints](https://developer.android.com/reference/androidx/autofill/HintConstants).

**Revisit** If the bank supports app-specific SMS delivery or a device's autofill service cannot handle six fields.

**Alternatives** Asking for approval after the message arrives still requires starting a listener before delivery. Retaining consent across requests is unsupported by SMS User Consent.

**Consequences** The keyboard or autofill provider decides whether to offer a suggestion. The user can always paste or type the code. Consent must be chosen before requesting the SMS because the listener only handles incoming messages. No extra permission or saved preference is needed.
