# DEC-20261228-730198 Fortuneo web reports

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-28

**What** Use the customer website session for the private Android client. Display an optional duration estimate, named balances and masked source cards. Filter reports locally.

**Why** The website returns information that makes it easier to plan a fresh read and distinguish products without extending or terminating a session.

**Where** `app/lib/src/account_page.dart`, `app/lib/src/engine.dart`, `app/lib/src/fortuneo_services.dart`, `app/test/personal_test.dart`, `bridge/src/live.rs`, `bridge/src/wire.rs`, `src/engine.rs`, `src/fortuneo/mod.rs`, `src/fortuneo/reports.rs`, `src/fortuneo/tests.rs`, `src/fortuneo/transfers.rs`

**Tests** Synthetic cases in `src/fortuneo/tests.rs`, `bridge/src/wire.rs` and `app/test/personal_test.dart` cover optional duration, timer behavior, report privacy, purchase selection and account balance types.

**Evidence** The supplied configuration and website modules show separate warning, maximum duration and inactivity timers. See the [website review](../architecture/fortuneo-web-actions.md#website-session-timing). The account and virtual card lists expose separate balances and source contract associations.

**Revisit** If Fortuneo changes the website timers, card grouping or account balance schema.

**Alternatives** A fixed local timeout can terminate a usable session. Automatic renewal would introduce unsolicited network traffic.

**Consequences** The header estimate starts on successful sign-in. The bank may end a session sooner. No timing data, report details or search queries enter the saved snapshot.
