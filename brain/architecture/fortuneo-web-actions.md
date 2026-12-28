# Fortuneo website actions and approval

Reviewed on 27 December 2026 using public material and owner-supplied protocol evidence. This supplements
the [account reader review](fortuneo-web.md).

**The website supports transfers. An SMS-only replacement for the official
app remains unproven.** Arkéa's [payment provider requirements](https://getarkea.com/fr/products/8dda88ff-98e6-4cf9-91fc-63b015aa9d37/)
apply to its separate payment initiation service. They do not answer which
operations the bank would allow through an independent customer client.

## How transfer approval works

1. The [account menu][menu] takes the customer to a transfer screen.
   The [transfer client][transfer] has separate steps for choosing accounts,
   checking the beneficiary, reviewing the instruction and authorizing it.
   It can warn about a similar payment in the last 24 hours. Treat the
   bank's recipient check and any proposed name change as part of review.
2. The transfer UI chooses among methods returned for that operation.
   It prefers approval in the Fortuneo app when available, including when
   a code option is present. If a notification is missing, its help directs
   the customer to **Profil** then **Opérations à valider** in the app.
   I found no general switch to SMS on that screen.
3. The code flow supports SMS or a voice call, and a variant asks a
   security question as well. The UI also handles a refusal or a decision
   requiring no additional challenge. The server decides what is offered.
   A login SMS does not predict which branch an account or payment will get.
   Fortuneo's [strong authentication guide][sca] describes both channels.
4. Approval, registration and receipt of funds are distinct. The UI has
   separate outcomes for a registered order, receipt by the beneficiary,
   failure and a missing response from the receiving bank. In the last case
   it directs the customer to check the account. A missing response cannot
   authorize another submission.

## Coverage by operation

| Operation | Evidence for website use | Still unverified |
| --- | --- | --- |
| [One-time SEPA transfer][sepa] | The form supports amount, accounts, reference, execution date and an instant option. The transfer UI can report that instant execution is unavailable. | Eligibility, the offered approval method and the result for a specific account. |
| [Scheduled or recurring transfer][standing] | The UI offers monthly, quarterly, twice-yearly and annual recurrence. The [timing guide][timing] limits one-off scheduling to three months ahead and describes earlier debit value dates on non-working days. | Changing, cancelling or skipping an existing order, including cutoffs and approval methods. |
| Beneficiaries | The [addition guide][add] describes app, SMS or voice approval and a delay before first use. The [removal guide][remove] confirms deletion in the customer area. | Whether the customer can choose a channel, the removal challenge and arbitrary in-place edits. A suggested name correction during transfer review does not prove IBAN editing. |
| Card controls | The site documents [payment and withdrawal limits][limits], [internet protection and geographic restrictions][protection]. Internet protection has merchant exceptions. | Approval per setting. The [temporary lock instructions][lock] describe the mobile app. Website support for that lock is unclear. |
| Virtual cards | The account menu shows a separate service for active cards. The [website guide][virtual] covers amount and validity. The [FAQ][virtual-code] says a one-time code may be requested. | Code delivery channel, session continuity, and managing or revoking a previously issued number through an independent client. |

## Website session timing

On 28 December 2026 the supplied page-load capture included a module manifest
and website configuration. The layout used a 30-minute session setting, a
warning two minutes before the estimated end and a separate 15-minute idle
timer. It also scheduled a keepalive shortly before the 15-minute mark.
The presence of the closed timeout dialog in page HTML alone says nothing
about whether a session expired.

Hoardling reads the duration from the configuration it already requests.
The estimate starts when native sign-in succeeds. Idle handling and
keepalive behavior differ, so the app does not promise that the bank will
accept a request for the entire interval. Refresh does not reset the estimate.

The review followed the manifest and static imports for account items,
account actions, transactions, payments, banking alerts, the legacy website
container, navigation, cockpit, tabs and tasks. No session cookies or account
identifiers were used to fetch public modules. The payment client routes to
the external account manager. The legacy container loads bank-generated forms
on demand. Its JavaScript lacks the missing follow-up responses described below.

## Offline comparison with the Android app

On 28 December 2026 the review compared the two supplied web captures with
the [verified Android 17.0.1 package](fortuneo-mobile.md#package-evidence).
The four DEX files matched the signed base APK. The review followed calls,
request models and return types. No bank request was sent.

| Operation | Android finding | Evidence for Hoardling's website session |
| --- | --- | --- |
| Beneficiaries | The add, edit and delete commands open screens. The service behind those screens returns an external account for creation and no result body for removal. A separate approval flow references the mobile service origin and enrolled operation data. | The website submits a verification form for addition or removal. Neither resulting review nor the final response appears in the captures. The existing editor supports changing the name and label on a fixed account only. |
| Scheduled orders | The app has separate remote calls for removing a scheduled instruction and confirming a periodic change. The latter includes the next date and recurrence and returns a verification label. | The website list was empty. There is no example tying an existing row to edit, skip or cancel actions. |
| Cards | Eligibility, initialization, risk review and recording a limit increase are distinct mobile operations. The card screen has separate payment, withdrawal and opposition controls. | The website presents eligible amounts and a validation form. Its confirmation, challenge and resulting limit are missing. A blocking control does not establish a reversible whole-card lock. |
| Account alerts | The mobile client distinguishes creation from modification. | Captured web scripts use separate review forms for removal and suspension. Both balance-alert creation attempts returned HTTP 500. |
| Transfer receipts | The web client uses a link from payment details, then requests generation, status and download. | A supported concrete link and successful final receipt are still absent. The experimental exporter checks the payment identity and link before use. |

The mobile origin and enrolled approvals cannot be assumed to work with the
website session. Keep website cookies and approval material on their original
flow. Never infer success from the presence of a screen, the absence of an
exception in a different client or a successful sign-in.

The comparison did establish different rules for the two beneficiary edit
fields. The website binds the account holder to its Latin character validator
and the personal label to a broader validator. The label permits common French
accented letters, ligatures and punctuation. The [label decision](../decisions/DEC-20261228-f7d006-fortuneo-label-rules.md)
records the single-line subset supported by the native editor.

For a future offline review, prioritize sanitized examples from an existing
scheduled order and the receipt of a completed transfer. Keep field names,
types, status codes and relationships between placeholders. Exclude cookies,
tokens, codes, personal data and actual document contents. For missing write
outcomes use existing redacted records, bank documentation or an authorized
test environment. Do not perform a real change to produce an example.

## Implications for Hoardling

The [reader connection](../../src/fortuneo/mod.rs) exposes portfolio
reads and [optional native services](../../src/fortuneo/transfers.rs).
The transfer UI loads debit products, then retrieves limits for a selected
pair. Its three limit categories are standard, instant and scheduled.
The account menu checks a current account for an active card. Neither a
listed recipient nor an active card proves eligibility for an action.
The native reads follow these UI contracts using synthetic test fixtures. Its [sign-in code](../../src/fortuneo/auth.rs) verifies a login
challenge. Approval checks use a separate operation identifier.
The paged activity view covers only cards and withdrawals, so a missing
transfer there cannot establish failure.

The main unknown is whether an independent client can use the customer
workflow with bank authorization and retrieve a definitive result for
the same instruction. The [private implementation](../features/native-actions.md)
supports external EUR transfers, eligible internal transfers and virtual card requests.
The web client passes the source and destination providers through its
credit account request. It checks beneficiary names and instant eligibility
for BEN targets. Its scheduling logic excludes the supported savings sources.
The captures include a current account source and an external target.
Internal destinations have only been exercised with synthetic responses. The captured
transfer flow creates an order and requests approval against that order.
Both flows show challenge validation. Neither proves final settlement.
The virtual card flow includes a separate operation result. The app uses the
first 16 digits as displayed by the customer client. It hides the details on
background. No approval secrets or identifiers are written to disk.

The transfer client supplies the calendar payload and monthly, quarterly,
six-monthly and yearly intervals. A dated one-time order has an empty calendar.
The [timing guide][timing] specifies the three-month one-time limit. An instant
request must pass the website eligibility check. The observed probes failed.
After validation only the generated instant payment and its bank event can
establish delivery. A pending result requires another status check.

The two captured challenge replies offered XCANAL alongside ENR_EB.
The web clients check for XCANAL before SMS. Hoardling follows that
precedence. Only the simple SMS branch with a masked SMS destination
supports code delivery. A new review is required for delivery and for
the code itself. No bank code was requested during development.

The [operations decision](../decisions/DEC-20261227-069ca7-fortuneo-operations.md)
records the distinction between static client contracts and live verification.
Contactless activation was pending even with the radio button selected.
A card change requires a matching active card, an enabled form and a new
read after submission. The external account editor changes two text fields
on a fixed bank reference. Neither adding nor deleting a beneficiary has a
verified final confirmation flow. Alert creation returned an error.

For an approved test environment, check these cases before any live trial.

- Both methods offered, app only, code only, extra question, refusal,
  expired challenge and an unsupported method. Preserve the bank's choice.
- Changed recipient, amount or date after review, including a proposed
  name correction. Require a new review.
- Missing result after approval, delayed execution, restart and duplicate
  warning. Recover status for the original instruction without replay.

## Sources

The [scope decision](../decisions/DEC-20261227-0e9101-native-payment-scope.md)
separates reading from approval. See [reader tests](../../src/fortuneo/tests.rs)
for the sign-in boundary and [Android app tests](../../app/test/personal_test.dart)
for the native service views.


The public [customer area](https://mabanque.fortuneo.fr/mon-espace)
loads the [shell](https://mabanque.assets.fortuneo.fr/front-shell/assets/index-DC1ueRDq.js)
and [module manifest](https://mabanque.fortuneo.fr/manifest.json).
Static review followed published UI imports. No bank code was executed.
No account, authenticated page, action request or live challenge was used.
Static UI branches do not establish which features a customer receives,
whether a separate client is permitted, or whether the bank would accept
a particular session.

| Published asset | SHA-256 of decoded JavaScript |
| --- | --- |
| [Transfer client][transfer] | `09bf35d387f9e1ed017bf8e882adab2045c5a08945cc7bab97b54058ba243455` |
| [Account menu][menu] | `06e618d450ccaf68aff1eb64d897cd87cd3699eca877a6f1d863a3f63e72d8f8` |

[transfer]: https://mabanque.assets.fortuneo.fr/front-payment-request/c2cc1e88/assets/BBu3Y2QZ.js
[menu]: https://mabanque.assets.fortuneo.fr/front-account-items-actions/dbc49589/assets/ChPcNAuM.js
[sca]: https://www.fortuneo.fr/securite/proteger-operations-et-donnees/double-securite
[sepa]: https://www.fortuneo.fr/faq/comment-faire-un-virement-de-mon-compte-fortuneo-vers-un-compte-externe
[standing]: https://www.fortuneo.fr/faq/comment-mettre-en-place-un-virement-permanent
[timing]: https://www.fortuneo.fr/faq/quels-sont-les-delais-de-prise-en-compte-et-dates-de-valeur-des-virements
[add]: https://www.fortuneo.fr/faq/comment-enregistrer-un-nouveau-rib-ou-compte-externe
[remove]: https://www.fortuneo.fr/faq/comment-supprimer-un-compte-externe-un-iban
[limits]: https://www.fortuneo.fr/faq/comment-modifier-le-plafond-de-retrait-ou-de-paiement-de-ma-carte-bancaire
[protection]: https://www.fortuneo.fr/compte-bancaire/protection-carte-bancaire
[lock]: https://www.fortuneo.fr/compte-bancaire/notifications-paiement-carte
[virtual]: https://www.fortuneo.fr/compte-bancaire/carte-bancaire-virtuelle
[virtual-code]: https://www.fortuneo.fr/faq/comment-utiliser-le-paiement-securise-internet-pour-obtenir-un-numero-de-carte-bancaire-virtuelle
