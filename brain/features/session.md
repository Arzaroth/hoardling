# Interpreting a probe

Select a Fortuneo checking account by type, or a Caisse d’Épargne savings
account whose label normalizes to Livret A. Skip history when the match is
missing or ambiguous. A missing identifier, a non-EUR balance or an unavailable
amount makes a result inconclusive. The connector may enumerate all products.

The terminal reports account discovery, balance availability and the number
of returned rows. A single supported bank challenge can interrupt the first
read. Another challenge ends the experiment. No retry loop is scheduled.
Inputs are hidden and held in process memory. Suppression of ordinary connector
output and tracebacks limits accidental disclosure. It cannot protect against
a compromised device, terminal recorder or malicious dependency.

Compare the optional expected balance against the first reading. A second
read must return the same account identifier, decimal balance and multiset of
date, amount and label. The order can change. Two identical rows count twice.
The results describe only what Woob returned. A quiet Livret A with no entries
cannot prove history access. Repeated reads could come from a connector cache.

Do not share raw data. Useful diagnostics are the stage reached, whether a bank
challenge appeared, and whether a second read agreed. If an attempt is rejected,
stop and consult the bank. Verify the balance independently through its usual
interface. A future device experiment needs separate evidence after expiry.

## Sources

[Terminal](../../hoardling/terminal.py), [matching](../../hoardling/reads.py),
[session tests](../../tests/test_session.py) and [privacy tests](../../tests/test_terminal.py).
