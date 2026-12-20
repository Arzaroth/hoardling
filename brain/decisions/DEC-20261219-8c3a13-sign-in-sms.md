# DEC-20261219-8c3a13 One SMS verification per sign-in

**Kind** ADR

**Status** active

**Supersedes** DEC-20261219-8ad295

**Who** The maintainer requested direct SMS sign-in from the Rust client. The implementer chose explicit confirmation, one delivery attempt, one verification attempt and fixed diagnostics.

**When** 2026-12-19

**What** Allow a single SMS continuation only for an explicit, complete challenge from the initial password submission. Bind it to this process, authorization session and the same challenge operation for delivery and verification. Require one unambiguous SMS option, consent in the private terminal and a numeric code entered locally. All other challenges remain terminal. No payment actions, automatic retries, browser, intermediary, account store or saved challenges. The original process-only rule for authenticated sessions now has an [opt-in exception](DEC-20261220-8c8ff8-local-session.md).

**Why** The customer sign-in can return a challenge before any message has been requested. Treating every 403 as a rejection prevents legitimate second-factor verification. Treating every challenge as permission to send a message would allow unintended deliveries.

**Where** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs#Snapshot`, `src/terminal.rs#live`, `src/fortuneo/mod.rs#Session`, `src/fortuneo/auth.rs#sign_in`, `src/fortuneo/sms.rs#verify_sign_in_sms`, `src/fortuneo/account.rs#read`, `probe`, `.mise.toml`, `.gitignore`, `icon.svg`, `.agents/skills/*`, `.github/workflows/*`, `mise-tasks/**`, `.repo/**`

**Tests** `src/fortuneo/tests.rs` exercises the full synthetic session, including SMS, cancellation, ambiguity and denial. `tests/cli.rs` checks interactive-only input. `tests/account.rs` checks balance and history comparisons. `.repo/test` enforces 98% application line coverage.

**Evidence** The maintainer observed a separate SMS delivery request and code verification in the web client. The earlier independent reader established the base sign-in and read contract. The maintainer later received a sign-in SMS and reached the former redirect-only check, which rejected all HTTP 2xx replies. A later HTTP 200 response reached the callback error check. The error value was discarded and its cause is unknown. The fixtures use invented data. Live completion is unverified.

**Web client evidence** On 2026-12-20 the implementer inspected the [published sign-in module](https://mabanque.assets.fortuneo.fr/front-authentication/8953217d/assets/C8z624h3.js) offline (SHA-256 `c4aa2c6b00c449fb0b738e699810a0c302a579d4e3063d2d81f657eff71fe2f1`). The delivery and verification forms both use the challenge operation reference. REA 7.0.0 reached its alias limit on the full module (`ev_e2dda10a440cda79cc72b6c7ed70256238d0deef7648bcf63fb05998f6e42ab1`). Inspection of the two relevant functions and focused analysis (`ev_cfe266a04c658b0bb93fa6770de6146bd8dcdca0af10d67811fe7d77e6b5f679`) established the static field mapping only. Dynamic dependencies and server behavior remain unverified.

**Limits** Use the two fixed Fortuneo origins with TLS verification, an in-memory cookie jar and no automatic redirects or proxy discovery. Limit challenges, delivery replies and 2xx verification bodies to 64 KiB. Only one validated bank callback in the Location header can lead to token exchange. Accept that header on 302, 303 or 2xx, checking 2xx bodies for conflicting signals first. Do not log, persist or accept externally supplied challenge data. Report callback errors through fixed local messages only. The implementer chose to stop even on empty or conflicting error fields to avoid using ambiguous results.

**Alternatives** Unconditional delivery would have side effects on a generic denial. Ending every sign-in on an SMS challenge prevents testing the requested flow.

**Consequences** A confirmed private run can send a real SMS. The client assumes a successful delivery response is empty or a JSON object without error markers, and verification returns a callback in the same format as the initial sign-in. An HTTP success status alone is insufficient. Changes to the website may interrupt the flow. Licensing and publication remain undecided.

**Revisit** Before supporting another method, multiple destinations, resending, storing a session or releasing the client.
