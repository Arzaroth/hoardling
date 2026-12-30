# Interpreting results

The rules below apply to the CLI. The [library](../architecture/read-engine.md)
separates sign-in and portfolio reads and keeps a timestamped result in memory.
The five-minute keyring limit applies only to the Linux probe. The private
Android can reuse an authorized session across biometric locks. Opening
a service after unlock makes a fresh request in that session.
Fortuneo's website configuration can provide an estimated session length.
The [web client review](../architecture/fortuneo-web-actions.md#website-session-timing)
explains why this estimate neither guarantees access nor ends an Android session.
The Android report views also discard their contents when the app locks.
The probe never requests the [app's optional transfer directory, limits
or card status](../architecture/read-engine.md#optional-service-reads).

After `mise run setup`, use `target/debug/hoardling --help` to list providers.
On Linux, live reads require core dumps to be disabled by the binary and
logging variables (`SSLKEYLOGFILE`, `RUST_LOG`, `RUST_BACKTRACE`) to be unset
or empty. A disabled backtrace (`RUST_BACKTRACE=0`) is also allowed. A live run
selects one provider by ID. The following sign-in prompts and session
limits apply to Fortuneo. Other providers can request different input
or decline session reuse. See [the provider guide](../architecture/providers.md).

The live command requires an interactive terminal for both input and
diagnostics. The customer ID and SMS code are visible while typing.
The probe tries to clear each line after Enter. Use a private, unrecorded
terminal because scrollback and recordings can retain visible input. The
password, confirmation and balance stay hidden. See the [terminal rule](../decisions/DEC-20261219-f8ada5-terminal-visibility.md).

Use empty input to cancel. A rejection ends the attempt.
Check directly with Fortuneo before any subsequent attempt.

| Exit | Meaning |
| --- | --- |
| 0 | Help displayed, or two complete reads agreed |
| 1 | No private terminal, cancellation, failed sign-in, unsupported response or inconsistent data |
| 2 | Invalid arguments |

The last stage and fixed diagnostic describe the point of failure. An
unexpected response during authorization can mean the website protocol
changed. It does not establish that the bank rejected the password.

A 302 during initial authorization can be expected. A subsequent 403 can
indicate an additional sign-in step. The status alone does not establish
whether the password was accepted.

If the initial challenge qualifies for SMS, the terminal asks for confirmation.
Type `yes` to request one message. Enter the code only
at the separate SMS prompt and only if the message describes this sign-in.
A code can start with zero. Cancel if the message concerns a payment,
recipient, account change or any action you did not initiate.

A confirmation prompt means no SMS request has been sent yet. A code
prompt means the bank responded to the delivery request. It does not
establish receipt. Cancelling after confirmation ends the local attempt
without submitting a code. There are no automatic retries or resends.

After SMS entry, an HTTP 2xx indicates that the server responded. It does
not prove code acceptance. A missing callback stops the probe before token
exchange. The diagnostic distinguishes an empty body, JSON, markup, an
unknown format and recognized verification requests without showing the
body. The next stage after a valid callback is `Completing authorization.`

If a callback includes an error, the probe reports a fixed category when
it recognizes the value. For example, `session_expired` indicates an expired
sign-in session. An `access_denied` response alone cannot establish that the
digits were mistyped. An empty error field, repeated errors or an error
alongside a result also stop the session. No code is retried.

Other verification messages mean the probe could not continue. A refusal
without a recognized verification step leaves the reason unknown.

Never collect a request trace, page contents, credentials or banking data
for troubleshooting.

First-time setup or a required legacy handoff ends the attempt. The
probe cannot complete onboarding or change a password. It uses only the
modern interface. See the [web client review](../architecture/fortuneo-web.md).

A 404 immediately after `Reading the current account and balance.`
comes from account discovery. At that point the probe has accepted the
authorization response and history setting. The first history request
still requires a valid account ID and balance. The probe prints
`Reading transaction history.` immediately before the first history
request of each read. A 404 at that stage ends the run without trying
the other history format.

Each read requires exactly one current account, a complete EUR balance
and nonempty history. The modern account list can load balances separately
in the browser. The probe requests them together and stops if the response
is partial. It makes no estimate from pending or forecast data.

The probe uses Fortuneo's choice of history format for both reads. In
paged mode, it warns that the web client's card and ATM view can omit
other activity. It reads up to 16 pages each time. If more pages remain,
a cursor repeats or a list response unexpectedly requires a continuation,
the probe stops without reporting agreement.

History errors distinguish a missing transactions array, a non-object
row, a missing label and missing dates. An unsupported date names the
field without printing its value. A single invalid row stops the entire
comparison. Numeric timestamps represent milliseconds. Date-time strings
retain their time and offset for the comparison.

With `--verify-balance`, the first result must match the expected amount
entered locally. The check compares exact signed cents. The second read
must match the account reference, balance and all returned payment rows.
Comparison uses the available transaction, booking, accounting and value
dates, original, simplified and display labels, and amount. Order and page
boundaries may change. Identical and zero-value entries remain separate.
Results may include pending activity. Agreement cannot establish freshness,
complete coverage of all transactions or cross-session access.

Automated tests supply synthetic transport responses and check the outgoing
requests. They also test visible and hidden prompts with a local pseudo-terminal.
They establish neither real cookie behavior nor live bank compatibility.

## Native service session

The [Android bridge](../../bridge/src/live.rs) serializes explicit actions on
the signed-in worker. Approval status uses the operation returned by the bank.
Neither the unlock biometric nor the sign-in code can complete an order.
Locking hides the route and pauses bank access. After a restart only a pending
flag survives. Verify the outcome in Fortuneo before clearing it. Automatic
refresh, sign-in and status checks cannot retry submission.

A Fortuneo name suggestion expires in two minutes. The next reader request
consumes it, even on failure. Only an explicit confirmation for the matching
review can change the name. A new review requires a fresh check.

Transfer validation notices leave the operation flag set. Only the flag
survives a restart. No error code can trigger a repeat or change the timing.

Changing a beneficiary, card control or virtual card requires an explicit
single-use review. Beneficiary labels retain their accents in the review
and the bank reread. Neither form data nor card details are saved with the
session. Pending contactless activation disables further changes. An instant
payment can still be pending after the approval challenge validates.
The approval view can show the reviewed transfer while the operation stays
in memory. A standard or scheduled status check uses the bank's original
order reference and never clears the outstanding operation flag.

The latest protected reading can contain the category, type and pending
flag supplied with an entry. The approval device list stays in memory and
cannot initiate enrollment or change an approval.

The mailbox and service request views retain no correspondence, tags or
message counts in the saved balance. Opening a message may mark it read at Fortuneo. Sending
attachments or deleting a message always needs a separate confirmation.
An interrupted upload can leave files with the bank even when the final
message status is unknown. The app never retries a submission on its own.

A statement download uses the latest result version and the same account
selection as the search. A separate six-digit document challenge expires
after two minutes, another service request, refresh or one attempt. A login
code is never passed to this flow. After verification the owner selects the
statement again. A user-selected PDF remains
accessible outside the app after the bank session ends.

## Reusing a local session

`--session` uses one slot in the Linux session keyring. Use it on both
runs. With no entry, the probe prompts normally. A saved entry skips the
customer ID, password and SMS prompts. The balance check still runs if
requested. A rejected or malformed entry ends the run without another
sign-in. If the kernel has already removed an expired entry the next
run starts fresh.

The five-minute deadline starts after authorization. A successful
comparison, a read-stage 404 or a local parsing failure on accepted JSON
can leave time for another run. Look for `Local session saved` before
the error. Rerunning with `--session` reads the data again. The probe
keeps no copy of the failed response. The saved-session message gives
an upper bound. The bank may
end the session sooner or issue no eligible cookies. A saved entry
alone does not establish that the bank will accept it.

Use `target/debug/hoardling --forget-session fortuneo` to remove the local copy in the same
Linux session. The shorter form works when only one provider supports
reuse. This works offline and leaves the server session alone.
Other processes sharing the keyring may access the cookies. Use this
option only on a trusted machine.

## Activity from the current session

Only the primary transaction label persists in the protected snapshot.
Additional bank references and card warnings stay with the live reading.

The private app uses separate service reads for forecast groups and
bank-linked payment details. Neither action updates the reading or extends
the CLI comparison. Closing the session drops the lookup references.

A transfer receipt review and each follow-up ticket are single-use.
Changing views or losing focus stops further checks. A receipt can contain
bank details. A PDF saved through Android remains outside the app lock.

Virtual card purchase links stay in the current report. A new report or
portfolio refresh clears them. Historical purchase lookups cannot reveal
card details or authorize deletion.

Internal transfers require two distinct accounts from the current portfolio.
Refreshing the portfolio clears the transfer directory. Ownership checks
run during review and again before submission. A change invalidates the
review. The same unresolved-operation flag protects each transfer type.

## Private Android services

Operation SMS requires the session that submitted the reviewed instruction.
The code entry closes after one submission. If the session is lost, check
the original operation in Fortuneo before reconciling the device warning.

A fresh approval check can offer withdrawal for two minutes in the current
session. A lost session requires verification directly with Fortuneo.

Card alert settings, document types and creditor lists require an active
session. The terminal reader never edits delivery settings. A new search
invalidates the previous service selection and pending PDF challenge.

## Sources

[Terminal](../../src/terminal.rs), [CLI](../../src/main.rs), [callback](../../src/fortuneo/auth.rs), [SMS](../../src/fortuneo/sms.rs), [comparison](../../src/lib.rs),
[local session](../../src/fortuneo/local.rs), [account data](../../src/fortuneo/account.rs), [synthetic sessions](../../src/fortuneo/tests.rs)
and [CLI tests](../../tests/cli.rs).
