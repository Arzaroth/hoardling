# DEC-20261220-69fbbb Shared repository checks

**Kind** Rule

**Status** active

**Who** The maintainer requested a baseline sync. The implementer used the current new-repo template and kept the synthetic Rust workload and coverage policy unchanged.

**When** 2026-12-20

**What** Check the managed files against the shared template as well as the local manifest. Match Git paths case-sensitively and require content changes for revised decisions. Pin uv for scanner setup, limit diagnostic output and compare the synthetic workload from the unique merge base with a 60-second limit per sample. Keep the event commits in the report.

**Why** A consistent local manifest can still describe an old template. The shared checks catch outdated rules, avoid exposing matched source lines in logs and keep unrelated base changes out of comparisons.

**Where** `.repo/baseline.json`, `.repo/stack.py#matches`, `.repo/brain.py#validate`, `.repo/decisions.py#check_range`, `.repo/betterleaks.toml`, `.repo/scan`, `.repo/security.py#semgrep_report`, `.repo/evidence.py#measure`, `.github/workflows/baseline.yml`, `.github/workflows/evidence.yml`

**Tests** `mise-tasks/gate` checks the committed change against its base. `mise-tasks/audit` checks the full history and decision coverage. `.repo/scenario.py#prepare` builds the synthetic account test for each revision.

**Evidence** The local manifest passed at c0afd66 while the new-repo template at 19a58df reported ten differences including the manifest.

**Revisit** When the shared template changes or the comparison workload needs a different time limit.
