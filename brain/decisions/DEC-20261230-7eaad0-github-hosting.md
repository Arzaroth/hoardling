# DEC-20261230-7eaad0 GitHub hosting

**Kind** ADR

**Status** active

**Who** Project owner

**When** 2026-12-30

**What** Publish the existing master history at [Arzaroth/hoardling](https://github.com/Arzaroth/hoardling). Use GitHub as origin with master as the default branch.

**Why** The owner requested public source hosting and a remote for the local repository.

**Where** `AGENTS.md`, `.claude/skills/release/SKILL.md`, `TODO.md`

**Tests** Compare the imported branch tip with local master. Run the full history audit with `mise-tasks/audit` and the branch gate with `mise-tasks/gate` against origin/master.

**Evidence** GitHub reported a public repository and master at `3a4ce3ed415b36570c930a3e3b747be2c3616a2c` after import.

**Revisit** If repository ownership or the default branch changes.

**Alternatives** Local-only development kept the history on one machine.

**Consequences** Changes now go through ready pull requests. Licensing and distribution remain open. No app release or live banking test is authorized by publishing the source.
