# DEC-20261219-5cf09e Connector snapshot

**Kind** ADR

**Status** superseded

**Who** The user prioritized direct access. The agent selected the existing Woob snapshot.

**When** 2026-12-19

**What** Use checksum-pinned local modules with no persistent Woob store. Keep the hosting and packaging decision separate.

**Why** The upstream index changes in place. Bank code and its dependencies should be reviewable before an interactive run.

**Where** `archives.sha256`, `mise-tasks/setup`, `hoardling/connectors.py`, `hoardling/__init__.py`

**Tests** `tests/test_connectors.py` opens real modules without contacting the banks and checks tamper detection.

**Evidence** The feasibility study used these signed releases with Python 3.12 and Woob 3.7.

**Alternatives** Commercial aggregators contradict the product scope. Reimplementing integrations before proving access would add avoidable work.

**Consequences** Updates require a deliberate review. A Linux run alone cannot establish mobile compatibility.

**Revisit** When an archive changes or a bank connection is proven.
