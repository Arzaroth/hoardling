# Probe status

Both Fortuneo live command forms exit with status 1 before any credential
prompt, window or bank request. The balance verification flag is recognized
for compatibility. No balance is checked. Help exits with status 0 and
invalid arguments with status 2.

The offline tests compare synthetic account references, signed balances
in cents and dated payments. Reordering payments is harmless and two
identical purchases still count twice. The fixtures establish no live
access or compatibility with Fortuneo’s current data format.

## Sources

[CLI tests](../../tests/cli.rs), [comparison](../../src/lib.rs) and
[synthetic accounts](../../tests/account.rs).
