# Changelog

## Unreleased

- Show Fortuneo’s estimated session end and a two-minute warning. Refresh stays available until Fortuneo rejects the session.
- Search reports on the phone and see account balance types and source card endings in virtual card activity.

- Accept French accents and supported punctuation in beneficiary labels, including labels that take more than 40 bytes to encode.

- Show Fortuneo’s message tags and unread count across inbox pages.

- Search live transactions by their original references and simplified labels. Read Fortuneo card notices in payment details.

- Review transfers between eligible Fortuneo current and savings accounts. Verify both accounts again before submitting. Tested offline only.

- Open per-card purchases from virtual card activity, see spending totals and recognize empty virtual card lists.

- Request transfer receipt PDFs for supported bank links and choose a private Android save location. The flow has offline tests only.

- Explain five transfer validation responses, including duplicate warnings and missing payment purposes. Keep manual reconciliation in place.

- Review Fortuneo’s suggested beneficiary name after a close match. Confirm the change separately and check the refreshed directory.

- Prefer Fortuneo’s app approval when offered. Support separate, manually confirmed SMS challenges for transfers and virtual cards.

- Inspect upcoming transfers, direct debits, cheque holds, card authorizations and deferred purchases from Forecast.
- Request merchant and transfer details for supported activity without saving bank links or counterparties.

- Withdraw a pending approval after a fresh check and distinguish cancelled and expired approval requests.

- Set up card notifications and change thresholds, push, email or SMS with a separate confirmation.
- Search up to 100 statements by document type and filter direct debits by creditor, mandate or amount.

- Download supported inbox attachments, review individual message deletions and respond to pending document requests.
- Attach up to 10 MiB of PDF or image files to a reviewed contact message when Fortuneo enables uploads.

- Search by beneficiary holder, nickname or BIC. Check activation and read the bank's limit notice before approving a transfer.
- Inspect linked accounts, service eligibility and weekly card limit choices.
- Reopen reviewed instructions and check an approved order's reported status within the same session.

- Show pending activity, search by bank category or transaction type and list enrolled approval devices.

- Search older EUR current account activity by date and label. Filter debits and credits without saving an archive.
- Verify a protected statement with its own six-digit code and select it again to download.

- Save a statement PDF through the Android picker when Fortuneo clears the selected document.

- Add scheduling and four recurring intervals, instant eligibility and delivery checks, transfer purposes, beneficiary edits, card controls and virtual card management. These private actions are tested offline only.

- Add reviewed standard transfers and Fortuneo virtual card requests, bank approval status and a persistent unresolved-operation warning. These actions can send real requests. Tests used synthetic inputs only.
- Read and send messages, adjust geographic protection and alert thresholds, search statements, inspect orders and direct debits, reveal the selected IBAN and export bank history.

- Redesign Android around a gold dragon seal and engraved banknote. Search activity locally, view recipient status and open native account, forecast, alert, card, virtual card and correspondence reports.

- Remove simulated accounts and banking actions from Android. Open Transfers, Beneficiaries or Cards directly and keep usable entries visible in partial lists.
- Replace the browser shortcut with native Fortuneo beneficiary search, transfer limit checks and active card status.

- Keep private Fortuneo sessions in memory across biometric locks. Refresh explicitly until Fortuneo refuses the session. Sign out locally to drop it.
- Switch between supported EUR accounts offline. Filter activity by month and follow up to 64 pages of the card and ATM feed.

- Use Android code suggestions by default. Turn on **Fill from SMS** before requesting a code to use Google's one-message prompt for that sign-in.

- Return from a password manager or Messages in under 30 seconds during sign-in without another biometric prompt. Leaving the account still locks immediately.
- Recognize approved SMS codes without fixed login wording and show whether the six digits were filled.

- Choose a bank after unlocking Hoardling Private. Fortuneo is the first available bank.
- Enter or paste six digits, or let Android fill a Fortuneo sign-in code from one approved SMS. Tap to verify.

- Changed the private Android package to `dev.marcdown.hoardling` and the demo to `dev.marcdown.hoardling.demo`.
- Grouped the Fortuneo login fields for autofill. Unlocking after a trip to a password manager or Messages now resumes a pending prompt.

- Added Hoardling Private for Android with explicit Fortuneo sign-in, optional SMS verification and biometric access to the last reading. The offline demo remains a separate install.

- Keep biometric protection enabled even if the saved demo readings disappear.

- Added optional biometric unlock for encrypted demo readings on Android.

- Added an Android app with fictional accounts, day-grouped payments, light and dark themes and visible refresh failures.
- Added a Rust account feed with explicit sign-in, prompt-free refresh and a timestamped in-memory cache.
- Isolated Linux keyring support so the library also builds for Android ARM64.

- Fixed the destination for both current account reads to use the account-list GraphQL service.
- Replaced legacy HTML and portal reads with the modern current account list and both transaction formats.
- Compare up to 16 pages per read when the paged card and ATM view is selected. Stop on unfinished history.
- Stop on first-time setup, ambiguous balances and explicit partial responses.
- Compare both observed history formats, including accounting dates and alternate labels.
- Keep the same challenge operation reference for SMS delivery and verification.
- Distinguish callback errors without printing bank messages or sign-in data.
- Added one user-confirmed SMS sign-in attempt with no automatic resend.
- Show the customer ID and SMS code during entry and try to clear each line on Enter.
- Validate SMS authorization callbacks on HTTP 2xx as well as 302 and 303. Report missing callbacks without printing bank data.
- Added a standalone Rust Fortuneo sign-in and current-account read experiment.
- Added local balance verification and duplicate-preserving comparisons of two reads.
- Added synthetic session tests for private prompts, redirects, failures and output privacy.
- Removed the browser and Woob runtimes. Live compatibility remains unverified.
