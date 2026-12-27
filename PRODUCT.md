# Product
<!-- impeccable:product-schema 1 -->

## Platform
android

## Users
The owner wants a private daily Android banking app, starting with Fortuneo and leaving room for other banks.

## Product Purpose
Check balances and activity quickly and reach the bank’s services natively. The goal is parity with the customer website. Each operation still needs a verified contract.

## Operating Context
The owner uses biometrics, a password manager and bank challenges. Show when saved information was received. Fresh data uses the signed-in session or an explicit sign-in.

## Capabilities and Constraints
Show real provider information only. Keep the interface in English and preserve the original bank labels. No simulated accounts, browser handoffs or automatic approvals. Use synthetic inputs for tests. The private app uses Flutter with a Rust reader.

## Accessibility & Inclusion
Preserve reduced motion, large text, light and dark themes and Android touch targets.
