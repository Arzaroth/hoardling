# Fortuneo web client review, 20 December 2026

**Hoardling now uses the modern account interface exclusively.** The
original review identified a mismatch between the web client and the old
HTML reader. The [modern reader decision](../decisions/DEC-20261220-c08ce2-modern-reader.md)
records the switch. One private run reached account discovery after SMS
verification, token exchange and history format selection. It stopped at
HTTP 404 before retrieving a balance or history. After the routing fix
a later run accepted the account and balance and reached the history
parser. After the parser update, the expected balance matched and two
history reads agreed. A separate process resumed the session and also
completed two reads. This private verification preceded provider extraction.

The [web action review](fortuneo-web-actions.md) covers the separate
question of approval after sign-in, including transfers and card controls.

## What the public client does

| Stage | Static observation | Hoardling and remaining uncertainty |
| --- | --- | --- |
| Start and PKCE | The [shell] checks the current session and callback state before starting authorization. It creates a fresh verifier and encodes a SHA-256 digest with standard Base64. | The probe also creates a fresh verifier and uses that digest encoding. Its verifier generator differs. The browser has state and expiry handling that a single run does not need to persist. |
| Password | The [sign-in UI] submits the customer identifier and password in the context of the current authorization session. It also has optional profile and browser context. | Rust sends one interactive submission. It does not imitate device identity or persist a profile. Server requirements for the optional context remain unknown. |
| SMS delivery | The sign-in UI carries the offered methods and operation forward from the challenge. It can select a method and handle multiple attempts. | Rust requires one unambiguous SMS option, explicit consent and one delivery. Other cases stop. |
| SMS verification | The code entry screen calls back into sign-in with the original customer context, selected method and challenge operation. | Both steps use the same operation in Rust. Synthetic tests cover leading zeros, encoding and cancellation. The previous live error cannot be attributed conclusively to a missing field. |
| Callback | The sign-in UI checks for a result in the returned location and reads the fragment on the same-origin completion path. An error can be present even on HTTP 200. | Rust requires one result in the fragment at the fixed landing page. It refuses ambiguous, query-only or unexpected destinations and never follows a redirect. |
| Token exchange | The sign-in UI consumes the authorization result and verifier. It checks for HTTP 200 and handles first access, temporary credentials and account setup separately. | Rust keeps sign-in transient. It stops for first access, malformed flags or an unsuccessful response. It cannot perform setup or change a password. |
| Session establishment | The sign-in UI can offer an interface choice, submit a legacy navigation form, or return to the application. The [layout] observes session changes to select the signed-in interface. | Rust keeps the in-memory session and stops on a required legacy handoff. There is no legacy fallback. Static analysis cannot establish live cookie behavior. |
| Account discovery | The [account list] groups current, savings and other accounts. It uses an account ID for selection and keeps the display number separate. | The app reads the banking and financial portfolio groups. The probe selects one current account. The same ID must be returned on the second read. |
| Balance | The account list can receive amount and currency after the account itself through deferred data. The [transaction screen] separately derives forecast figures from calendar data. | The probe requests the balance in the same response, without deferred delivery. It requires an amount and EUR currency. A private run accepted this smaller selection. A later run matched the expected balance. |
| History | The transaction screen has two branches selected by a feature flag. One normalizes an array or a transactions object. The other appends additional pages using a cursor. Deferred cards and upcoming operations have separate views. | The app follows up to 64 pages per current or savings account in the paged card and ATM view. The probe compares two reads with a 16-page bound. Agreement applies only to returned rows. |
| Comparison | The transaction screen uses transaction dates, accounting dates and different labels for different views. | Rust compares all available supported dates and labels, signed cents and duplicate counts. It does not infer posting status from a date or establish freshness. The second read is a Hoardling check. |

## How to interpret a failure

- An authorization error after SMS is still a sign-in failure. A later
  failure in the customer area cannot establish that the SMS was wrong.
- A missing or ambiguous account, incomplete balance or unsupported history
  setting ends the comparison. No account is chosen by display number.
- An unfinished page sequence cannot produce a successful comparison.

## Account-list routing correction

The [account list] mounts inside a [provider](https://mabanque.assets.fortuneo.fr/front-account-items/16d863ba/assets/ChJraeLm.js)
that supplies a dedicated GraphQL client. For the embedded list the provider
takes the configured API origin and selects `/account-items-bff/graphql`.
The original probe used the shared client's default, `/front-bff-api/graphql`.
That mismatch is consistent with the reported 404. The corrected destination
returned a usable account and EUR balance in the subsequent private run.

A follow-up REA analysis parsed the account list and four dependencies.
Alias analysis was partial. Manual inspection followed the provider passed
to the mounted component and the [client factory](https://mabanque.assets.fortuneo.fr/front-account-items/16d863ba/assets/CmBYkwv3.js)
that receives the override. The provider SHA-256 is
`9b8772af19d1ad44a0dbcc23765e4feff34e021dcb7aee086fdb0d2cf75ecf26`.
The follow-up evidence ID is
`ev_80b795a18941bbfa28fcdb5ff3290edf42549ab6c59915cf91576a78b4fb4fb2`.

## Transaction routing check

Both history formats in the [transaction screen] use the transaction
client directly. The reviewed client builds the path on the configured
API origin and encodes the account ID with `encodeURIComponent`. The
review found no separate provider overriding the destination for history.

An offline comparison checked the Rust GET paths and decoded filters
against the published client for three synthetic IDs in each format.
The original paths differed for IDs containing characters such as `+`
and `=`. All six cases matched after correcting the encoding. The
reported 404 preceded history, so it provides no evidence about how
the server handles either history request.

## Transaction date formats

The [transaction screen] passes the history row's transaction date
to JavaScript date handling. Its formatter accepts numbers and strings.
The old Rust parser only accepted ten-character calendar dates. Tests
now exercise numeric milliseconds, dates and date-times with and without
offsets. A plain string label is also accepted as a display label. The
screen uses nested labels for history and plain text in other views.

The failed run did not retain the response or distinguish the array,
label and date checks. The precise live mismatch remains unknown.

## Evidence and limits

The review used public, versioned web assets with no credentials, signed-in
pages, intercepted traffic or execution of bank code. It followed the
published shell, layout and relevant UI modules. It did not inspect the
mobile app. The implementation follow-up also checked the [transaction
client](https://mabanque.assets.fortuneo.fr/front-account-transactions/45461713/assets/BVrEqkK6.js)
imported by the transaction screen. Its digest is recorded in the modern
reader decision. That follow-up was separate from the REA run below.

REA 7.0.0 analyzed 34 focused JavaScript extracts from the five files below
with zero parse failures. The extracts were selected from syntax trees and
wrapped for parsing in isolation. Manual inspection of the surrounding
functions and the account-list query supplied context. The first extraction
had five wrapper errors and was discarded. The corrected analysis has
partial call and data flow coverage, including unresolved imports and
runtime values. The evidence ID identifies that local analysis. The
digests identify the original files independently of the temporary extracts.

`ev_6e7e2b2aff61d71b6d29788565f4c0846df99f4f6d5f58292b095bd35f749757`

| Asset | SHA-256 of decoded JavaScript |
| --- | --- |
| [Shell][shell] | `3e4adbf644915772c3be8ab5a524ce094c1d23b04127f1a8ae298783a3039c9e` |
| [Sign-in UI][sign-in UI] | `c4aa2c6b00c449fb0b738e699810a0c302a579d4e3063d2d81f657eff71fe2f1` |
| [Layout][layout] | `00f15def58826a71af7b5ffa5738082976a874e1fdb37c4de6225013eae100fe` |
| [Account list][account list] | `ded0fb108d8fb63def16d87e5f78eaec598923d9935070b27d611515f1fd40c0` |
| [Transaction screen][transaction screen] | `bdeb45a5d4d03a391634a0fbb51feb3e2a5d2a7b5dcc0aa48b45f3f9c2f95e17` |

[shell]: https://mabanque.assets.fortuneo.fr/front-shell/assets/index-DC1ueRDq.js
[sign-in UI]: https://mabanque.assets.fortuneo.fr/front-authentication/8953217d/assets/C8z624h3.js
[layout]: https://mabanque.assets.fortuneo.fr/front-layout/8b8147f5/assets/DCNTt7ME.js
[account list]: https://mabanque.assets.fortuneo.fr/front-account-items/16d863ba/assets/WIzNfUPF.js
[transaction screen]: https://mabanque.assets.fortuneo.fr/front-account-transactions/45461713/assets/Bkn2Qzvh.js

## Sources

[Session](../../src/fortuneo/mod.rs), [sign-in](../../src/fortuneo/auth.rs),
[SMS](../../src/fortuneo/sms.rs), [account reads](../../src/fortuneo/account.rs),
[synthetic tests](../../src/fortuneo/tests.rs) and
[modern reader decision](../decisions/DEC-20261220-c08ce2-modern-reader.md).
