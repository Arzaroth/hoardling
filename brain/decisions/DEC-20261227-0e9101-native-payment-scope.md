# DEC-20261227-0e9101 Native payment scope

**Kind** ADR

**Status** active

**Who** The maintainer requested a rule change and separate planning for native bank actions. The implementer separated provider capabilities, approval and recovery from reading.

**When** 2026-12-27

**What** Allow separately scoped native transfer, beneficiary, card control and virtual card work. Keep the existing app read-only. Require a supported contract, synthetic tests and explicit account-holder confirmation for each live action. A refresh or login cannot initiate an action.

**Why** A read result is safe to retry manually in many situations where a repeated bank instruction could cause a duplicate payment or an unwanted change.

**Where** `AGENTS.md`, `ROADMAP.md`, `brain/features/native-actions.md`

**Tests** `brain/features/native-actions.md` lists acceptance cases for each capability. Run `mise-tasks/gate` on each implementation. No payment is part of this change.

**Evidence** The maintainer explicitly chose separate native payment planning on 2026-12-27.

**Revisit** Before each capability is implemented or enabled.

**Alternatives** A blanket prohibition prevents implementation even in a synthetic provider. Extending the current refresh path to make changes would blur approval boundaries.

**Consequences** The new rule permits future work without authorizing live payments now. Bank approval remains independent of biometric app unlock.
