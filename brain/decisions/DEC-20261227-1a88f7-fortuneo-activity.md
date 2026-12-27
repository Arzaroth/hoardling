# DEC-20261227-1a88f7 Fortuneo activity

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Load the components of a forecast independently on request.

**Why** Upcoming transfers, pending authorizations, cheque holds and deferred cards use different bank filters.

**Where** `src/fortuneo/account.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/activity.rs`, `src/fortuneo/reports.rs`, `app/lib/src/fortuneo_services.dart`, `app/lib/src/workflow.dart`

**Tests** Synthetic exchanges in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The supplied account client defines the pending operations requests and both deferred card formats.

**Revisit** Check account coverage when other products support forecast detail.

**Alternatives** Fetching every forecast component during refresh would make a balance read depend on all of them.

**Consequences** Amounts can change before booking. A failed component does not replace the balance.
