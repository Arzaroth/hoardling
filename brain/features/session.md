# Interpreting results

The live command requires an interactive terminal for both input and
diagnostics. Use empty input to cancel. A rejection or verification request
ends the attempt. Check directly with Fortuneo before any subsequent attempt.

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
whether the password was accepted. Hoardling distinguishes three outcomes.

- **Strong customer authentication required** means Fortuneo explicitly
  requested verification. If SMS is listed as an option the probe says so.
  The website requests delivery separately and then checks the one-time
  code. Hoardling stops before delivery. Its password prompt is only for
  the initial sign-in. Never enter an SMS code there.
- **Possible additional verification** means a less specific marker was found.
- **No verification step recognized** leaves the cause unknown.

All three outcomes end the attempt without requesting a code or prompting
for one. No diagnostic establishes that a message was sent.

Never collect a request trace, page contents, credentials or banking data
for troubleshooting.

Each read requires one account, a EUR balance and nonempty history.
With `--verify-balance`, the first result must match the expected amount
entered locally. The check compares exact signed cents. The second read
must match the account reference, balance and all returned payment rows.
Comparison uses the available transaction, booking and value dates, label
and amount. A different order is fine. Identical and zero-value entries
remain separate. Results may include pending activity. There is no
pagination, freshness guarantee or proof of cross-session access.

Automated tests supply synthetic transport responses and check the outgoing
requests. They also test terminal masking with a local pseudo-terminal.
They establish neither real cookie behavior nor live bank compatibility.

## Sources

[Terminal](../../src/main.rs), [comparison](../../src/lib.rs),
[account data](../../src/fortuneo/account.rs), [synthetic sessions](../../src/fortuneo/tests.rs)
and [CLI tests](../../tests/cli.rs).
