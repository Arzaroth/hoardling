# DEC-20261219-779a32 Explicit live session

**Kind** ADR

**Status** superseded

**Who** The agent chose a one-shot terminal probe for the user’s feasibility milestone.

**When** 2026-12-19

**What** Require an explicit bank choice and an interactive terminal. Only request accounts and history. Allow one supported authentication continuation and an optional second read.

**Why** Authentication belongs to the account holder. No secret belongs in command arguments, captured diagnostics or a persisted backend. A challenge is never proof of a successful read.

**Where** `probe` and `hoardling/terminal.py#run`

**Tests** `tests/test_session.py` exercises the signed backend configurations with synthetic histories. `tests/test_terminal.py` exercises the prompts, approval boundaries, failure cases and output filtering with synthetic data.

**Evidence** The two connector configurations require login credentials. The account holder must trust that code before choosing live mode.

**Alternatives** A hosted service conflicts with the no-intermediary requirement. A phone build adds packaging risk before the experiment answers the access question.

**Consequences** The prototype cannot measure cross-launch session reuse. It handles private input locally and leaves the bank's extra challenges in place.

**Revisit** Before any device release, unattended access or persistent session.
