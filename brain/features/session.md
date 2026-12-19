# Interpreting a probe

Sign in on the Fortuneo page. Open one current account and show the desired
history. Enter the expected EUR balance in the masked toolbar field when
requested. Choose **Read account**. The first successful read reopens the
customer site in the same session. Return to the same account and date range
and choose **Compare account**.

Both reads must have the same displayed account reference, signed balance
in cents and nonempty set of recognized dated rows, including their
multiplicities. Row order is irrelevant. Masked references can collide.
Undisplayed, unsupported and unloaded transactions can be missed. Reopening
the page may reuse cached data.

The parser currently recognizes a Compte courant label with an account
number, one Solde in EUR and payments beginning with a numeric day, month
and four-digit year followed by a label and decimal amount. These formats
come from synthetic fixtures. A layout error says nothing about whether
the bank accepted the login.

For troubleshooting, report just the stage and Hoardling's status message.
Keep the page itself, bank messages, account references and amounts private.
Close the window to end a run. A new process starts with an empty session.

## Sources

[Browser](../../src/main.rs), [comparison](../../src/lib.rs),
[synthetic session](../../src/browser_tests.rs) and [formats](../../tests/account.rs).
