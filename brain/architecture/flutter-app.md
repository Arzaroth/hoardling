# Flutter app

The Android app shows fictional accounts read through the Rust engine. It
has no internet permission and cannot reach a bank.

## From tap to bank thread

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
- Reconnecting clears the old reading, because references do not carry over.
- The end of the list says whether the bank returned cards and cash only.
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
the next visit requires biometrics again. The lock persists independently of
the saved readings. On upgrade, an existing encrypted copy also activates
the lock. Only explicit deletion resets protection in the demo.

The Android Keystore key requires biometric authorization for each use.
The system prompt authorizes wrapping or unwrapping a random 256-bit data
key. While unlocked, that key lets each successful read replace the local
copy without another prompt. Both operations use AES-GCM. The private
no-backup file contains the wrapping nonce, wrapped key and tag, then a
fresh nonce, encrypted readings and tag. Only the demo's stable IDs index
the readings. No login details or sessions enter the file.

Android cancels the prompt and clears the working key when the activity
stops. Flutter drops account views and ignores late replies. Cancellation
leaves the copy locked. If enrollment changes or the file fails authentication,
**Delete saved data** removes the key and file after confirmation. The
window blocks screenshots and recent-app previews. This does not guarantee
erasure of managed memory.

## Building

The build hook compiles `bridge/` with Cargo for Android ARM64, Android
x86_64 and Linux x86_64, which the tests use. Other targets stop with an
error. The hook copies the library to its own output directory so a cached
Flutter build still has its input after Cargo artifacts are cleaned.
`mise run apk` builds for ARM64 phones. Set
`TARGET=android-x64` for an emulator. The release build uses the local
debug key and is not for distribution.

## Emulator checks

On Android 16 x86_64, a simulated fingerprint enabled storage. A new
payment appeared after refresh. A process restart showed the lock screen,
a nonmatching fingerprint kept it locked, and a match restored that payment
with the saved time. Leaving a payment sheet locked the app. Cancelling
the system prompt kept the copy hidden. No real accounts were involved.

## Not there yet

Real providers, prompts for credentials and iOS. Credentials must not cross
the JSON interface as it stands. The [monthly login requirement](../decisions/DEC-20261226-6c5bd6-biometric-access.md)
applies to fresh reads. The offline demo cannot verify it.

## Sources

[Android storage](../../app/android/app/src/main/kotlin/io/github/arzaroth/hoardling/SnapshotStore.kt),
[lock state](../../app/lib/src/protection.dart),
[protection tests](../../app/test/protection_test.dart),
[bridge](../../bridge/src/lib.rs), [worker](../../bridge/src/worker.rs),
[messages](../../bridge/src/wire.rs), [demo](../../bridge/src/demo.rs),
[build hook](../../app/hook/build.dart), [Dart engine](../../app/lib/src/engine.dart),
[account state](../../app/lib/src/account.dart), [bridge tests](../../bridge/tests/bridge.rs),
[app tests](../../app/test/app_test.dart) and [design decision](../decisions/DEC-20261225-3c7291-flutter-app.md).
