# DEC-20261219-8ad295 Direct Fortuneo HTTP session

**Kind** ADR

**Status** superseded

**Supersedes** DEC-20261219-67e005

**Who** The maintainer requested a browser-free Rust client with a separate Woob reader. The implementer chose the transport, single-attempt policy and synthetic tests.

**When** 2026-12-19

**What** Use a local HTTPS session for a single customer-initiated read. Accept only the two Fortuneo origins, keep cookies in memory, disable automatic retries and redirects, and stop on additional verification. No browser, Woob dependency, intermediary, payment actions or saved account data.

**Why** Testing the customer sign-in and read contract directly addresses feasibility. A browser session and a comparison of fixtures alone cannot prove it. Restricting destinations and prompts reduces accidental disclosure.

**Where** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs#Snapshot`, `src/main.rs#live`, `src/fortuneo/mod.rs#Session`, `src/fortuneo/auth.rs#sign_in`, `src/fortuneo/account.rs#read`, `probe`, `.mise.toml`, `.gitignore`, `icon.svg`, `.agents/skills/*`, `.github/workflows/*`, `mise-tasks/**`, `.repo/**`

**Tests** `src/fortuneo/tests.rs` exercises the HTTP contract, stopping conditions and terminal echo with synthetic input. `tests/cli.rs` checks the terminal boundary and `tests/account.rs` checks exact cents, ambiguity and duplicate payments. `.repo/test` enforces 98% application line coverage.

**Evidence** An independent reader described observable message fields from the signed Fortuneo module dated 2026-05-01 (archive SHA-256 37c28efa6d278986a5f06542ecb408c337df9f2119c232fcc3debe56826c6d26) and Woob 3.7. The implementer received facts only. A subsequent private run reached HTTP 403 after sign-in submission. The original client discarded the error body, so its cause is unknown. A separate web sign-in confirmed that HTTP 403 can carry an explicit strong authentication requirement and that SMS delivery and verification are separate steps. The account holder observed the second factor being checked in a distinct authorization exchange. The probe has not completed that exchange.

**Alternatives** A mobile application inspection was unnecessary. The older form-based authentication flow is a separate protocol whose challenges cannot be assumed compatible with OAuth.

**Consequences** The public website contract may change. The probe may stop during authentication. Agreement covers only returned rows, which can include pending activity. Licensing remains undecided. The sleeping dragon is provisional.

**Denials** On HTTP 401 or 403, classify only recognized verification markers from the header, validated callback or bounded body (64 KiB). The implementer chose the cap to limit error processing. An explicit SCA_REQUESTED code takes priority over generic signals. Mention SMS only if offered. Never print the response, initiate delivery or infer that an SMS was sent. End the attempt regardless of classification.

**Revisit** Before supporting another challenge type, persisting a session or releasing the client.
