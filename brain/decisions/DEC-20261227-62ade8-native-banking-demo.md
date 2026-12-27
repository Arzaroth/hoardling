# DEC-20261227-62ade8 Native banking demo

**Kind** ADR

**Status** superseded

The [native service decision](DEC-20261227-c7bca6-fortuneo-action-origin.md) retires the external link. The demo remains isolated.

**Who** The maintainer requested implementation of the native action roadmap. The implementer separated the in-memory simulation from the live reader.

**When** 2026-12-27

**What** Provide a separate demo workspace with its own accounts, recipients, orders, cards and simulated approval. Only a fixed external Fortuneo customer URL is available for real operations. Pass no session, account or draft data.

**Why** The project has no approved payment provider integration or verified card management contract. Exercising the entire interaction offline keeps the reader isolated.

**Where** `app/android/app/build.gradle.kts`, `app/lib/src/actions/**`, `app/lib/src/home.dart#Home`, `app/lib/src/banks.dart#BankPicker`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#MainActivity`, `app/test/actions_test.dart`

**Tests** `app/test/personal_test.dart` verifies the native tools and demo isolation. `app/test/actions_test.dart` and `app/test/banking_demo_test.dart` cover review binding, recovery, transfers, schedules, recipients, settings and virtual cards.

**Evidence** See the [capability assessment](../features/native-actions.md) and its links to the provider documentation.

**Revisit** Before connecting any live action, confirm eligibility, a test environment, bank approval and a durable reconciliation strategy.

**Alternatives** Using reader cookies for bank changes would couple read access to money movement. Third-party payment initiation requires separate access.

**Consequences** Demo changes are temporary. No simulated confirmation implies that a bank processed a request.
