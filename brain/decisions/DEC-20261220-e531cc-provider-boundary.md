# DEC-20261220-e531cc Provider boundary

**Kind** ADR

**Status** active

**Who** The maintainer requested bank-independent behavior and a way to integrate banks without owning accounts at each one. The implementer chose compiled Rust providers, synthetic verification and separate evidence per feature.

**When** 2026-12-20

**What** Each provider owns its authentication, transport, product selection, parsing, prompts and session policy. Share terminal input handling, dispatch and comparison of two snapshots. Select a provider by its stable ID. Require a provider for session deletion when more than one supports it. Keep test providers out of the shipped registry.

**Why** Login methods, supported account types and session lifetimes differ. A provider for a savings account should be able to reuse the verification procedure without inheriting Fortuneo's SMS, EUR current-account query or cookie storage.

**Where** `src/provider.rs#Provider`, `src/provider.rs#compare_reads`, `src/main.rs#execute`, `src/terminal.rs#live`, `src/lib.rs#Snapshot`, `src/fortuneo/mod.rs#Fortuneo`, `src/fortuneo/legacy.rs#from_page`, `brain/impact.json`

**Tests** `src/provider_tests.rs` exercises a synthetic savings provider, session selection and account changes. `src/fortuneo/tests.rs` runs the real implementation with invented responses. `tests/cli.rs` checks the terminal boundary and arguments.

**Evidence** The original private Fortuneo runs verified a balance, two matching history reads and reuse in a new process. The provider refactor has offline evidence. The [provider guide](../architecture/providers.md) distinguishes those results from mobile and other product coverage.

**Revisit** When a second production provider needs a new interaction, when a provider reads multiple currencies or when a phone application needs normalized records instead of a comparison result.

**Alternatives** A single bank switch in each screen would scatter provider behavior. Arbitrary downloaded plugins would place unaudited code in the credential path.

**Consequences** Adding a provider requires a reviewed implementation and registration. Providers keep their own row types. A comparison covers one account within one provider and one currency. No central account, proxy service or credential collection is required.
