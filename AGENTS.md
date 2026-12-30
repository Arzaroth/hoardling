# Hoardling

Read [the brain](brain/BRAIN.md). Record rules and architecture choices in
[the decision register](brain/decisions/README.md). Run `mise run setup`, then
`mise run check` and `.repo/test` on Linux. Only use synthetic inputs in automation.
Never ask for banking secrets or record personal accounts.
The reader and refresh paths stay read-only. Plan and implement bank changes
in separate, explicitly scoped work following [the native actions plan](brain/features/native-actions.md).
Use synthetic fixtures in development. Live transfers, beneficiary changes,
card changes and virtual card issuance require separate authorization and
explicit confirmation by the account holder for each action.

Use the new-repo skill to check for shared template updates. Run `mise run audit`
on committed history. Fetch the PR target and run
`BASE_REF=origin/master mise run gate` for changes targeting master.

[Arzaroth/hoardling](https://github.com/Arzaroth/hoardling) is public on GitHub.
Use topic branches, the shared babysit-pr skill and a ready PR for every
change. Merge through GitHub after checks and review. Never push
directly to the default branch. Check [reviewer limits](.repo/reviewers.json)
before pushing. There is no hosted OCR enrollment. Keep the
single approved local review limit. Continue fixing verified defects, especially
High and Critical findings, even after that review. Verify corrections directly
and respect all required checks and approvals.
Release instructions live in [.claude/skills/release](.claude/skills/release/SKILL.md).
