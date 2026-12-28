# Reading an account

Use `Provider::connect` on a worker thread. It may prompt and block on
network I/O. Return a cancellation error from the input callback to stop.
Fortuneo also treats empty input as cancellation. A successful connection
holds the provider's session. No account data has been requested yet.

| Call | Bank access | Result |
| --- | --- | --- |
| `refresh()` | One explicit read, possibly multiple pages | Complete reading or a typed error |
| `service_info(query)` | One explicit provider read when supported and selection is valid | Transient service information, independent of the balance cache |
| `cached()` | None | Last successful reading on this connection, if any |
| `disconnect()` | None | Drops the local reader and cached data |

A reading includes the time this process received it. That time says
nothing about when the bank last updated its ledger. Show it alongside
cached data, including after a failed refresh. Never update it on a cache hit.
Disconnect ends local access. It does not revoke a remote session.

## Optional service reads

The [Fortuneo session](../../src/fortuneo/transfers.rs) implements
[service queries](../../src/engine.rs) alongside the portfolio reader.
Unknown providers return unavailable. Reads share the existing failure
and pause rules. Account identifiers stay in Rust. Directory reloads invalidate
earlier selections. A directory can be partial. Each recipient indicates
whether the engine can request limits for that pair. Card status requires a current account in the latest
reading on this connection. The [bridge](../../bridge/src/live.rs)
serializes requests. A service reply cannot update the reading timestamp.

A beneficiary verification can include a single-use correction review.
The confirmation action accepts only the review number. The verification
reference and account identifiers stay in Rust. Applying a suggestion
invalidates transfer selections without altering the cached reading.

The [report decoder](../../src/fortuneo/reports.rs) returns typed rows with a title,
an optional ending, text fields and integer EUR amounts. Unknown currency
amounts fail the report. It cannot change the active account or write a snapshot.

## Explicit operations

The [action interface](../../src/engine.rs) is separate from service queries.
Only a caller requesting a review and then submitting its single-use version can
initiate an order. Refresh, reconnect and status checks never send an order.
The [operation handler](../../src/fortuneo/transfers/operations.rs) retains an
approval reference in memory while the session lives. It discards the draft on
refresh, selection change or submission. Review validity is two minutes.

The directory links internal targets to the latest EUR portfolio by ID
and product type. The connector keeps this binding and applies a separate
ownership check for an internal draft. Client input selects by index only.
The approval flow uses the same reviewed draft and duplicate protections.

A known transfer validation notice consumes the draft and returns its
summary without creating an approval handle. A close name match during
preparation instead stops before review and points back to the name check.

The transfer timing enum keeps instant and calendar options mutually
exclusive. The bank must echo the reviewed execution type, calendar and UTC
day before approval begins. Keep the reviewed summary, request and order
identifier in memory until reconciliation or session loss. After approval,
an explicit order lookup can read the original payment request state. Require
the same identifier and a known state, and check any echoed parties, timing,
amount, reference and payment method. The captured website client reads
this route for instant orders. A standard or scheduled response is unverified.
Keep instant delivery checks separate from the order state.

The action bridge accepts up to 14 MiB for a compose request, including
base64 overhead. Other commands keep the 16 KiB limit. The worker validates
file signatures and combined size. A review holds the selected bytes until
confirmation, replacement or session teardown. The review expires after two
minutes. Saving a received file uses the latest message version and index.

The archive request uses a selected EUR current account from the latest
reading. It returns temporary rows outside the snapshot. Document verification
requires the result version, row and one-use challenge. Cancellation consumes
the challenge without a bank request.

## What is in a reading

One connection covers a provider portfolio. The first successful refresh
pins every reference, product, currency code and scale. The primary account
keeps the existing single-account interface. `Reading::accounts` iterates
over it and all additional accounts. Never join references
across connections. Amounts use signed integer minor units with the
account's scale. Zero and duplicate entries are valid. A returned empty
list and a missing list have different meanings. The latter fails the read.

The [Fortuneo portfolio](../decisions/DEC-20261227-a9bfc9-fortuneo-portfolio.md)
uses EUR balances. Current and savings accounts request transaction data.
Other supported groups carry balances or outstanding principal only.
Transactions retain bank order
and four optional dates. ISO values preserve the bank's representation.
Numeric timestamps are Unix milliseconds. The label preference is display,
simplified, then original. The reading retains optional pending status,
category and type. Older saved readings can omit all three. Absence of
a pending marker does not establish settlement. The paged
view is marked `CardsAndAtms`. Neither history view promises full coverage.
The [probe](../features/session.md) still checks all supported labels
and dates across two reads and rejects empty history.

## Optional web session estimate

A provider may supply a duration in minutes on its active connection.
The sign-in reply then includes that duration. With no estimate it keeps
the existing `done` reply. A duration is informational and is never part of
a reading or a reason to clear a connection. Only a bank response can
establish whether a subsequent request succeeded.

## Refresh failures

- `Unavailable` leaves the reader available for a later explicit refresh.
  Fortuneo uses it for a read-stage 404 without a challenge or a local
  decoding failure on a checked JSON response. A paused request,
  connectivity failure, rate limit or service outage also preserves the
  session. The user must initiate a new read.
- `SignInRequired` means the reader cannot continue. This includes expiry,
  refusal and verification requests. Never start a new login automatically.
- `AccountChanged` stops the reader before publishing mismatched data.
- `Stopped` ends the reader on other failures, such as an unsupported response.

In each case the last good reading keeps its timestamp. A new connection
starts empty. The engine writes no balance, transaction, password or SMS code to disk.

The Fortuneo reader uses a new in-memory HTTP client. The
[session](../decisions/DEC-20261227-33323a-fortuneo-foreground-session.md)
has no application deadline. The server may reject it at any time.
A request already in flight can finish.
Refresh cannot invoke the sign-in callback. The reader never touches the
probe's saved cookies. See [mobile authentication](fortuneo-mobile.md)
for the current limits.

## Verification

The Rust library built for `aarch64-linux-android` with NDK 28.2 and
the API 28 Clang toolchain. The [Flutter app](flutter-app.md) runs it on an
Android emulator with synthetic accounts. On the Linux host the iOS
dependency build requires Apple's SDK tools. No physical phone has run it.
The private Android build can protect one complete reading on disk.
Its foreground handle gates each outbound request, including sign-in.
See [the app boundary](flutter-app.md) for cancellation and offline access.

The approval withdrawal action accepts a single-use review number. The
session owns the operation reference and verifies its status before sending.

## Activity references

The reading may carry distinct original and simplified labels alongside
the displayed transaction name. An optional pair of strings holds a bank
warning. None of these requires a follow-up service request.

A live transaction can carry an opaque connector reference. A detail
lookup includes the account index, transaction index and reading timestamp.
A refresh invalidates older selections. Terminal snapshot comparisons
continue using the payment data alone.

The optional receipt action takes a review number. Status checks take
single-use tickets. Each expires after two minutes or an unrelated action.
The connector keeps the receipt link and job reference in memory. An
account refresh can neither generate nor save a receipt.

Virtual activity rows may carry an opaque purchase selection. Rust retains
the matching contract ID within the reader. Each selection is scoped to
one successful report. Card management uses a separate action.

## Operation codes

The request and confirmation actions take a review number. The connector
retains the bank identifier and destination. The initial operation review,
code delivery and code use are separate from sign-in and balance refresh.

## Account searches

The [statement filter](../decisions/DEC-20261227-a3980c-fortuneo-statement-filters.md)
and [direct debit search](../decisions/DEC-20261227-9e54e9-fortuneo-debit-search.md)
operate on the selected current account. Results and filter directories
stay in the active service session. Neither search changes the saved balance.

## Sources

[Provider](../../src/provider.rs), [connection and data model](../../src/engine.rs),
[Fortuneo session](../../src/fortuneo/mod.rs), [mapping](../../src/fortuneo/account.rs),
[identity tests](../../tests/engine.rs), [Fortuneo tests](../../src/fortuneo/tests.rs),
[synthetic savings](../../src/provider_tests.rs) and
[design decision](../decisions/DEC-20261220-50ac20-read-engine.md).
