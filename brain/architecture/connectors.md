# Direct Fortuneo access

Fortuneo is one implementation of the [provider contract](providers.md).
Its prompts, SMS flow, transport and session limits belong to this
implementation. The [mobile evidence](fortuneo-mobile.md) covers a
separate access method. The probe still uses the website protocol.

The [display helpers](../../src/fortuneo/display.rs) format transfer reviews,
alerts and card details using the app's
[banking formats](../decisions/DEC-20270101-89a26c-banking-formats.md).
Requests still use Fortuneo's decimal and date formats.

## Clean-room process

A separate reader examined the signed May 2026 Fortuneo module and its
installed framework offline. The reader provided a behavior-only description
of the customer sign-in, session and account messages. The Rust implementer
worked from that description and created new synthetic examples. No connector
source, executable module or mobile application is part of the build.
The [original decision](../decisions/DEC-20261219-8ad295-fortuneo-http.md)
records the reference digest. The account holder supplied the additional
observations behind the [SMS decision](../decisions/DEC-20261219-8c3a13-sign-in-sms.md).
The [web client review](fortuneo-web.md) compares the full read-only flow
against published scripts. It documents the interface split after sign-in.
The tests use invented session data.

## Library and terminal

The [private Android build](flutter-app.md) uses the read engine with a
cancellation check before each outgoing request. It has no shared keyring
and never attempts the official app's enrollment procedure.

The [read engine](read-engine.md) and terminal probe share the same
sign-in, current account and history parsers. Both require a EUR balance
and reject a conflicting transaction currency. The library accepts an
empty list and reads once per refresh. The rest of this page describes
the terminal probe and its separate Linux keyring option.

## Session boundary

The CLI permits one interactive sign-in. It requests the public site
configuration and uses the website's public client identifier. Rust handles
the customer's private inputs, the OAuth exchange and an in-memory cookie
jar. Automatic retries, proxy discovery and redirect following are disabled.
The two expected sign-in locations must point to the fixed customer landing
page. Only HTTPS requests to the customer and API hosts are constructed.

The probe uses a fresh random PKCE verifier and the observed padded Base64
challenge format. It requests no remembered login. The reference used a
longer verifier and requested a remembered login. A private run reached
account discovery with the probe's settings. The client never retries the
password.

## SMS verification

Only the response to the initial password submission can start an SMS
continuation. It must be an HTTP 403 with no redirect location and an
explicit verification request. The client requires a temporary credential,
an operation reference and exactly one usable SMS destination from that
response. It accepts no challenge details from the command line or storage.
Generic denials, other methods and ambiguous destinations stop the session.

After local confirmation, the probe makes one delivery request. The
temporary credential is confined to that request. The delivery response
must be successful and either empty or a JSON object without error or
challenge markers. The probe limits both challenge and delivery bodies
to 64 KiB. An accepted response cannot prove that the SMS arrived.

One numeric code can be submitted in the same sign-in session. Both SMS
delivery and code verification carry the operation reference from the
original challenge. Only the reference survives the delivery step in the
SMS handler. The form builder takes a copy before the local reference is
cleared. The temporary bearer credential is never sent with the code.

Static inspection of the [public web client](https://mabanque.assets.fortuneo.fr/front-authentication/8953217d/assets/C8z624h3.js)
showed the same operation reference in both steps. This establishes a
request difference in the earlier probe. The cause of the bank's error
remains unknown. See the [evidence and limits](../decisions/DEC-20261219-8c3a13-sign-in-sms.md).

The probe assumes the original customer ID, authorization session and
customer space apply to the second factor. HTTP 2xx, 302 and 303 verification responses
must have exactly one `Location` header for the fixed landing page with
one nonempty authorization code in the fragment. The client never follows
that URL. For 2xx it also checks the body, allowing up to 64 KiB of empty
content or a JSON object without error or challenge markers. No code is
extracted from the body. A missing callback, conflicting markers or
repeated challenge ends the attempt. Callback errors map to fixed local
messages. Even an empty error field stops the probe. Arbitrary error
descriptions are never printed. There is no SMS handling during account reads.

## Account reads

The [application portfolio](read-engine.md) requests the banking and
financial portfolio groups from the [account-list query](fortuneo-web.md).
It sorts the accounts within each group, checks the entire set against
the last read and follows up to 64 pages for each current or savings feed.
External accounts and investments show balances. Mortgages show remaining
capital. A partial response cannot update the snapshot. The application
keeps an authorized session in memory without a local time limit.

### Comparison probe

After sign-in the probe stops on first-time setup or a required legacy
handoff. It keeps the same in-memory cookie jar and reads the modern
history setting once. It makes no requests to the old customer portal.
HTML is inspected only to detect sign-in or verification pages.

The account list supplies its own GraphQL address when the web client
mounts it. The probe uses this address on the fixed API origin for both
reads. A 404 ends the run without trying another service.

For each read a fixed GraphQL query requests only the current account
identifier, balance amount and currency. It omits deferred delivery so
the probe can require one complete JSON reply. It rejects incremental
results, errors, absent or multiple current accounts and missing or
non-EUR balances. The second account ID must match the first before
the probe requests any history for it. The comparison uses the original
ID. Both history formats percent-encode it once as a URL component,
following the web client's `encodeURIComponent` rules.

The modern transaction screen supports two formats. The list format
accepts a plain array or a transactions object without a continuation.
The paged format requests the web client's card and ATM view. It follows
opaque cursors only on the same account with the same filters. Each
read starts at the first page. A repeated or invalid cursor, an empty
page with a continuation or a continuation after page 16 ends the run.
Page boundaries and order may differ between reads. Duplicate rows
count separately. The reader accepts a plain label or the original,
simplified and display fields in a label object. It requires a nonblank
label and at least one date. A blank optional date counts as absent.
It validates calendar dates, ISO date-times and integer Unix milliseconds.
The comparison retains the timestamp precision and offset as received.
The [modern reader decision](../decisions/DEC-20261220-c08ce2-modern-reader.md)
records the assumptions and limits.

The Linux CLI disables core dumps and checks logging settings before a live run.
It clears its input strings on drop
and never dumps a response. Copies may exist in process memory, network
buffers or swap. Normal bank-side logs and session lifetimes are outside
its control.

## Local session reuse

The default command ignores any saved entry and starts fresh. With
`--session` the probe locks one slot per Linux session keyring using
an abstract Unix socket. It consumes the entry before making requests.
A resumed run checks public configuration separately and uses restored
cookies only on the API origin. It skips authorization entirely.

The [local session decision](../decisions/DEC-20261220-8c8ff8-local-session.md)
limits storage to unexpired root-path Secure and HttpOnly cookies
from token exchange and the modern reads. Sign-in challenges, token
bodies, account details and expected balances never enter the slot.
The kernel timeout and the stored deadline bound reuse to five minutes
from authorization. Rotation preserves the deadline. The entry is
replaced after agreement, a read-stage 404 without a verification
header, or a decoding error in the format, account or history reader.
The decoder runs only after the response passes HTTP, JSON, verification
and bank error checks. An interrupted comparison, a mismatch, malformed
JSON or an authentication failure leaves no saved copy.
No background process runs.

The optional activity fields come from `coming`, `metadata.category.label`
and `description.type`. Missing fields stay absent. The device report uses
the enrollment list on demand and omits serial numbers and available actions.

## Optional Fortuneo services

The [service reader](../../src/fortuneo/transfers.rs) follows the published
[transfer and account menu clients](fortuneo-web-actions.md). It reads
the transfer account list without limits. Each source owns its target
list. Invalid labels are skipped. Missing or duplicate references disable
limit checks for affected rows. A partial response is flagged in the app.
Selecting a pair requests limits for those two products and providers.
Both references must match the reply. A review includes the bank's limit
notice. A changed notice or bound invalidates the review before submission.
The directory retains the holder, personal label, BIC, activation timestamp
and EUR debit balance only for the open view. The card query requests only the
active-card boolean for a current account. The implementation uses synthetic
[contract tests](../../src/fortuneo/tests.rs). Live response compatibility
remains unverified.

## Additional service reports

The [report reader](../../src/fortuneo/reports.rs) requests physical cards, alerts,
current-account forecasts and visible unrestricted account details from the
existing API origin. The cockpit queries return up to 100 message subjects
and the status of service requests. They never request a message body or send
a reply. Each virtual card view reads the eligible card list from the customer
origin and uses its contract references only on that origin. It requests
active cards or their transactions. No API key is copied to that origin.
Account details include the bank's named balances with status codes.
A named amount that cannot be represented in EUR is marked unavailable.
Never combine balances or use one as a substitute for another.
The virtual card reports show the last four digits of the source card when
all entries for that contract agree. Active cards include their creation
date. Historical purchases can include the original limit and card expiry.
The card report matches associated product identifiers to current accounts
in the reading and returns only the account display name. The limit form
supplies temporary and permanent weekly options. Skip the slider baseline,
the permanent placeholder and disabled choices. Keep the existing limit
table when the form is missing or ambiguous.
Card and IBAN suffixes are at most four digits. The service data never updates
the saved reading. The native reader does not initiate a change or an approval.

Directory entries with just a type and provider describe routing options.
They have no recipient identity. Labeled entries can include a bank-reported
activation flag and the last four digits of a masked IBAN.

## Explicit service requests

The [workspace](../../src/fortuneo/actions.rs) separates mailbox pages,
message bodies, contact topics, IBAN reveal, name verification and threshold
changes from reports. The [forms](../../src/fortuneo/actions/forms.rs) use a
fixed bank origin and current-account headers derived from the latest reading.
The parser reads known fields and tables without running scripts. Geographic
protection changes require an unchanged form, a confirmation response and a
matching reread. History export accepts a bank-generated archive name and ZIP
signature. Statement search rejects a different returned account. Only a selected statement with a bank clearance marker can be downloaded from the fixed PDF path. For a supported document challenge the connector retains the hidden fields
and submits the separate code only to the document verification route.
A successful response returns to the list. Unknown challenges stop the export.

The [inbox decision](../decisions/DEC-20261228-3284da-fortuneo-inbox.md)
uses the cockpit list total for the selected filter. For a nonempty unfiltered
mailbox, a separate workplace query asks for the unread count. Missing or
out-of-range counts and temporary transport failures leave that count hidden.
Sign-in, challenge and bank errors still stop the request.

The [activity client](../../src/fortuneo/actions/activity.rs) reads the
selected current account’s upcoming operations, cheque holds and card
authorizations separately. Deferred cards use the bank’s accounting dates
and either a single-day request or a bounded transaction cursor. Every
forecast row requires a supported date and a EUR amount.

For booked payments, the connector constructs a fixed card or transfer
path from the account ID and original operation ID. The bank link must
match exactly, including the single date parameter for a card. A transfer
reply must identify exactly one side as the selected account. The detail
view shows only the final four digits of card and IBAN references.

The [operation code client](../../src/fortuneo/transfers/codes.rs) holds
encrypted destination references in the signed-in worker. Only distinct
masked SMS destinations are selectable. Delivery and validation each
consume a step before dispatch. A validation reply requires a separate
transfer status check or a matching card response. Card reveal checks
the returned identifier, active flag, contract and limit.

The [approval client](../../src/fortuneo/transfers/operations.rs) uses
the original operation's origin for withdrawal. It sends at most one
DELETE per operation after a new pending status. An HTTP success alone
cannot establish cancellation. The status reader must return CANCELED.

The [card alert client](../../src/fortuneo/actions/alerts.rs) compares
the active all-card subscription against a fresh directory. It submits a
single reviewed change and checks the returned ID, type, scope, status,
threshold and channel set. Conflicting active entries disable editing.

Document searches match a label to a code in the selected contract's
directory and retain the result size and document code through PDF access.
Direct debit searches check the supplied creditor and mandate against the
account form before submitting whole-euro bounds.

The [mail client](../../src/fortuneo/actions/mail.rs) reads the selected
message and holds attachment references in the signed-in worker. Downloads
require a non-expired attachment. Deletion rereads the message and requires
the exact deleted identifier. A request response requires the same pending
case, missing-document step and prompt before a multipart POST. Only HTTP
204 confirms acceptance. A contact send uses one random session for its
uploads and the final HTTP 202 response. The upload flag must be enabled
both at selection and submission. A missing flag allows text alone.

The [history decoder](../../src/fortuneo/actions/archive.rs) reads one TXT
member in memory, checks its size before and during decompression and
requires the French column headings, both dates and one signed amount.
It preserves repeated rows and sorts by operation date. An invalid row,
more than 25,000 rows or more than 8 MiB of text rejects the entire result.

[Order submission](../../src/fortuneo/transfers/operations.rs) verifies an
active external recipient, execution-specific EUR limit, balance and exact name match.
The reviewed pair is rechecked before order creation and the returned order
must match before requesting approval. Virtual card requests stay on the
customer origin. A validated challenge allows a separate reveal request
checked against the source contract and amount. No automatic retries.

The [virtual card manager](../../src/fortuneo/actions/cards.rs) binds a
versioned selection to the source contract, card identifier, masked suffix,
expiry and amounts. Detail checks precede deletion. A new complete list must
show the selected identifier absent before success. The beneficiary editor
uses an opaque form reference and checks the account, owner and nickname
before and after the edit. It checks the label limit in characters before
encoding the form as UTF-8. The [client comparison](fortuneo-web-actions.md#offline-comparison-with-the-android-app)
records why mobile operations remain separate. The transfer client follows instant status links
only under the bank event path and never forwards arbitrary absolute URLs.

The [name check](../../src/fortuneo/transfers/name_check.rs) requires an active
external beneficiary and a close name match for the original holder. A change
requires the same account pair, masked IBAN, BIC and owner on a fresh read.
The connector posts only the suggested name and beneficiary identifier to
the bank's update-and-refresh route. A new exact match and a second directory
read confirming the new holder are both required for success.

For transfer creation only, a 400 response with a single recognized error
can return a fixed local notice. A challenge header, order or operation ID,
successful result, multiple errors or unknown code keeps the outcome unknown.
No server error text crosses the bridge.

The [receipt handler](../../src/fortuneo/actions/receipt.rs) verifies a relative
payment link against the payment identifier from the detail route. The
resource names accepted for generation and download are conservative filters,
untested against a live result. The request uses the returned link verbatim
under the payment API. An opaque job identifier extends that path for at
most ten checks. The final bank link must remain bound to the same job.
Only a bounded PDF with both file markers reaches Android.

The virtual card service returns 204 for empty active lists and transaction
feeds. A per-card history lookup checks each row's contract reference.
For a consistent EUR initial amount, sum purchases in cents, subtract the
total and clamp the displayed remainder to zero. The active card's available
balance stays separate.

The [internal route](../../src/fortuneo/transfers/own.rs) accepts ACC products
only for matching current or supported savings accounts. The account API
must show that the customer is the main holder of both accounts. Each
must be visible and unrestricted with OK status and no pending first credit. Before submission the connector compares the bank
labels, masked account endings, product types and limits to the review.
The created order must repeat the product types before approval can start.

For live activity the connector preserves the usual display label and
returns distinct original and simplified labels. Card notices require
both title and message. Unknown fields and incomplete notices are omitted.

## Sources

[CLI](../../src/main.rs), [terminal boundary](../../src/terminal.rs),
[session](../../src/fortuneo/mod.rs), [keyring](../../src/fortuneo/local.rs), [sign-in](../../src/fortuneo/auth.rs),
[SMS verification](../../src/fortuneo/sms.rs),
[read operations](../../src/fortuneo/account.rs) and
[synthetic exchanges](../../src/fortuneo/tests.rs).
