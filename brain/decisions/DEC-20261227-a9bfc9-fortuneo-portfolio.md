# DEC-20261227-a9bfc9 Fortuneo portfolio

**Kind** ADR

**Status** active

**Who** The maintainer requested more accounts and longer activity. The implementer chose a single atomic EUR portfolio per connection and an application limit of 64 pages per account.

**When** 2026-12-27

**What** Read current and savings balances and transaction feeds, plus available external, investment, cash and mortgage amounts. Present mortgage remaining principal separately. Use the fixed group order and sort by reference within a group. Pin the entire set of references, products, currencies and scales on the first successful read. Validate it before requesting more history. Keep IDs in Rust. Publish and save the complete portfolio only after all required reads succeed. Select accounts and filter months locally. Keep the single-account comparison probe independent.

**Why** An account label or position cannot prove identity. Partial results could mix an old balance with another account's activity. The cursor feed can return more than the probe's 16 pages. A higher bounded limit preserves loop detection without inventing a date range.

**Where** `src/engine.rs#Reading`, `src/fortuneo/mod.rs#connect`, `src/fortuneo/account.rs#portfolio`, `bridge/src/demo.rs#Demo`, `bridge/src/wire.rs#Snapshot`, `app/lib/src/model.dart#Reading`, `app/lib/src/account.dart#Account`, `app/lib/src/account_page.dart#AccountPage`

**Tests** `src/fortuneo/tests.rs` exercises multiple products, changed references, duplicate IDs, incomplete updates and 18 pages. `bridge/src/wire.rs` tests identifier omission. `app/test/personal_test.dart` verifies offline switching, dates, restart, labels and balance-only views.

**Evidence** The [published account list and history screen](../architecture/fortuneo-web.md) show the group names, remaining capital and cursor fields. Synthetic results do not prove coverage of a particular account.

**Revisit** When additional currencies, product-specific histories, date-range queries or more than 64 pages are supported.

**Alternatives** Combining records across sign-ins would require a durable account identity and a reliable row identifier. Fetching unbounded pages risks loops and excessive network use.

**Consequences** Non-EUR or incomplete amounts and unfinished feeds can prevent a new reading. The prior complete snapshot remains available. The list feed has no known continuation, and the paged view covers card and ATM activity only. Investment, mortgage and external groups have no transaction feed in this implementation.
