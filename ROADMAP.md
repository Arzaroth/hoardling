# Roadmap

The backlog in delivery order, with open questions for each milestone.
See the [glossary](brain/glossary.md) and [decision register](brain/decisions/README.md).

## M1 - Direct read feasibility

- [x] Implement a browser-free Rust HTTP session and exercise it with synthetic responses.
- [x] Support one confirmed SMS continuation in the same interactive session.
- [x] Implement the modern current account reader and exercise both history formats offline.
- [x] Reach account discovery from Rust after SMS verification and token exchange without a browser.
- [x] Compare two synthetic account reads and retain identical transactions in the comparison.
- [x] Verify Fortuneo privately and compare the balance to the bank.
- [ ] Verify independent discovery of a Caisse d’Épargne Livret A and its history.
- [x] Verify short-term session reuse between Linux probe runs privately.
- [x] Exercise a second provider offline with synthetic savings data.
- [x] Show the website session estimate and two-minute warning without forcing expiry.
- [x] Search web reports and include named balances and masked virtual card sources.
- [x] Show the active sign-in time and SMS use, and distinguish saved copies from fresh reads.
- [ ] Measure reauthentication requirements and distinguish repeatable access from cached results.

## M2 - Account reads and phone feasibility

- [x] Separate explicit sign-in, a single refresh and a timestamped in-memory reading.
- [x] Test expiry, account isolation and incomplete refreshes offline.
- [x] Build the Rust library for Android ARM64.
- [ ] Build the Rust library with the iPhone SDK.
- [x] Connect a Flutter account screen to the engine with synthetic data.
- [x] Build a separate private Android reader for explicit Fortuneo sign-in and encrypted offline access.
- [ ] Verify a live balance and history privately on a physical Android phone.
- [x] Protect synthetic Android readings with biometric unlock and lock on background.
- [ ] Verify fresh reads with at most one manual password entry per month when biometrics are enabled. Track SMS challenges separately.
- [ ] Test explicit password manager selection and cancellation without passing credentials through the JSON bridge.

- [ ] Prove the direct read path on Android and iOS before choosing the permanent engine.
- [x] Test cancellation, bank refusal, biometric return and snapshot isolation with synthetic Android inputs.
- [x] Support multiple EUR accounts, balance-only products and longer cursor feeds in the private reader.
- [ ] Verify product and history coverage on a physical phone, including savings and mortgages.

## M3 - Native banking actions

Follow the [separate plan and acceptance tests](brain/features/native-actions.md).
Each capability needs a supported provider contract and its own delivery scope.

- [x] Restrict installed builds to actual bank readings and keep fixtures in tests.
- [x] Read Fortuneo transfer accounts, recipients, pair limits and current account card status natively.
- [x] Add native reports for account details, forecasts, alerts, cards, virtual cards, virtual card activity, message subjects and service request statuses.
- [x] Implement the private standard transfer and virtual card request flows through bank approval status with synthetic tests.
- [x] Search dated EUR activity in memory and handle a separate document code before PDF export.
- [x] Offer an explicitly confirmed name correction for eligible close matches and verify the result offline.
- [x] Distinguish known transfer validation responses and retain the warning until manual reconciliation.
- [x] Support bank-linked receipt generation, bounded status checks and Android PDF export offline.
- [x] Drill into virtual card activity by card and show purchase totals and the calculated remainder.
- [x] Review standard and eligible scheduled internal transfers and verify bank approval handling with synthetic responses.
- [x] Search alternate bank labels and display card operation warnings in live activity.
- [x] Show inbox page totals, message tags and the bank's unread count.
- [x] Support inbox attachments, confirmed message deletion, contact files and responses to missing document requests.
- [x] Handle bank-offered operation SMS for transfers and virtual cards with explicit selection and confirmation.
- [x] Check pending approvals for expiry or cancellation and support confirmed withdrawal.
- [x] Review all-card alert subscriptions and delivery changes, filter statements by type and search direct debits by mandate or amount.
- [x] Open forecast breakdowns, deferred card dates and bank-linked payment details.
- [x] Add statement search, history export, direct debits, scheduled order lists, messages, alert thresholds and geographic protection.
- [x] Show beneficiary activation, linked cards and weekly limit options. Retain the reviewed transfer for on-demand order checks.
- [x] Add reviewed calendar and instant transfers, instant status, existing virtual card controls, card settings and beneficiary name and label changes in the private prototype.

- [ ] Verify the new read contracts against authorized bank responses. Confirm treatment of inactive recipients and missing limits.
- [ ] Obtain authorized provider access and verify approval and status in a bank test environment.

Live provider milestones follow below.

- [ ] Manage beneficiaries and check when a new recipient becomes eligible.
- [ ] Prepare, review and submit a one-time transfer.
- [ ] Create, inspect, change and cancel future and recurring transfers.
- [ ] List cards and manage supported settings.
- [ ] Issue and manage Fortuneo virtual cards on eligible cards.

## Later

- [ ] Evaluate Wise support separately.

## Not planned

- A commercial aggregator or a Hoardling backend.
- Uploading banking data to Tacite.
