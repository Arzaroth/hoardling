# DEC-20261228-f7d006 Fortuneo label rules

**Kind** ADR

**Status** active

**Who** Account holder and Codex

**When** 2026-12-28

**What** Use separate single-line rules for the 70-character holder name and 40-character personal label. Preserve the label through confirmation and reread.

**Why** Applying the holder rule to both fields rejected valid French labels. A UTF-8 byte limit also rejected valid labels.

**Where** `app/lib/src/workflow.dart`, `app/test/personal_test.dart`, `src/fortuneo/actions/forms.rs`, `src/fortuneo/tests/workflows.rs`

**Tests** Synthetic request, response and boundary cases in `src/fortuneo/tests/workflows.rs` and editor coverage in `app/test/personal_test.dart`.

**Evidence** The captured modification form specifies both lengths. The external account script assigns different validators, and the shared validator permits accented letters and additional punctuation. See the [offline review](../architecture/fortuneo-web-actions.md#offline-comparison-with-the-android-app).

**Revisit** If the website changes its validators, length limits or form encoding.

**Alternatives** Keeping a common character set would reject legitimate labels or accept unsupported names.

**Consequences** Control characters and line breaks stay unavailable. No new submission path or permission is introduced.
