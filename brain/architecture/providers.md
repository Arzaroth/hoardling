# Adding a bank provider

A provider owns one bank integration. The [read engine](read-engine.md)
returns all accounts in a single reading to the caller. The separate probe
returns a count after comparing two snapshots.

## Implement a provider

1. Implement `Provider` in a separate module. Give it a unique ID, name
   and help text. Register the production instance in `main`. Keep test
   providers behind `cfg(test)`.
2. Ask for input only as needed through `Ask`. Keep the bank's sign-in
   state, transport, session secrets and prompts inside that provider.
   Use hidden input for secrets. The CLI controls terminal echo.
3. If the provider supports session reuse, give it an isolated keyring
   namespace and a local-only forget function. Otherwise leave `forget`
   empty. The CLI rejects unsupported reuse before asking for input.
4. Implement `connect` for the application. Finish authentication before
   returning a connection. Map a single read to the shared account model
   with explicit currency, scale and coverage. Check the pinned reference
   before requesting history. Keep refresh free of input prompts.
5. For the probe, select one account unambiguously, pin its currency and convert amounts
   to exact minor units. Keep the provider's row type orderable. Call
   `compare_reads` with a reader and an optional expected balance callback.
   Check the previous account before fetching the second history. Fail
   incomplete pages and unsupported rows. Never discard unknown rows to
   make a comparison pass.
6. The snapshot comparison ignores ordering and preserves duplicates.
   Keep comparisons within a provider. The [portfolio](read-engine.md) pins account identities and currency
   within one connection. Cross-session merging remains unsupported. Local biometric unlock and bank authorization need separate
   states. A local unlock alone cannot authorize a fresh bank read.

## Build without a personal account

Use the smallest source that can establish the behavior under test.
Track results per provider, product, capability and version. A provider
can have verified current-account reads and unknown savings support.

| Evidence | What it establishes | What remains open |
| --- | --- | --- |
| Published documentation or client resources | Candidate features and formats | Server behavior and actual entitlements |
| Bank-provided demo with fictional data, when available | Navigation, visible product types and example screens | Live authentication, real account coverage and response formats |
| Synthetic transport fixtures | Parsing, cancellation, error handling, duplicate rows and session isolation | Production compatibility |
| Official sandbox, when available | How the provider handles the bank's test scenarios | Product and production parity |
| Voluntary account-holder run | The tested feature worked on that build, product and access method | Other products, regions and future versions |

Write fixtures from invented values. Include empty history, duplicate
rows, invalid amounts, changed accounts, incomplete pagination and
authentication failure. Test the simplest provider with no network or
session support. Use an injected transport for HTTP providers.

For a live check, a volunteer runs a reviewed build locally against their
own account. They compare the expected balance locally, then check session
reuse separately if supported. A report needs only the build, provider,
product class, feature, pass or fail and a fixed diagnostic category.
Exclude credentials, codes, identifiers, amounts, row counts, raw error
text, screenshots and request captures. Reproduce any failure with new
synthetic data. Leave untested features marked unverified.

## Current evidence

- **Fortuneo web provider**. Before the provider extraction, private
  runs verified the expected EUR balance, matching history reads and
  short-term session reuse in a new process. This does not establish
  complete coverage, mobile enrollment or long-term session renewal.
  [Android package inspection](fortuneo-mobile.md) found a demo entry
  point and distinct biometric and password prompts for expired sessions.
- **Synthetic savings**. Test-only. It uses a different row type and
  needs no HTTP connection or SMS. It provides no evidence about BPCE.
- **Caisse d’Épargne**. [BPCE's regulated API catalogue](https://apistore.groupebpce.com/fr/solution/apis-reglementaires-dsp2)
  limits access to authorized payment service providers and describes
  payment accounts. Livret A discovery and history require separate
  evidence. The maintainer can validate that product locally.
- **Wise**. [Wise's sandbox](https://docs.wise.com/guides/developer/environments)
  supports simulated scenarios for developers with access. Its documented
  coverage differs from production. No Wise provider is registered.

## Sources

[Provider contract](../../src/provider.rs),
[CLI registry](../../src/main.rs),
[comparison](../../src/lib.rs),
[synthetic provider tests](../../src/provider_tests.rs),
[Fortuneo implementation](../../src/fortuneo/mod.rs),
[Fortuneo fixtures](../../src/fortuneo/tests.rs) and
[provider decision](../decisions/DEC-20261220-e531cc-provider-boundary.md).
