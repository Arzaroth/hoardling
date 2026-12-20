# DEC-20261220-1bfd92 Read completeness

**Kind** Rule

**Status** superseded

**Who** The maintainer requested an end-to-end web client review. The implementer chose the stopping conditions and comparison fields.

**When** 2026-12-20

**What** Stop on first-time setup, explicit failure, unsupported synchronization replies and partial HTTP reads. Require a single EUR balance entry. Accept a transaction list or an object containing one. Reject a non-null continuation instead of comparing partial history. Compare all supported date and label fields, exact amounts and multiplicity.

**Why** Successful transport can still lead to account setup or a partial result. The public UI separates balances from forecasts and uses two history formats. Selecting an arbitrary balance or ignoring a changed accounting date could give false agreement.

**Where** `src/fortuneo/auth.rs#sign_in`, `src/fortuneo/mod.rs#check_result`, `src/fortuneo/mod.rs#synchronize`, `src/fortuneo/account.rs#read`, `src/fortuneo/account.rs#payments`

**Tests** `src/fortuneo/tests.rs` exercises both history shapes, changed labels and dates, multiple balances, continuations, setup and unsuccessful session replies.

**Evidence** The [web client review](../architecture/fortuneo-web.md) distinguishes static observations from implementation choices. No live session was used.

**Revisit** When a supported interface establishes the balance type, session handoff or complete pagination contract.
