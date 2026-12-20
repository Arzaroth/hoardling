# Hoardling

Read [the brain](brain/BRAIN.md). Record rules and architecture choices in
[the decision register](brain/decisions/README.md). Run `mise run setup`, then
`mise run check` and `.repo/test` on Linux. Only use synthetic inputs in automation.
Never ask for banking secrets, record personal accounts or enable a payment action.

Use the new-repo skill to check for shared template updates. Run `mise run audit`
on committed history. For a branch based on local master, run
`BASE_REF=master mise run gate` before integrating it.

Local project on master. Publication, licence and merge strategy remain undecided.
No hosted OCR enrollment. For authorized PR work use the shared babysit-pr skill
and the two-attempt review cap. Use a single approved local review unless enrolled.
Release instructions live in [.claude/skills/release](.claude/skills/release/SKILL.md).
