# DEC-20261219-c57b9e Local toolchain

**Kind** Rule

**Status** superseded

**Who** The maintainer chose the provisional icon and deferred licensing. The agent applied the shared repository baseline.

**When** 2026-12-19

**What** Use pinned Python and uv for experiments and enforce 98% application line coverage. Run pull requests on disposable hosted runners. Keep the project local pending publication decisions.

**Why** Reproducible offline tests avoid customer data and exercise the real dependency versions. The runner needs no persistent credentials.

**Where** `.mise.toml`, `.gitignore`, `pyproject.toml`, `uv.lock`, `icon.svg`, `.agents/skills/*`, `.github/workflows/*`, `mise-tasks/**`, `.repo/**`

**Tests** `.repo/test` checks line coverage. `.repo/lint` checks types, formatting and lint.

**Evidence** Shared project configuration and verified prior offline experiment.

**Revisit** Before any public release or a change to the runtime.
