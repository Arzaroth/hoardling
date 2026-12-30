# DEC-20261230-ffb1aa GitHub checks

**Kind** ADR

**Status** active

**Who** The owner requested the shared repository setup for public GitHub hosting.

**When** 2026-12-30

**What** Use the shared workflows and check the branch size against the configured CodeRabbit limit. Use the runner's Python 3 for repository scripts. Keep the scanner tools pinned by the template.

**Why** The Python connector was retired in c264b1b. Its project interpreter pin made the standalone scanner install depend on a missing local interpreter. The application uses Rust and Flutter.

**Where** `.mise.toml`, `.github/workflows/baseline.yml`, `.github/workflows/evidence.yml`, `.repo/baseline.json`, `.repo/reviewers.json`, `.repo/reviewers.py`, `mise-tasks/check`, `mise-tasks/gate`, `AGENTS.md`

**Tests** `mise-tasks/gate` validates the branch limits and scans new findings. `mise-tasks/audit` checks all tracked decisions and history.

**Evidence** GitHub Actions run 52844394704 failed installing Semgrep before scanning because the runner lacked the project's Python 3.12.14.

**Revisit** If a project dependency needs a specific Python version or reviewer enrollment changes.

**Alternatives** Adding Python to the scanner workflow would introduce a local variant of a shared file.

**Consequences** Developers need Python 3 on their path. The file limit does not attest to a hosted review.
