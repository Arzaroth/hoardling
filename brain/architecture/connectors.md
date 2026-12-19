# Direct Fortuneo access

## Clean-room process

A separate reader examined the signed May 2026 Fortuneo module and its
installed framework offline. The reader provided a behavior-only description
of the customer sign-in, session and account messages. The Rust implementer
worked from that description and created new synthetic examples. No connector
source, executable module or mobile application is part of the build.
The reference digest and assumptions are in the
[decision record](../decisions/DEC-20261219-8ad295-fortuneo-http.md).

## Session boundary

The CLI permits one interactive sign-in. It requests the public site
configuration and uses the website's public client identifier. Rust handles
the customer's private inputs, the OAuth exchange and an in-memory cookie
jar. Automatic retries, proxy discovery and redirect following are disabled.
The two expected sign-in locations must point to the fixed customer landing
page. Only HTTPS requests to the customer and API hosts are constructed.

The probe uses a fresh random PKCE verifier and the observed padded Base64
challenge format. It requests no remembered login. The reference used a
longer verifier and requested a remembered login. Acceptance of these choices
is unverified. The reference does not establish how to complete an additional
challenge for this flow. The probe stops at recognized challenges and rejects
unexpected redirects. It never switches to a second credential submission.

On HTTP 401 or 403, the client checks the verification header, the validated
callback and up to 64 KiB of response content for known JSON or HTML
verification markers. An explicit `SCA_REQUESTED` result takes precedence
over generic markers. The client mentions SMS only when the response also
lists that method. It never uses the challenge token or destination details.
It discards oversized or unreadable bodies. Only
fixed messages and the numeric status can appear in diagnostics. Both a
possible challenge and an unexplained denial end the session.

The account holder observed a separate SMS verification step after delivery
in the web client. The password field has different meanings in the two
stages. The user-entered SMS code is proof for that challenge. Only the bank
can issue the authorization result. A pending challenge takes precedence
over a code in a redirect. The probe has no SMS continuation.

The client requests the account overview, selects one current account link
on the expected origin and path, and reads an opaque identifier from the
detail page without executing JavaScript. It uses portal cookies for the
balance and history reads. The second account identifier must match before
requesting that account's data.

The launcher disables core dumps. The CLI clears its input strings on drop
and never saves a session or dumps a response. Copies may exist in process
memory, network buffers or swap. Each process starts over. Normal bank-side
logs and session lifetimes are outside its control.

## Sources

[Launcher](../../probe), [terminal boundary](../../src/main.rs),
[session](../../src/fortuneo/mod.rs), [sign-in](../../src/fortuneo/auth.rs),
[read operations](../../src/fortuneo/account.rs) and
[synthetic exchanges](../../src/fortuneo/tests.rs).
