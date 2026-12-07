# 017: One pull request of the phase stack into `main`, after the upstream merge

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; runs after 2026-12-14 · **Closes:** pre-Phase 8 item 13, HANDOFF "Open" item 4

## Decision

1. Phases stay stacked until the 2026-12-14 upstream merge (decisions 004 and 020) lands on top of the stack, together with this branch, `claude/pre-phase-8-decisions`.
2. Then **one pull request** takes the whole stack into the fork's `main`. `main` changes only through a PR (house rule 8), and the owner merges it.
3. Phase 8 branches from that `main`.

## Why

- `main` is still upstream at `ef9ac9ac` (2026-11-13).
- `release.yml` builds from the `release` branch and runs a nightly dry run on `main`, so Phase 8's native builds need the work on `main`.
- Merging before the upstream merge would land the craft-libs move on `main` as a second large change.

## Not decided here

Opening the PR is still a step that needs the owner's word at the time. No PR has been opened.
