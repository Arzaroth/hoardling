# DEC-20261220-c08ce2 Modern reader

**Kind** ADR

**Status** active

**Supersedes** DEC-20261220-1bfd92

**Who** The maintainer requested the modern interface. The implementer chose the minimal selection, strict response checks and page limits.

**When** 2026-12-20

**What** Use the existing interactive session for modern reads only. Stop on first access, an explicit legacy handoff, additional verification, failed or partial responses and unexpected history settings. Read the history setting once. Request only current account IDs, balance amounts and currencies without deferred delivery. Require exactly one current account and a EUR balance. Compare the original account IDs before the second history read. Encode the validated ID once as a URL component for either history format. Compare exact cents, all supported labels and dates, and duplicate counts.

**Why** The modern account list provides the selected ID and balance together. HTML links and intermediary portal requests are unnecessary for this interface. The transaction screen chooses a list or paged history. A partial comparison can give false agreement.

**Where** `src/fortuneo/auth.rs#sign_in`, `src/fortuneo/mod.rs#run`, `src/fortuneo/mod.rs#check_result`, `src/fortuneo/account.rs#history_format`, `src/fortuneo/account.rs#current_account`, `src/fortuneo/account.rs#read`, `src/fortuneo/account.rs#payments`, `src/fortuneo/account.rs#payment_rows`, `src/fortuneo/account.rs#date`, `src/fortuneo/account.rs#url`, `Cargo.toml`, `Cargo.lock`

**Tests** `src/fortuneo/tests.rs` exercises both request sequences, encoded account paths, history filters, SMS entry, rejected continuations, partial data, changed accounts, balance mismatch and duplicate rows.

**Evidence** The [web review](../architecture/fortuneo-web.md) and its retained static analysis establish the current-account data shape and both history branches. The published transaction module imports the [read client](https://mabanque.assets.fortuneo.fr/front-account-transactions/45461713/assets/BVrEqkK6.js) with SHA-256 `f24ea92b94b06bdfa8129ca48fc9a3b188d7b5a9a257b8ef873442686f8fcfb7`. A private run reached a 404 on account discovery. The follow-up review traced the account-list provider to its dedicated GraphQL destination. Use that destination for both reads without fallback to the shared default. A subsequent private run reached the history parser after accepting the account and EUR balance. The transaction screen accepts numeric and string dates. Validate integer milliseconds, calendar dates and ISO date-times and preserve the original precision. Handle plain display labels alongside nested labels. The failed response was discarded, so these changes remain unverified against the live data.

**Revisit** If Fortuneo changes the interface selector, requires incremental responses, or provides a documented way to select multiple accounts or obtain a broader history.

**Alternatives** A legacy fallback would issue different requests after the user chose modern access. Requesting the full account list would expose unrelated products and personal details to the probe.

**Consequences** The minimal GraphQL selection assumes one complete JSON response. A required legacy interface or partial account reply stops the attempt. Only the paged format may follow continuations, using the same account and fixed filters. Reject repeated cursors, invalid cursors, an empty page with a continuation or more than 16 pages per read. Each response is limited to 4 MiB. The paged view uses the web client's card and ATM filters, so agreement covers only its returned rows.
