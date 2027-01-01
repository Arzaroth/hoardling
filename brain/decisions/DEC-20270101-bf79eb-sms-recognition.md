# DEC-20270101-bf79eb Sign-in SMS recognition

**Kind** Rule

**Status** active

**Who** The owner reported blank fields during an authorized Fortuneo sign-in.

**When** 2027-01-01

**What** Recognize French identity verification as a sign-in indicator within the existing automatic SMS window. Keep sender, purpose, single-code and explicit submission checks. Indicate the first mismatch without ending the wait or displaying message contents.

**Why** Login wording alone misses identity verification. Blank fields gave no indication of whether a broadcast reached the receiver.

**Where** `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/AutomaticSms.kt`, `app/android/app/src/personal/kotlin/dev/marcdown/hoardling/FortuneoCode.kt`, `app/lib/src/otp.dart`

**Tests** `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/FortuneoCodeTest.kt`, `app/android/app/src/testPersonal/kotlin/dev/marcdown/hoardling/AutomaticSmsTest.kt` and `app/test/personal_test.dart` exercise recognition, mismatches and manual verification.

**Evidence** A synthetic identity check failed on the prior parser. Delivery tests use invented multipart messages.

**Revisit** If the bank changes its sign-in flow or Android restricts delivery.
