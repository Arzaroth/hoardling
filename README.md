# Hoardling

<img src="app/assets/dragon.webp" width="160" alt="Hoardling dragon protecting a gold coin">

A local Rust banking library, read-only terminal probe and private Android prototype. Fortuneo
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
Fortuneo EUR accounts through the website sign-in flow.

**This build can send real instructions.** Bank operations have synthetic
tests only. The bank may require its own app for approval. Review the
beneficiary, amount and reference in both apps.

- **Transfers** loads debit accounts, recipients and the limits for the
  selected pair. Choose **New transfer** for an eligible external recipient.
  Select standard, instant or scheduled execution, enter a reference and add
  a transfer purpose if needed. Recurring orders continue until cancelled.
  Instant transfers require a positive eligibility check. Check delivery
  separately from approval. Keep Fortuneo for order changes and cancellation.
- For **Between your Fortuneo accounts**, select a different eligible EUR
  account. Check both account labels and their last four digits at review.
  Standard execution is available for supported pairs. Scheduling requires
  a current account as the source. Fortuneo must confirm ownership and
  limits. This path has synthetic tests only. If approval is unavailable,
  check the original request in Fortuneo before trying again.
- **Beneficiaries** searches owner names, personal labels and BICs. It shows
  activation times in UTC when supplied. Select an active recipient to
  check limits and start a transfer. You can edit the holder name and label.
  Personal labels can include French accents and up to 40 characters.
  The account identifier stays fixed. Review the old and new values.
- **Cards** has status, limits, geographic protection and virtual card
  creation. **My cards** links cards to matching current accounts. **Card
  limits** lists weekly options offered by Fortuneo. Use Fortuneo to request
  a change. Contactless and internet settings depend on the bank form and
  an unambiguous active card. **Manage virtual cards** includes card details,
  individual purchases and permanent deletion. Wait until all purchases
  have been debited before deleting a card.
- In **Cards**, open **Card alerts** to change notifications for all cards.
  Choose one threshold or delivery channel and review it before confirming.
  Setting a threshold alone leaves delivery off on a new alert. Enabling
  delivery first starts at €0. Check the SMS pricing warning.
- **Statements** offers document types for the selected account and up to
  100 results where available. Narrow the date range to find older documents.
- **Direct debit search** can filter by creditor, mandate and whole euros.
- In **Forecast**, inspect upcoming transfers and debits, cheque holds,
  pending card payments and deferred payments by bank accounting date.
  These entries can change before booking.
- Open a payment in recent activity. **Get payment details** appears when
  the current session has a verified card or transfer link. Bank details
  are fetched on demand and stay out of the saved balance.
- **More** includes **Approval status**, **Inbox**, **Write to Fortuneo**,
  **Alert thresholds**, **Statements**, scheduled orders, direct debits,
  account details and **Export history**. Downloaded statements and ZIP files
  are outside the app lock. Choose a private destination.
- **Inbox** shows Fortuneo’s tags, total messages, page count and unread count
  when available. Choose **Unread only** to see how many messages still need
  attention. Open a message to save a supported attachment or review a
  deletion. The downloaded copy stays outside the app lock.
- **Write to Fortuneo** supports PDF, JPEG, PNG, BMP and TIFF files when the
  bank enables uploads. Choose up to 10 MiB in total. Review the message and
  the new filenames before tapping **Send message**. Fortuneo may receive
  an upload even if the final send fails. Check with the bank before retrying.
- Open **Pending requests** to read the bank's instructions. **Reply to
  request** is available for requests marked as missing documents.
- In **Activity**, search by label, category or type. Fresh activity also
  supports original bank references and simplified labels. Open a row
  marked **Fortuneo notice** to read the warning. Search for "pending"
  to find upcoming entries marked by Fortuneo. Open **More** then
  **Approval devices** to see registered devices and pending enrollment.
- In **More**, choose **Search bank history**, select a date range and tap
  **Load activity**. Filter by label, date, debits or credits. This uses the
  selected EUR current account and adds nothing to the saved balance.
- When Fortuneo asks to unlock a statement, check that the six-digit code is
  for document access. After verification, tap the statement again to save it.
- In **Beneficiaries** or **Transfers**, choose an entry and tap **Check
  beneficiary name**. For an eligible close match, **Review suggested name**
  shows the old and new names and masked IBAN. **Replace name** updates the
  saved beneficiary. Starting a transfer requires a separate review.
- In **More**, **Account details** shows separate balances under Fortuneo’s own
  labels. Search reports with multiple entries by name, last four digits or
  displayed amount. Virtual cards show the source card ending when available.
- In **More**, open **Virtual card activity** and tap **Card purchases**
  for a linked transaction. The initial amount less the returned purchases
  gives the estimated remainder. Check **Virtual cards** for Fortuneo’s
  current available amount on an active card.
- In **Activity**, open a transfer and select **Get payment details**.
  **Download transfer receipt** appears only for a recognized bank link.
  Review the payment and tap **Request PDF**. Keep the screen open while
  Fortuneo prepares the file. The Android picker saves it outside the lock.
  Receipt links have only been exercised with synthetic responses.
- If **Check this transfer** appears, read Fortuneo's reason and compare the
  reviewed details with the bank before clearing the warning. A possible
  duplicate may already exist. Hoardling never forces another transfer.
- If Fortuneo offers operation approval by SMS alone, check the masked
  number and the operation, then tap **Send code**. Enter the separate
  operation code manually. Check the SMS against the review before tapping
  **Approve operation**. Never use your sign-in code. No code is resent
  automatically. If the result is unclear, check directly with Fortuneo.
- In **Approval status**, tap **Check status**. If the approval is still
  pending, **Withdraw pending approval** opens a separate confirmation.
  Check the result in Fortuneo before clearing the warning. Withdrawal
  cannot reverse a payment or cancel a scheduled order.
- After approval, open **More** then **Approval status** and check the
  original request. **Reviewed transfer** shows your instructions. For an
  approved standard or scheduled order, **Check order status** requests its
  bank status. This lookup is experimental. Approval and order status cannot
  establish that the beneficiary has received the funds.
  Verify the result in Fortuneo before clearing the warning. If the session
  ended, Hoardling cannot retrieve the original operation again.

The [native feature list](brain/features/native-actions.md) describes the
remaining gaps. Keep Fortuneo available for unsupported actions and recovery.

On a trusted ARM64 phone with a strong biometric enrolled, install the
personal build only if your bank permits this use. The APK uses your
local debug signing key. Keep it private. After [setup](#build-and-test),
with the Android SDK, NDK 28.2 and `ANDROID_HOME` available, run

```sh
mise run apk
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
   time and whether it used SMS. When Fortuneo provides a session duration,
   the app shows an estimated end time and warns two minutes beforehand.
   You can still refresh after that time. Locking or switching apps pauses the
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
