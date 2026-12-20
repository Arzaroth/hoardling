# Direct Fortuneo access

## Clean-room process

A separate reader examined the signed May 2026 Fortuneo module and its
installed framework offline. The reader provided a behavior-only description
of the customer sign-in, session and account messages. The Rust implementer
worked from that description and created new synthetic examples. No connector
source, executable module or mobile application is part of the build.
The [original decision](../decisions/DEC-20261219-8ad295-fortuneo-http.md)
records the reference digest. The account holder supplied the additional
observations behind the [SMS decision](../decisions/DEC-20261219-8c3a13-sign-in-sms.md).
The [web client review](fortuneo-web.md) compares the full read-only flow
against published scripts. It documents the interface split after sign-in.
The tests use invented session data.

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
is unverified. The client never retries the password.

## SMS verification

Only the response to the initial password submission can start an SMS
continuation. It must be an HTTP 403 with no redirect location and an
explicit verification request. The client requires a temporary credential,
an operation reference and exactly one usable SMS destination from that
response. It accepts no challenge details from the command line or storage.
Generic denials, other methods and ambiguous destinations stop the session.

After local confirmation, the probe makes one delivery request. The
temporary credential is confined to that request. The delivery response
must be successful and either empty or a JSON object without error or
challenge markers. The probe limits both challenge and delivery bodies
to 64 KiB. An accepted response cannot prove that the SMS arrived.

One numeric code can be submitted in the same sign-in session. Both SMS
delivery and code verification carry the operation reference from the
original challenge. Only the reference survives the delivery step in the
SMS handler. The form builder takes a copy before the local reference is
cleared. The temporary bearer credential is never sent with the code.

Static inspection of the [public web client](https://mabanque.assets.fortuneo.fr/front-authentication/8953217d/assets/C8z624h3.js)
showed the same operation reference in both steps. This establishes a
request difference in the earlier probe. The cause of the bank's error
remains unknown. See the [evidence and limits](../decisions/DEC-20261219-8c3a13-sign-in-sms.md).

The probe assumes the original customer ID, authorization session and
customer space apply to the second factor. HTTP 2xx, 302 and 303 verification responses
must have exactly one `Location` header for the fixed landing page with
one nonempty authorization code in the fragment. The client never follows
that URL. For 2xx it also checks the body, allowing up to 64 KiB of empty
content or a JSON object without error or challenge markers. No code is
extracted from the body. A missing callback, conflicting markers or
repeated challenge ends the attempt. Callback errors map to fixed local
messages. Even an empty error field stops the probe. Arbitrary error
descriptions are never printed. There is no SMS handling during account reads.

## Account reads

The probe stops on first-time setup. It retains the earlier customer-area
access check and HTML discovery path. The current web client can instead
open a different interface and receive account balances separately.

The client requests the account overview, selects one current account link
on the expected origin and path, and reads an opaque identifier from the
detail page without executing JavaScript. It uses portal cookies for the
balance and history reads. The second account identifier must match before
requesting that account's data. The probe requires a single EUR balance
entry. It reads a plain transaction array or the array in a transactions
object and stops if a continuation is present. The [read completeness
rule](../decisions/DEC-20261220-1bfd92-read-completeness.md) records these
limits.

The launcher disables core dumps. The CLI clears its input strings on drop
and never saves a session or dumps a response. Copies may exist in process
memory, network buffers or swap. Each process starts over. Normal bank-side
logs and session lifetimes are outside its control.

## Sources

[Launcher](../../probe), [terminal boundary](../../src/main.rs),
[session](../../src/fortuneo/mod.rs), [sign-in](../../src/fortuneo/auth.rs),
[SMS verification](../../src/fortuneo/sms.rs),
[read operations](../../src/fortuneo/account.rs) and
[synthetic exchanges](../../src/fortuneo/tests.rs).
