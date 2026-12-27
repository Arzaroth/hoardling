# Flutter app

The default demo release shows fictional accounts without internet
permission. A separate [personal build](../decisions/DEC-20261226-582d94-private-reader.md)
uses the Fortuneo website reader. The private app uses `dev.marcdown.hoardling`
and the demo uses `dev.marcdown.hoardling.demo`. Each has its own files
and Keystore namespace. Neither inherits data from the earlier IDs.

## Banking actions

Both flavors can open the [banking demo](../features/native-actions.md).
It creates its own account fixtures and never receives a reader or storage
handle. Closing the workspace discards its state.

**Transfers & cards** opens the [native Fortuneo tools](../../app/lib/src/fortuneo_services.dart)
from the account screen after sign-in. The [reader](../../app/lib/src/engine.dart)
runs the requested service on its current worker. Only the directory version
and local indexes cross back for the [limit check](../../app/lib/src/services.dart).
The amount is compared in integer cents in Flutter. A lock discards the route
and a late response cannot update the next visit. No browser channel remains.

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
a tap. Missing Play services or refusal leaves manual entry available. No inbox permission is requested. The demo has no SMS
listener or Play services dependency.

Run the synthetic parser tests from `app/android` with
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
commands with no idle deadline. The sign-in time and SMS indicator last
only for the current session. `hoardling_pause` gates subsequent requests
while the app is locked. Unlock makes no request. The next explicit refresh
resumes dispatch. `hoardling_close` invalidates the handle on sign-out,
deletion, termination or loss of the connection. The provider checks
the handle before each request. An in-flight request may
finish, but its result cannot update the next visit. The live bridge
blocks transport on non-Android hosts.

## Demo operations

`Account` in Dart holds what one page shows. `NativeEngine` sends a JSON
request on a background isolate, so a slow bank never freezes the screen.
The bridge finds the account's worker thread, which owns the provider and
its connection, and waits for the reply.

| Operation | Effect |
| --- | --- |
| `accounts` | Lists available accounts |
| `connect` | Starts a new connection and drops the previous one |
| `refresh` | Reads the bank once |
| `disconnect` | Drops the connection |
| `demo_next` | Chooses how the next demo refresh ends |

A reply is `done`, `accounts`, `reading` or `error`. Errors keep the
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
  The demo clears a current reading on reconnect.
- The activity view marks card and cash coverage above the list, even when filtered.
- The dragon moves only during a refresh, and stays still with reduced motion.

## Biometric access on Android

From **Demo data**, choose **Protect with biometrics** once both accounts
have loaded. Android asks for a strong biometric to enable storage. Tap
**Lock** or leave the app to hide all pages and payment details. The next
unlock restores the saved readings with their original times. It makes no
refresh request. Only an explicit refresh starts a new demo connection.

The [app lock](../decisions/DEC-20261226-3ac15e-app-unlock.md) applies
even if the bank would accept a refresh without a password. One unlock
covers the current foreground visit. After the app goes into the background,
the next visit requires biometrics again except during the private
sign-in grace period. The lock persists independently of
the saved readings. On upgrade, an existing encrypted copy also activates
the lock. Only explicit deletion resets protection in the demo.

The Android Keystore key requires biometric authorization for each use.
The system prompt authorizes wrapping or unwrapping a random 256-bit data
key. While unlocked, that key lets each successful read replace the local
copy without another prompt. Both operations use AES-GCM. The private
no-backup file contains the wrapping nonce, wrapped key and tag, then a
fresh nonce, encrypted readings and tag. The demo indexes by its stable IDs.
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
`mise run apk` builds the ARM64 demo. `FLAVOR=personal mise run apk`
builds Hoardling Private with internet permission. Set
`TARGET=android-x64` for an emulator. The release build uses the local
debug key and is not for distribution.

## Emulator checks

In the Android 16 x86_64 demo, a simulated fingerprint enabled storage. A new
payment appeared after refresh. A process restart showed the lock screen,
a nonmatching fingerprint kept it locked, and a match restored that payment
with the saved time. Leaving a payment sheet locked the app. Cancelling
the system prompt kept the copy hidden. No real accounts were involved.

The personal APK ran on an x86_64 emulator without enrolled biometrics.
It directed the user to Android Settings and kept sign-in inaccessible.
Synthetic tests cover success, failure and cancellation. A live phone
trial, iOS and the [monthly login requirement](../decisions/DEC-20261226-6c5bd6-biometric-access.md)
remain open.

## Sources

[Build flavors](../../app/android/app/build.gradle.kts),
[personal manifest](../../app/android/app/src/personal/AndroidManifest.xml),
[bank picker](../../app/lib/src/banks.dart),
[OTP fields](../../app/lib/src/otp.dart),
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
[bridge](../../bridge/src/lib.rs), [worker](../../bridge/src/worker.rs),
[messages](../../bridge/src/wire.rs), [demo](../../bridge/src/demo.rs),
[build hook](../../app/hook/build.dart), [Dart engine](../../app/lib/src/engine.dart),
[account state](../../app/lib/src/account.dart), [bridge tests](../../bridge/tests/bridge.rs),
[app tests](../../app/test/app_test.dart) and [design decision](../decisions/DEC-20261225-3c7291-flutter-app.md).
