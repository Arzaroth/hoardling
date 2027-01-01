# Flutter app

The [private reader](../decisions/DEC-20261226-582d94-private-reader.md)
uses the Fortuneo website sign-in. Its package is `dev.marcdown.hoardling`.
Only configured banks appear and only their saved readings are restored.
The Keystore alias stays unchanged to preserve existing encrypted readings.

The [amount and date formatters](../../app/lib/src/format.dart) use
[French banking conventions](../decisions/DEC-20270101-89a26c-banking-formats.md).
Amounts keep their exact minor units. English date pickers start on Monday
and use day, month, year order. Scheduled requests retain ISO calendar dates.

## Banking actions

**Transfers**, **Beneficiaries** and **Cards** open the
[native Fortuneo tools](../../app/lib/src/fortuneo_services.dart).
Each service requires a bank session. Cards checks the selected current
account and shows the reply or a retry. The other screens load the directory,
identify partial results and allow searching. The [reader](../../app/lib/src/engine.dart)
runs the requested service on its current worker. Only the directory version
and local indexes cross back for the [limit check](../../app/lib/src/services.dart).
The amount is compared in integer cents in Flutter. A lock discards the route
and a late response cannot update the next visit. No browser channel remains.

The inbox shows the bank’s message tags in both the list and the detail view.
Opening a message can change the unread count. Returning to the list clears
old totals and reloads the current page with the same unread filter.

The [service screens](../../app/lib/src/workflow.dart) bind taps to original
row positions even after filtering. The [operation screen](../../app/lib/src/operation.dart)
shows the reviewed values before requesting a transfer or virtual card. Android
records one unresolved flag before submission. Open **More** then **Approval status**
after unlocking. A status request cannot initiate another operation. The owner
clears the flag after checking Fortuneo. Closing the bank session loses the
operation reference. Card details appear on demand, disappear on loss of focus or
after 30 seconds and stay out of the balance cache. Export writes the history ZIP or cleared statement PDF only to
a destination chosen through the Android document picker. The resulting copy
is outside the app lock.

Operation SMS uses separate confirmation dialogs for delivery and approval.
Six manually entered digits stay out of automatic SMS reading and keyboard
autofill. Losing focus clears the fields and invalidates a visible confirmation.
The review includes the exact operation and the bank's masked phone number.

Activity includes pending markers and category labels when provided.
Search includes the transaction type. The detail sheet calls a pending
date a transaction date and makes no claim that payment has settled.
**Approval devices** shows registration details outside the saved reading.

**Search bank history** loads the selected range on demand and filters rows
locally. A date change clears the result. The statement dialog uses six OTP
fields without automatic SMS consent and requires a separate verification
tap. A successful code leaves the file picker closed until another selection.

Search includes beneficiary owner, personal label and BIC. Activation times
use UTC. Filtered entries keep their bank indices. Both the transfer and
beneficiary views can open the same editor. Its optional personal label accepts
up to 40 characters, including French accents. Account holder names keep the
separate 70-character rule. The card limit panel expands
bank options locally and offers no submission.

The [attachment picker](../../app/android/app/src/main/kotlin/dev/marcdown/hoardling/AttachmentPicker.kt)
uses Android document intents with a 10 MiB combined limit. The picker
returns bytes and a display name to the editor. It never keeps URI grants.
Review lists each file and its outgoing generic name. Cancelling discards
the review. Downloaded attachments use the Android save picker, and the user
decides where to keep them. The file remains outside biometric protection.

The beneficiary name dialog compares the current and suggested names beside
the masked IBAN. The screen sends only a review number after confirmation,
clears the selection and reloads the directory on success.

Payment details can offer a receipt review. Confirmation requests the
document once and checks at 1.5 second intervals while the same payment
remains open in the foreground. The Android document picker uses a generic
PDF filename. The bytes are cleared after handing them to the picker.

The virtual activity report and active card manager share a purchase
dialog. The initial amount, purchase total and calculated remainder appear
when the service supplies a starting amount. An empty list clears totals.

Internal recipients show a Fortuneo account label. The transfer screen
uses eligible execution types from the reader and displays the masked
account endings in the review. Beneficiary verification is available only
for external recipients. Flutter cannot choose the provider or account IDs.

Transaction search includes live original references and simplified labels.
A card notice appears in the activity list and opens with the transaction.
These extra strings do not enter the protected snapshot.

The transfer notice screen displays the local explanation and reviewed
summary. There is no approval reference to query. The account holder can
clear the warning only after confirming an independent check with Fortuneo.

The transfer editor shows the timing options with usable limits for the
selected recipient. A schedule needs a date and shows the recurrence in the
review. Reopening the beneficiary list after editing refreshes the directory.
The virtual card manager hides revealed numbers on loss of focus and requires
a separate permanent deletion confirmation.

## Personal build

First use requires a strong biometric to protect an empty snapshot.
The [bank picker](../decisions/DEC-20261227-b18507-bank-picker-and-sms.md)
lists the registered readers after setup or a full unlock. Selecting a
bank opens its locally saved reading by bank ID. Fortuneo is the only
live option. **Sign in to Fortuneo** starts a connection. Pulling down
cannot start one. Back and lock pause requests. Lock discards the
navigator. **Sign out** ends the local connection and keeps saved data.
Deleting saved data ends the connection and returns to setup.

The account selector switches between products in one complete reading.
Products of the same kind use ordinal labels. A month filter appears
when multiple periods are present. Both work offline. Raw account IDs
stay in Rust. A saved reading from an older build defaults to one current
account. See the [portfolio contract](read-engine.md).

By default, **Request one SMS** confirms delivery to Rust without
starting a listener. The first field accepts a whole-code autofill
suggestion. All six fields advertise their Android SMS digit positions.
Suggestions depend on the phone's keyboard and autofill service.

The [optional SMS consent flow](../decisions/DEC-20261227-66f497-optional-sms-consent.md)
starts only if the user turns on **Fill from SMS** before requesting the
message. The switch resets for each request. In this mode, the private
build starts Android SMS User Consent before confirming delivery to Rust.
The consent dialog can open only during code entry. Android shares one
approved message with Kotlin.
Kotlin looks for one six-digit candidate, accepting spaces and dashes,
without requiring the bank name or fixed login wording. Ambiguous codes
and known payment or recipient wording result in a fixed failure indicator.
Flutter shows whether it filled the fields. Consent does not establish
the sender or purpose. Check both before allowing access and verifying.
The six masked fields accept typing, paste and platform autofill. A late
consent result cannot replace manual input. Verification always requires
a tap. Missing Play services or refusal leaves manual entry available. No inbox permission is requested.

**Autofill future sign-ins** is a [separate opt-in](../decisions/DEC-20261230-48eefe-sign-in-sms-autofill.md)
on the Fortuneo sign-in sheet. Only this choice requests Android RECEIVE_SMS.
The app remembers a boolean and checks that permission is still granted.
Disabling the option or deleting saved data clears the choice. If the
installer blocks permission, the user can still use one-message sharing.

For automatic fill, Kotlin registers a receiver just before Rust requests
the sign-in message. The broadcaster must hold BROADCAST_SMS. The receiver
accepts a Fortuneo sender or a short number with Fortuneo in the body,
requires sign-in or [identity verification wording](../decisions/DEC-20270101-bf79eb-sms-recognition.md)
and rejects known unrelated operations. A fixed mismatch notice tells the
user that an SMS arrived. The receiver continues waiting for a match.
It joins same-sender parts and keeps only one matching code until Flutter
asks for it. No SMS body crosses the channel. The receiver stops on a match,
manual input, cancellation, activity stop, or after two minutes. Keyboard
suggestions and manual entry remain available. No SMS receiver is declared
in the manifest. No automatic mode is used for payment or document prompts.

Run the synthetic Android tests from `app/android` with
`mise x -- ./gradlew :app:testPersonalDebugUnitTest -Ptarget-platform=android-arm64`
after setting up the Android build.

The [password manager flow](../decisions/DEC-20261226-3c220b-sign-in-resume.md)
groups the customer ID and password so Android can fill both in one
operation. Tapping **Sign in** supplies the ID to Rust. Flutter passes
the password only if the next prompt on that handle requests it.

Backgrounding normally locks the app and pauses bank requests. During a private sign-in prompt,
Flutter hides the navigator, blocks submission and keeps the form mounted.
This preserves the Android autofill connection. The [sign-in grace period](../decisions/DEC-20261227-91fe37-sign-in-grace-and-sms.md)
allows a return from any app in under 30 seconds with the screen on
and the device unlocked. Android checks elapsed time on return, even if
the expiry callback was delayed. Screen off, expiry or a failed check
requires another biometric unlock. Returning never submits an answer.
The draft stays in memory. Cancellation, process loss or five minutes
from opening that prompt discards it. Returning cannot extend the deadline.
Leaving during incomplete authentication cancels that attempt.

The native worker drives the existing [website protocol](connectors.md).
`hoardling_open` allocates a new handle. An isolate waits in `hoardling_next`
for a prompt, completion, reading or fixed error. A prompt accepts one
answer through `hoardling_answer`. Flutter copies the UTF-8 bytes directly
to native memory and clears both byte buffers after Rust takes a zeroizing
copy. The JSON channel never carries answers. The UI masks input and
cancels the autofill context on disposal. Managed strings, keyboard and
system input handling remain outside the buffer wipe.

A refresh cannot ask for input. An authenticated worker waits for explicit
commands with no idle deadline. The sign-in time, estimated end and SMS indicator
last only for the current session. When Fortuneo includes a duration, the
header shows the estimated local end time, a warning two minutes before it
and a reminder to check the session by refreshing afterwards. These
timers change the display only. `hoardling_pause` gates subsequent requests
while the app is locked. Unlock makes no request. The next explicit refresh
resumes dispatch. `hoardling_close` invalidates the handle on sign-out,
deletion, termination or loss of the connection. The provider checks
the handle before each request. An in-flight request may
finish, but its result cannot update the next visit. The live bridge
blocks transport on non-Android hosts.

## Account readings

Errors keep the
[engine's four kinds](read-engine.md). The account reference stays in Rust.
Amounts are integer minor units. A date is either the bank's ISO text or
Unix milliseconds. For ISO text the app shows the bank's calendar day and
ignores the offset.

## What the screen promises

- The time shown is when the phone received the reading.
- A failed refresh keeps the previous balance, payments and time, and says so.
- `unavailable` offers another refresh. Any other error waits for the user
  to sign in again. The app never does that on its own.
- Personal mode distinguishes a saved copy from the active session and
  **Previous sign-in** data. The app never merges readings across sessions.
- The activity view marks card and cash coverage above the list, even when filtered.
- Activity search is local and resets with a changed reading.
- The [engraved seal](../../app/lib/src/dragon.dart) honors reduced motion.
- **More** opens the [service reports](../../src/fortuneo/reports.rs).
  Cards also links to card and virtual card lists and virtual card purchases.
  Each report is requested separately and discarded on lock. Account details
  cover visible unrestricted products. They are separate from balance history.
  Multi-entry reports support local filtering by label, ending, fields and
  formatted amount. Refresh clears the filter. Selecting a filtered purchase
  uses the original row's opaque selection.
- The [design guide](../../DESIGN.md) records the approved visual direction.
  Both the Android foreground and the in-app emblem use the owner's requested
  ImageGen artwork of a curled dragon with a coin. Flutter draws the surrounding
  rosette with paths.

## Biometric access on Android

Choose **Protect with biometrics** on first use. Tap
**Lock** or leave the app to hide all pages and payment details. The next
unlock restores the saved readings with their original times. It makes no
refresh request.

The [app lock](../decisions/DEC-20261226-3ac15e-app-unlock.md) applies
even if the bank would accept a refresh without a password. One unlock
covers the current foreground visit. After the app goes into the background,
the next visit requires biometrics again except during the private
sign-in grace period. The lock persists independently of
the saved readings. On upgrade, an existing encrypted copy also activates
the lock. Only explicit deletion resets protection.

The Android Keystore key requires biometric authorization for each use.
The system prompt authorizes wrapping or unwrapping a random 256-bit data
key. While unlocked, that key lets each successful read replace the local
copy without another prompt. Both operations use AES-GCM. The private
no-backup file contains the wrapping nonce, wrapped key and tag, then a
fresh nonce, encrypted readings and tag.
Personal mode uses a single `fortuneo` slot for the last reading on this
installation. That slot makes no claim about account identity. No login details or sessions enter the file.

Android cancels any pending biometric prompt and clears the working
key on stop, except for a short return during private sign-in. The key
can be used to save a reading only when the activity is visible. Flutter hides all account views and ignores late bank replies. Cancellation
leaves the copy locked. If enrollment changes or the file fails authentication,
**Delete saved data** removes the key and file after confirmation. The
window blocks screenshots and recent-app previews. This does not guarantee
erasure of managed memory.

## Building

The build hook compiles `bridge/` with Cargo for Android ARM64, Android
x86_64 and Linux x86_64, which the tests use. Other targets stop with an
error. The hook copies the library to its own output directory so a cached
Flutter build still has its input after Cargo artifacts are cleaned.
`mise run apk` builds Hoardling Private for ARM64 with internet and optional incoming SMS permissions. Set
`TARGET=android-x64` for an emulator. The release build uses the local
debug key and is not for distribution.

## Emulator checks

The personal APK ran on an x86_64 emulator without enrolled biometrics.
It directed the user to Android Settings and kept sign-in inaccessible.
Synthetic tests cover success, failure and cancellation. A live phone
trial, iOS and the [monthly login requirement](../decisions/DEC-20261226-6c5bd6-biometric-access.md)
remain open.

A pending approval offers withdrawal only after a status check. Confirmation
shows the reviewed instructions. The local warning survives cancellation
or expiry until the owner checks the operation and acknowledges the result.

## Activity details

In Forecast, filtered selections retain their original positions for
the session lookup. Pending card details and deferred purchases appear
in a sheet. The payment sheet can request booked details only for the
latest live reading. The worker sends a capability flag without a link.
The flag and the fetched details are omitted from saved data.

## Notification and search controls

The card alert sheet offers one change at a time. Review shows the old and
new settings for all cards, including any applicable SMS warning. Statement
type changes repeat the date search. Selecting a different creditor clears
the mandate. Clearing direct debit filters repeats the unrestricted search.

## Sources

[Build flavors](../../app/android/app/build.gradle.kts),
[personal manifest](../../app/android/app/src/personal/AndroidManifest.xml),
[bank picker](../../app/lib/src/banks.dart),
[OTP fields](../../app/lib/src/otp.dart),
[Automatic SMS](../../app/android/app/src/personal/kotlin/dev/marcdown/hoardling/AutomaticSms.kt),
[SMS consent](../../app/android/app/src/personal/kotlin/dev/marcdown/hoardling/SmsConsent.kt),
[private prompts](../../app/lib/src/sign_in.dart),
[live worker](../../bridge/src/live.rs),
[worker tests](../../bridge/src/live/tests.rs),
[personal tests](../../app/test/personal_test.dart),
[Android storage](../../app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt),
[return deadline](../../app/android/app/src/main/kotlin/dev/marcdown/hoardling/SignInGrace.kt),
[message parser](../../app/android/app/src/personal/kotlin/dev/marcdown/hoardling/FortuneoCode.kt),
[lock state](../../app/lib/src/protection.dart),
[protection tests](../../app/test/protection_test.dart),
[bridge](../../bridge/src/lib.rs), [messages](../../bridge/src/wire.rs),
[build hook](../../app/hook/build.dart), [Dart engine](../../app/lib/src/engine.dart),
[account state](../../app/lib/src/account.dart), [bridge tests](../../bridge/tests/bridge.rs),
[app tests](../../app/test/app_test.dart) and [design decision](../decisions/DEC-20261225-3c7291-flutter-app.md).
