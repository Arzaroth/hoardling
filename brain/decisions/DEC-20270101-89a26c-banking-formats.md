# DEC-20270101-89a26c Banking formats

**Kind** Rule

**Status** active

**Who** The owner requested correct currency placement and date formatting in the English app.

**When** 2027-01-01

**What** Use French grouping, decimal commas and a trailing currency symbol. Show calendar dates day first and start weeks on Monday. Preserve English controls, original labels and the calendar day supplied by the bank.

**Why** US defaults made balances inconsistent with French banking conventions. Reviews and date pickers should agree with account screens.

**Where** `app/lib/main.dart`, `app/pubspec.yaml`, `app/pubspec.lock`, `app/lib/src/format.dart`, `app/lib/src/fortuneo_services.dart`, `app/lib/src/operation.dart`, `app/lib/src/workflow.dart`, `src/fortuneo/mod.rs`, `src/fortuneo/display.rs`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/activity.rs`, `src/fortuneo/actions/alerts.rs`, `src/fortuneo/actions/cards.rs`, `src/fortuneo/transfers/operations.rs`

**Tests** `app/test/format_test.dart`, `app/test/app_test.dart`, `app/test/personal_test.dart`, `app/test/protection_test.dart`, `src/fortuneo/tests/operations.rs` and `src/fortuneo/tests/workflows.rs` verify displayed values and bank requests separately.

**Evidence** Synthetic balances, card purchases, alerts and scheduled transfers exercise the same formatting conventions across both layers.

**Revisit** When the app offers a choice of regional formats.
