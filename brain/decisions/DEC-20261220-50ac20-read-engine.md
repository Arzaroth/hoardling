# DEC-20261220-50ac20 Read engine

**Kind** ADR

**Status** active

**Who** The maintainer requested a bank-independent app and approved work on authentication and a reusable Rust engine. The implementer chose one account per in-memory connection and kept the existing Fortuneo time limit.

**When** 2026-12-20

**What** Separate explicit sign-in from refresh. Give the app access to a complete reading and its local receipt time. Only a successful refresh publishes a replacement. Pin account, product, currency and minor-unit scale for each connection. Keep transaction order and duplicates. Only the CLI comparison requires two matching reads and nonempty history. Preserve the Linux probe's opt-in session slot separately.

**Why** A fresh read can fail while a previously displayed balance is still useful. A cached reading must keep its original timestamp. Only the provider can determine how to sign in and whether its bank session may still be used.

**Where** `src/engine.rs#Connection`, `src/provider.rs#Provider`, `src/lib.rs`, `src/fortuneo/mod.rs#connect`, `src/fortuneo/account.rs#portfolio`, `src/fortuneo/local.rs`, `src/main.rs`, `src/terminal.rs#live`, `Cargo.toml`, `brain/impact.json`

**Tests** `tests/engine.rs` checks identity and monetary units across reads. `src/fortuneo/tests.rs` checks expiry, sign-in isolation, pagination, cancellation and retention of the last successful reading. `src/provider_tests.rs` exercises savings without a login.

**Evidence** The [Fortuneo mobile assessment](../architecture/fortuneo-mobile.md) distinguishes phone enrollment, biometric sign-in and inactivity. The web provider previously passed a private CLI trial. New library behavior has synthetic coverage only.

**Revisit** When a provider supports multiple accounts per connection, the mobile UI needs asynchronous prompts, or protected storage is ready for review.

**Alternatives** Comparing twice adds requests to every refresh. Automatic sign-in could trigger a challenge during a refresh. Durable storage requires a separate device protection design.

**Consequences** The library reads synchronously. A connection owns one in-memory reading, which may outlive its bank authorization. Explicit disconnect drops both. The [portfolio](DEC-20261227-a9bfc9-fortuneo-portfolio.md) and [bank-controlled session rule](DEC-20261227-33323a-fortuneo-foreground-session.md) extend the original design. The CLI continues to compare the original fields and prints no account data.
