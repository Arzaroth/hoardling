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

## Building

The build hook compiles `bridge/` with Cargo for Android ARM64, Android
x86_64 and Linux x86_64, which the tests use. Other targets stop with an
error. `mise run apk` builds for ARM64 phones. Set
`TARGET=android-x64` for an emulator. The release build uses the local
debug key and is not for distribution.

## Not there yet

Real providers, prompts for credentials, protected storage, biometric unlock
and iOS. Credentials must not cross the JSON interface as it stands.

## Sources

[Bridge](../../bridge/src/lib.rs), [worker](../../bridge/src/worker.rs),
[messages](../../bridge/src/wire.rs), [demo](../../bridge/src/demo.rs),
[build hook](../../app/hook/build.dart), [Dart engine](../../app/lib/src/engine.dart),
[account state](../../app/lib/src/account.dart), [bridge tests](../../bridge/tests/bridge.rs),
[app tests](../../app/test/app_test.dart) and [design decision](../decisions/DEC-20261225-3c7291-flutter-app.md).
