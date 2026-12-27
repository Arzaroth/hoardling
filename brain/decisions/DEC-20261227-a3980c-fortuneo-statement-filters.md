# DEC-20261227-a3980c Fortuneo statement filters

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Resolve statement types by label for the selected account and retain the largest available size through PDF requests.

**Why** The former fixed limit omitted results and types vary per account.

**Where** `src/fortuneo/actions.rs`, `app/lib/src/workflow.dart`, `src/fortuneo/actions/forms.rs`, `src/engine.rs`

**Tests** Synthetic service exchanges in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The supplied form offers 20, 50 and 100 results and groups types by contract.

**Revisit** Check a populated pager before adding offsets.

**Alternatives** Guessing page numbers could silently repeat a page.

**Consequences** Narrow dates to retrieve more than one page.
