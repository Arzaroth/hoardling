# Hoardling

<img src="icon.svg" width="220" alt="A sleeping dragon guarding its coins">

A local, read-only Rust banking library, terminal probe and Android prototype. Fortuneo
is the first live [provider](brain/architecture/providers.md).
The probe runs in a Linux terminal. It needs no browser, Woob installation,
account aggregator or Hoardling server.

**Experimental.** Private Fortuneo runs verified the expected EUR balance,
two matching history reads and reuse in a separate process. These runs
preceded the provider refactor, which has been tested offline. The
Fortuneo provider uses the customer website’s protocol. Fortuneo may change it, require
additional verification or reject the session. This project has no
established personal API entitlement. The [web client review](brain/architecture/fortuneo-web.md)
describes the differences between the current interfaces and this probe.

## Application library

The [read engine](brain/architecture/read-engine.md) exposes a portfolio
of accounts, balances and available activity. Sign-in is explicit. Refresh uses the
active session without prompting. The last successful reading stays in
memory until disconnect or drop. Android can save an encrypted copy of the last successful reading.

## Hoardling Private for Android

This separate [Flutter prototype](brain/architecture/flutter-app.md) reads
Fortuneo EUR accounts through the website sign-in flow. Live access is read-only.

After signing in, tap **Transfers & cards**. Choose **Load accounts and
beneficiaries**, select a debit account, then search or tap a recipient.
This reads the limits for that pair. Enter an amount to compare it locally
with the standard, instant and scheduled limits the bank returned. This
does not verify a payee or guarantee a transfer. For a current account,
**Check card status** asks whether the bank reports an active card.

The [native reads](brain/features/native-actions.md) use the signed-in session.
They have synthetic tests and still need live confirmation. Nothing opens in
a browser. Sending or scheduling money, changing beneficiaries or card settings,
and issuing virtual cards remain unavailable. Keep Fortuneo for those operations.

Choose **Banking demo** on the bank picker or under **Demo data** in the
offline build to try the [native actions](brain/features/native-actions.md).
These accounts are fictional. Use **People** to manage beneficiaries,
**Transfers** to send a demo payment and **Scheduled** to manage future
orders. Use **Cards** for limits, online payments, temporary locks and
single-use virtual cards. **Next day** advances the simulation. Leaving
the workspace resets it.

On a trusted ARM64 phone with a strong biometric enrolled, install the
personal build only if your bank permits this use. The APK uses your
local debug signing key. Keep it private. After [setup](#build-and-test),
with the Android SDK, NDK 28.2 and `ANDROID_HOME` available, run

```sh
FLAVOR=personal mise run apk
adb install -r app/build/app/outputs/flutter-apk/app-personal-release.apk
```

The private package is `dev.marcdown.hoardling`. Android installs it
alongside the previous prototype. Open the new installation from the
installer and set up biometrics again. The old encrypted data stays in
the old app. Password managers may need to associate the login with
the new package.

1. Open **Hoardling Private** and select **Protect with biometrics**.
   This sets up encrypted storage. No bank request has been made yet.
2. Choose **Fortuneo**, the only bank available so far. The bank opens
   offline. Tap **Sign in to Fortuneo**. Fill the customer ID and password together
   and tap **Sign in**. You can switch to a password manager or Messages
   while a prompt is open. Return within 30 seconds with the screen on
   to continue without another biometric prompt. This applies to any app
   switch during sign-in. After that, unlock to finish the same prompt.
   Each prompt expires after five minutes. **Cancel
   sign-in** discards it immediately.
3. If prompted, tap **Request one SMS** only for your own sign-in.
   Use a code suggestion if your phone offers one, or paste or type the
   six digits. Hoardling does not request SMS access by default.
   To use Google's one-message prompt, turn on **Fill from SMS** before
   requesting the code. Check it is for this Fortuneo sign-in before
   allowing access. This choice applies to one request.
   Tap **Verify sign-in** to submit. Cancel on any unexpected request,
   payment or recipient. Never share credentials, codes or account data.
4. Compare each balance and receipt time with the bank before relying on
   it. Use the account selector to switch products. Current and savings
   accounts request activity. The paged view can return up to 64 pages
   of card and ATM activity. The list view covers what the bank supplies.
   Use **All months** to filter a multi-month reading. Other supported
   groups show balances or mortgage principal only.
5. Tap **Refresh** or pull down while connected. The app shows the sign-in
   time and whether it used SMS. Locking or switching apps pauses the
   connection. The app keeps the session only in memory and sends no
   keepalive requests. Fortuneo can reject it at any time.
6. Unlock offline to see the last successful reading and its original time.
   **Refresh** tries the existing session. A refusal, account change or
   app restart can require a new sign-in. A successful read replaces the
   previous portfolio in full. An incomplete read keeps the last snapshot.
7. **Sign out** ends local session reuse while keeping the saved reading.
   Use **Delete saved data** on the lock screen before changing users.

Hoardling stores no customer ID, password, SMS code or session in its
encrypted copy. Input still passes through Android, Flutter and Rust.

## Offline Android demo

The [demo](brain/architecture/flutter-app.md) runs on that engine
with invented accounts. It has no internet permission and never asks for
bank details. Tap **Demo data** to see a bank outage or an expired session.

Choose **Protect with biometrics** there to encrypt the last readings on
this device. Tap **Lock** or leave the app, then unlock to see the saved
copy and its original time. With protection enabled, a valid bank session
never skips the app lock. **Delete saved data** turns off protection and
starts a fresh demo. This does not extend any bank session.

Building needs the Android SDK, NDK 28.2 and `ANDROID_HOME`. After setup run

```sh
mise run apk
adb install -r app/build/app/outputs/flutter-apk/app-demo-release.apk
```

For an x86_64 emulator use `TARGET=android-x64 mise run apk`.

## Private trial

Only proceed on a machine you trust, in a private, unrecorded terminal,
if your bank permits this use. The Rust process will handle your credentials.
The command makes live requests. Sign-in may prompt a bank notification.
Stop on any unexpected request or rejection. Never approve a payment or
recipient change for this test.

```sh
./probe --live fortuneo --verify-balance
```

The client checks the site configuration and authorization response before
asking for the customer ID and password. **The customer ID and SMS code
are visible as you type.** The probe tries to clear each line after Enter.
A terminal recording can still capture both. The password, SMS confirmation
and expected balance stay hidden. Empty input cancels.

The probe submits the password once. If Fortuneo offers one usable SMS destination
for this sign-in, type `yes` at the hidden confirmation prompt to request
one SMS. Check that the message refers to the sign-in you just initiated.
Enter the digits only at the separate SMS prompt. Press Enter on
an empty line to cancel. A request already sent cannot be recalled.

The probe never resends a message or retries a code. A second challenge,
an unrecognized response or a refusal ends the session. A 403 alone does
not tell you whether the password was accepted. Check access directly with
the bank before trying again. Never share codes or authorization data.

An HTTP 2xx after SMS entry still requires a valid authorization callback.
If it is missing, the probe reports the status and a fixed description of
the response. It never prints the bank’s reply.

After a first read, enter the expected balance privately, for example
`1234,56`. This comparison stays local. Omit `--verify-balance` to skip it.
The probe repeats the read in the same session and reports agreement and a
row count. Pending transactions may be included.

The probe uses only the modern account list. It requires one current account
with a complete EUR balance. First-time setup or a required legacy handoff
ends the run. The bank selects the history format. In the paged format,
the probe compares the card and ATM view, up to 16 pages per read. An
unfinished read stops the comparison. Agreement covers the returned rows
only, and other transaction types may be absent.

If a run fails, only the stage, HTTP status and fixed error message are
useful for diagnosis. Keep credentials, bank messages, account details,
screenshots and request traces private. See [interpreting results](brain/features/session.md).

## Reuse a session on Linux

Run the following command on each attempt to opt in.

```sh
./probe --live fortuneo --session --verify-balance
```

The first run signs in normally. Later runs in the same Linux session
can reuse eligible cookies for up to five minutes from sign-in. Fortuneo
may expire them earlier. Reuse never extends the deadline. Each run
still fetches fresh data and asks for the expected balance if requested.
If the probe cannot interpret a successful account or history reply, it
still tries to save the session. A rejected session stops without a
second sign-in.

The Linux session keyring can be shared with other local processes.
Only use this on a trusted machine. The probe saves no password, SMS
code, balance or transaction history. Without `--session` it ignores
the keyring. To clear the local copy without contacting the bank, run
`./probe --forget-session fortuneo`. The unqualified command still works
when only one provider supports saved sessions. This does not sign you
out at Fortuneo.

## Build and test

Install rustup, a C toolchain and [mise](https://mise.jdx.dev), which provides
Flutter and Java. Setup fetches locked Cargo and Dart dependencies.
The launcher builds offline. For a fresh checkout run

```sh
mise trust
mise install
mise run setup
./probe --help
```

Repository checks use mise and Python. Automated tests only use synthetic
inputs. On Linux with user namespaces enabled, run the suite with only the
loopback interface as follows.

```sh
mise trust
mise install
mise run setup
cargo install cargo-llvm-cov --version 0.9.1 --locked
mise run check
unshare -rn sh -c 'ip link set lo up && .repo/test'
mise run audit
```

The coverage floor is 98% of application lines in Rust and in Dart. Run the audit on clean,
committed history. Keep the project private. Licensing is undecided.

[Design and clean-room process](brain/architecture/connectors.md) · [Roadmap](ROADMAP.md) · [Open items](TODO.md)
