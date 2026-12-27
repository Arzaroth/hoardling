# DEC-20261227-5028df Fortuneo alerts

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-27

**What** Review a single threshold or delivery change for a specific all-card category.

**Why** An alert can generate fees or silence notifications. The user must see its scope before confirmation.

**Where** `src/fortuneo/actions.rs`, `app/lib/src/workflow.dart`, `src/fortuneo/actions/alerts.rs`, `app/lib/src/fortuneo_services.dart`

**Tests** Synthetic service exchanges in `src/fortuneo/tests/workflows.rs` and widget tests in `app/test/personal_test.dart`.

**Evidence** The captured web client defines five categories, new subscription defaults and channel edits. The observed update returns the alert.

**Revisit** Recheck if the bank changes fee warnings, media or response formats.

**Alternatives** Free-form thresholds could offer values outside bank choices.

**Consequences** Creation follows the client contract and has only synthetic tests. Conflicting active records require a bank check.
