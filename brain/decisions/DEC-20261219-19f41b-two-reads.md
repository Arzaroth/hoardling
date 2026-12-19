# DEC-20261219-19f41b Compare two reads in memory

**Kind** ADR

**Status** superseded

**Who** The user requested a direct access feasibility prototype. The agent chose the comparison policy.

**When** 2026-12-19

**What** Match one current account or one Livret A. Require finite EUR balances, stable account identity and matching nonempty transaction multisets before reporting agreement.

**Why** Picking a random account risks inspecting unrelated history. The samples preserved identical payments but lacked stable transaction identifiers.

**Where** `hoardling/reads.py#read` and `hoardling/reads.py#Snapshot.compare`

**Tests** `tests/test_reads.py` covers ambiguity, duplicates, reordering and incomplete readings.

**Evidence** The offline experiment returned two identical payments for each bank.

**Alternatives** Deduplicating on amount, day and merchant loses valid purchases. Saving a local ledger would expand this experiment's trust boundary.

**Consequences** A changed balance can mean genuine activity. Results indicate consistency within a session only.

**Revisit** When account selection or longer-term reconciliation becomes necessary.
