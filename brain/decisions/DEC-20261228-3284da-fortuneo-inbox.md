# DEC-20261228-3284da Fortuneo inbox

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-28

**What** Use the bank's inbox pagination, message tags and unread count in the native inbox.

**Why** Counting only visible rows gives an incorrect total when mail spans several pages.

**Where** `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/fortuneo/actions.rs`, `src/fortuneo/actions/mail.rs`, `src/fortuneo/tests/workflows.rs`

**Tests** Synthetic transport cases in `src/fortuneo/tests/workflows.rs` and widget cases in `app/test/personal_test.dart`.

**Evidence** The supplied web client queries Messages, Message and GetUnreadMessages expose separate list, detail and count fields. No live tests.

**Revisit** If Fortuneo exposes a consistent unread count on the same response.

**Alternatives** Counting each page would require fetching the whole inbox.

**Consequences** An unfiltered nonempty inbox can make one extra request. A temporary count outage hides only the count. No mail metadata enters saved readings.
