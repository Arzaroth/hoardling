# DEC-20261227-33323a Fortuneo session lifetime

**Kind** ADR

**Status** active

**Who** The maintainer requested bank-controlled expiry and reuse across app locks. The implementer chose a paused native transport and explicit local sign-out.

**When** 2026-12-27

**What** Remove the application reader's five-minute authorization and idle limits. Keep an authorized worker and its cookies in process memory only. Pause dispatch on lock, background or return to the bank picker. Require biometric unlock after lock and an explicit refresh to contact the bank. Prevent results from an interrupted refresh from updating the next visit. End the handle on sign-out, deletion, app teardown, bank rejection, changed accounts or a terminal protocol failure. Keep the existing five-minute limit on individual sign-in prompts and on the Linux keyring slot.

**Why** A local clock cannot establish the bank's actual lifetime. Users should be able to check saved data offline and refresh an existing session without entering credentials again while the bank still accepts it.

**Where** `src/fortuneo/mod.rs#connect`, `src/fortuneo/local.rs#LIMIT`, `bridge/src/live.rs#hoardling_pause`, `app/lib/main.dart#HoardlingApp`, `app/lib/src/engine.dart#FortuneoReader`, `app/lib/src/account.dart#Account`, `app/lib/src/account_page.dart#AccountPage`, `app/lib/src/protection.dart#Access`

**Tests** `src/fortuneo/tests.rs`, `bridge/src/live/tests.rs` and `app/test/personal_test.dart` exercise pause, rejection, cancellation, temporary errors, late results, deletion, explicit sign-out and a simulated day between reads.

**Evidence** The five-minute rule originated with the [Linux probe](DEC-20261220-8c8ff8-local-session.md). No live measurement establishes how long Fortuneo will honor an authenticated connection.

**Revisit** Before supporting persistent sessions, unattended access or more than one live provider.

**Alternatives** Saving cookies would make them survive process loss. Periodic refresh would contact the bank without a user request. Neither is needed.

**Consequences** The native worker retains its last reading and authentication state in memory while the app is locked. The app conceals the UI and clears the snapshot working key outside the sign-in grace period. A request already in flight can finish. No background refresh, replay or automatic sign-in occurs. Local sign-out leaves saved activity intact and does not revoke a remote session.
