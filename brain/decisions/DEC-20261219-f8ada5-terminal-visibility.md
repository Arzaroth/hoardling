# DEC-20261219-f8ada5 Terminal visibility

**Kind** Rule

**Status** active

**Who** The maintainer requested visible customer ID and SMS code entry. The implementer chose to clear the prompt line after Enter.

**When** 2026-12-19

**What** Echo the customer ID and SMS code in the interactive terminal. Keep password, SMS confirmation and balance hidden. Attempt to clear each visible line after entry. Never include these values in diagnostics.

**Why** The user can check the digits before submitting a single sign-in attempt. Clearing the line reduces incidental exposure but cannot erase recordings or guarantee removal of wrapped lines.

**Where** `src/terminal.rs#prompt`, `src/fortuneo/auth.rs#sign_in`, `src/fortuneo/sms.rs#verify_sign_in_sms`, `src/fortuneo/mod.rs#run`

**Tests** `src/fortuneo/tests.rs` checks echo before Enter, hidden prompts, leading zeros and diagnostic privacy with synthetic data.

**Evidence** The maintainer explicitly identified these two fields when reporting the post-SMS failure.

**Revisit** Before adding a new input field, a nonterminal interface or session recording.
