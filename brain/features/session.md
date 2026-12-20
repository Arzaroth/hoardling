# Interpreting results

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

First-time setup ends the attempt before account access. The probe cannot
complete onboarding or change a password. A later account selection
failure may reflect a different customer interface. See the [web client
review](../architecture/fortuneo-web.md).

Each read requires one account, a single EUR balance entry and nonempty
history. The probe stops on HTTP partial content or a history continuation.
It accepts a list or an object containing a transaction list.
With `--verify-balance`, the first result must match the expected amount
entered locally. The check compares exact signed cents. The second read
must match the account reference, balance and all returned payment rows.
Comparison uses the available transaction, booking, accounting and value
dates, original, simplified and display labels, and amount. A different order is fine. Identical and zero-value entries
remain separate. Results may include pending activity. There is no
pagination, freshness guarantee or proof of cross-session access.

Automated tests supply synthetic transport responses and check the outgoing
requests. They also test visible and hidden prompts with a local pseudo-terminal.
They establish neither real cookie behavior nor live bank compatibility.

## Sources

[Terminal](../../src/main.rs), [callback](../../src/fortuneo/auth.rs), [SMS](../../src/fortuneo/sms.rs), [comparison](../../src/lib.rs),
[account data](../../src/fortuneo/account.rs), [synthetic sessions](../../src/fortuneo/tests.rs)
and [CLI tests](../../tests/cli.rs).
