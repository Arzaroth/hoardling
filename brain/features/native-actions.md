# Native banking actions

The [scope decision](../decisions/DEC-20261227-0e9101-native-payment-scope.md)
allows separately authorized work on bank changes. The [real accounts decision](../decisions/DEC-20261227-8bd046-real-accounts-only.md)
keeps synthetic providers in tests. The app has no simulated banking mode.

## Live access

The [customer website review](../architecture/fortuneo-web-actions.md)
covers a separate route from the provider API below. The transfer screen
prefers app approval when offered. A successful SMS login does not guarantee
SMS approval. No live Hoardling submission was tested.

The [Arkéa capability table](https://getarkea.com/en/psd2/compliance/)
lists beneficiary access and standard, instant and scheduled payment initiation
for Fortuneo. It does not establish beneficiary write access or card controls.
[Arkéa's payment service](https://getarkea.com/fr/products/8dda88ff-98e6-4cf9-91fc-63b015aa9d37/)
requires an eligible payment provider. Hoardling has no verified entitlement
or bank test credentials. The prototype uses the customer session for separately confirmed actions.

The [native service decision](../decisions/DEC-20261227-c7bca6-fortuneo-action-origin.md)
replaces the customer site shortcut. The [native screen](../../app/lib/src/fortuneo_services.dart)
requests the bank's transfer directory and limits for one selected pair,
or checks for an active card. The [report views](../architecture/connectors.md#additional-service-reports)
also show card service states, active virtual cards and their activity, account
details, forecasts, bank alerts, message summaries and service requests. The browser does not open. Recipients
include any internal accounts in the transfer list. Reported ranges are
informational. A local comparison never initiates a payment. The app keeps
payees out of the encrypted account snapshot.

## Private prototype coverage

The [scope for this build](../decisions/DEC-20261227-d574c4-fortuneo-parity.md)
permits native implementation and synthetic tests. It grants no live testing
authority. The prototype can issue real requests when the owner confirms.

| Area | Available | Missing or unverified |
| --- | --- | --- |
| Transfers | Eligible internal transfers, external name checks, bank purpose list, standard, eligible instant and scheduled EUR requests, four recurring intervals, approval, experimental order status and instant delivery checks | Live internal transfers, standard and scheduled state response verification, settlement lookup, fees and timing quote, editing or cancelling existing orders |
| Beneficiaries | External account and recipient lists, activation state and date, BIC search, name checks, confirmed close-match corrections and edits to holder name or personal label | Adding, replacing an IBAN and removal |
| Cards | Read linked accounts, service eligibility and weekly limit options, review eligible contactless, internet blocking and geographic settings, issue virtual cards, reveal, inspect purchases and totals from activity and delete an existing active virtual card | Limit changes, temporary lock and opposition |
| Accounts | IBAN, forecasts with expected debits, pending cards, cheque holds and deferred dates, searchable bank references, card warnings, supported card and transfer details, experimental receipt export, statement type search up to 100 results and PDF export with optional document OTP, filtered direct debits, mandates, bank ZIP export and in-memory EUR history search | Live receipt links, other document challenges, mandate edits and complete in-app transaction coverage |
| Correspondence | Inbox totals, message tags, unread count and filter, message deletion, supported PDF and image attachments, contact topics and missing-document responses | Other file types, blocked topics and separate procedures |
| Security | Enrolled approval devices, bank biometric status and pending registration | Registering or revoking a device |
| Alerts | Create card notifications and change delivery or eligible EUR thresholds across all cards | Separate account subscription creation and deletion |

The [web and Android comparison](../architecture/fortuneo-web-actions.md#offline-comparison-with-the-android-app)
records the remaining confirmation gaps and the verified beneficiary label rules.

The [internal transfer decision](../decisions/DEC-20261227-bacf0e-fortuneo-own-accounts.md)
covers EUR transfers between two accounts held by the signed-in customer.
At least one must be a current account. The prototype excludes instant
execution and scheduling from savings. It supports the existing app and
SMS approval paths. Other approval methods still require checking Fortuneo.

The [activity label decision](../decisions/DEC-20261228-03adf8-fortuneo-activity-labels.md)
covers the extra labels and notices available with fresh transactions.
Searching these fields stays on the phone.

The [virtual purchase lookup](../decisions/DEC-20261227-4fdfc5-fortuneo-card-purchases.md)
also works for historical cards linked from activity. The calculated
remainder can differ from the available amount shown for a current card.

The [transfer notice decision](../decisions/DEC-20261227-d26f42-fortuneo-transfer-responses.md)
covers possible duplicates, missing purpose, insufficient funds, profile
restrictions and instant processing restrictions. Duplicate overrides are
unavailable. The account holder must check the bank before clearing a warning.

The [name check decision](../decisions/DEC-20261227-f82984-fortuneo-name-check.md)
covers the bank's suggested correction for an active external beneficiary.
An external payment still requires a fresh selection and a matching name.

The [operation code decision](../decisions/DEC-20261227-98607d-fortuneo-operation-code.md)
covers the SMS path when app approval is absent. Voice, security questions
and challenge-free submission remain unsupported. The captured bank
transactions used app approval. The SMS path has synthetic tests only.

The [forecast views](../decisions/DEC-20261227-1a88f7-fortuneo-activity.md)
follow the customer web client’s read requests. The [activity detail view](../decisions/DEC-20261227-bd6c32-fortuneo-transaction-details.md)
requires a matching bank link. The [receipt flow](../decisions/DEC-20261227-c2cb21-fortuneo-transfer-receipts.md)
uses the payment's own receipt link and the bank's download link.
The web client shows the sequence. No successful receipt or concrete link
shape was captured. Unsupported links leave payment details available.

The [withdrawal decision](../decisions/DEC-20261227-aa80f8-fortuneo-approval-withdrawal.md)
covers a pending transfer or virtual card approval in the current session.
Completed payments and scheduled orders have separate lifecycles.

The [card alert decision](../decisions/DEC-20261227-5028df-fortuneo-alerts.md)
covers the web client's five notification categories. Removing the last
channel turns delivery off. The subscription remains. The captured account
balance alert form uses a separate flow with no verified success response.

The remaining acceptance criteria below apply before relying on these
operations for daily use. Keep the official app for approval and recovery.

## 1. Establish the bank contract

For each operation, record the supported interface, required bank authorization,
account and card eligibility, available test environment, validation rules,
approval steps and status lookup. Confirm that Hoardling can use the interface.
A feature in the bank's own app does not establish access for an independent app.
Start with a synthetic provider that records test calls in memory. Keep unavailable
actions out of the production UI. A signed-in session alone cannot authorize a write.

Expose capabilities per provider and per eligible account or card. Keep virtual
cards specific to Fortuneo until another provider has a verified contract.
Create a separate action interface with draft, bank validation, review,
approval, submission and status. An account refresh can never call it.
Local biometric unlock protects the app. It cannot replace bank authorization.
A sign-in SMS must never be accepted as a payment approval.

## 2. Deliver one capability at a time

| Delivery | User flow | Acceptance checks with synthetic data |
| --- | --- | --- |
| Beneficiaries | List eligible recipients, add, edit or remove, review the name and IBAN, confirm with the bank, then reload the list. Show a pending activation date when supplied. | Reject invalid or duplicate details. Require a new review after any change. Never simulate editing by silently deleting and recreating. Test an inactive beneficiary and a cancelled approval. |
| One-time transfers | Select debit account, beneficiary, currency, amount, reference and requested execution type. Present bank-confirmed recipient, fees, execution date and total before explicit confirmation. Show the resulting bank status. | Test wrong account, name mismatch, amount precision, changed quote, insufficient funds, cancellation, duplicate taps, timeout after submission and rejection. |
| Scheduled transfers | List upcoming orders. Choose a future date or recurrence, start and optional end. Show the next execution and bank cutoff. Review and approve creation, changes and cancellation separately. | Test holidays, month ends, cutoffs, an order executing during cancellation and a change to an already approved schedule. Distinguish cancelling one occurrence from ending the series. |
| Cards and settings | List masked cards, linked accounts and bank-reported status. Show only supported controls such as limits, temporary lock or online use. Review old and new values and any duration, then re-read the card after approval. | Test two cards on one account, unavailable controls, bank refusal, stale limits, cancellation and expired changes. Keep permanent opposition distinct from a temporary lock. |
| Fortuneo virtual cards | Select an eligible source card and review the bank-supported amount, validity and use rules. Confirm issuance, reveal details only on demand and offer management or cancellation when supported. | Test ineligible cards, expired authorization, uncertain issuance and revocation. Never persist or log the full number, security code or approval material. Hide details immediately on background. |

## 3. Handle uncertain outcomes

Bind approval to the reviewed account, exact operation and immutable details.
An edit, account switch or expired challenge invalidates approval. Leaving
the app hides sensitive information and cannot submit an action. A return from
bank approval must match the pending operation and retrieve its status.
Prevent duplicate submission. Use a bank-provided idempotency mechanism
where supported. If the result is unknown, show that state and reconcile
with the bank before allowing another attempt. Never automatically replay
a write on connectivity loss, sign-in or restart.

Require a supported test environment and independent validation of approval
binding and recovery for each live capability. No automated test may touch a
real account. A live trial requires separate authorization and the account
holder's own final approval. Release only capabilities that pass their checks.

## Sources

The [reader boundary](../architecture/read-engine.md) and
[provider guide](../architecture/providers.md) cover the existing read path.
The [provider interface](../../src/provider.rs), [Android worker](../../bridge/src/live.rs)
and [sign-in tests](../../app/test/personal_test.dart) define the behavior
that future actions must keep isolated.
Fortuneo describes [transfers](https://www.fortuneo.fr/compte-bancaire/virements),
[standing orders](https://www.fortuneo.fr/faq/comment-mettre-en-place-un-virement-permanent),
[beneficiary registration](https://www.fortuneo.fr/faq/comment-enregistrer-un-nouveau-rib-ou-compte-externe),
[card limits](https://www.fortuneo.fr/faq/comment-modifier-le-plafond-de-retrait-ou-de-paiement-de-ma-carte-bancaire)
and [virtual cards](https://www.fortuneo.fr/compte-bancaire/carte-bancaire-virtuelle)
for its customers. These pages describe user workflows. They do not specify
a third-party write API.
