# DEC-20261220-8c8ff8 Local session

**Kind** ADR

**Status** active

**Who** The maintainer requested local session reuse. The implementer chose explicit opt-in, a Linux session keyring, a single slot and a five-minute limit.

**When** 2026-12-20

**What** Keep the default probe process-local. With `--session`, consume the previous entry once or sign in normally when absent. Save eligible root-path Secure and HttpOnly cookies issued by the API at token exchange or during reads. Keep their original expiry and a fixed deadline five minutes after authorization. Save after agreement, a read-stage 404 without a verification header, or a local decoding failure on a checked JSON response for the history format, account or transactions. Stop without saving on denial, another challenge, a bank error, malformed JSON, cancellation or disagreement. Never extend the deadline on reuse. A failed resume cannot trigger sign-in. Clear the local copy with `--forget-session`.

**Why** Testing the modern reader may take several launches. The original rule saved after agreement or a missing route. A subsequent run received history JSON but failed a local parser check. The maintainer requested retention after this failure because sign-in had succeeded. Keeping a short session available avoids repeating SMS verification while diagnosing the route.

**Where** `Cargo.toml`, `Cargo.lock`, `src/terminal.rs#live`, `src/fortuneo/mod.rs#run_session`, `src/fortuneo/account.rs#read_json`, `src/fortuneo/local.rs#Vault`, `src/fortuneo/local.rs#Cookies`

**Tests** `src/fortuneo/local.rs` exercises cookie scope, expiry, rotation, invalidation and locking. `src/fortuneo/tests.rs` exercises reuse in a child process with a distinct synthetic key, 404 handling, reuse across decoding errors, balance verification and rejection. `tests/cli.rs` checks flags and terminal requirements.

**Evidence** The existing client uses cookies and keeps remembered login disabled. The Linux [session keyring](https://man7.org/linux/man-pages/man7/session-keyring.7.html) can be inherited by multiple processes. The [key timeout](https://man7.org/linux/man-pages/man3/keyctl_set_timeout.3.html) limits kernel retention. Synthetic results cannot prove which cookies Fortuneo issues or accepts.

**Revisit** Before allowing multiple profiles, longer retention, another operating system or unattended reads.

**Alternatives** A file would outlive the login. A background process would need another communication interface. Retaining passwords, SMS challenges or refresh credentials would change the authentication boundary.

**Consequences** Other processes with access to the same keyring may access the cookies. Treat them as sign-in secrets. There is no durable fallback. A crash or failed comparison may require a new sign-in. Forgetting the entry does not revoke the server session. Do not retain account data, authorization codes, SMS details or token response bodies.
