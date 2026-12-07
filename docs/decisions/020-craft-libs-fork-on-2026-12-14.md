# 020: On 2026-12-14, fork craft-libs unless the slots have merged

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; carried out by the scheduled 2026-12-14 check · **Closes:** pre-Phase 8 item 15, [decision 004](004-upstream-merge-deferred.md)

## Decision

On 2026-12-14, the fork plan's §0 rule applies with its "PR open" branch decided. If [#4410](https://github.com/storytold/craft-libs/pull/4410) hasn't merged, **fork**:
- point SlideCraft's craft-libs crates at `Offset54/craft-libs`;
- merge upstream DeckCraft;
- keep #4410 open, and drop the fork once it merges (fork plan §5).

## State on 2026-12-07

Issue #4408, PR #4410 and follow-up #4533 were posted on 2026-11-30. No maintainer has replied. #4410's CI hasn't run, because it waits for a maintainer to approve a first-time contributor. craft-libs `main` (`16b04b3`) has no slots. Details: [pre-Phase 8 questions §15](pre-phase-8-questions.md#15-craft-libs-since-2026-11-30).

## What the 12-14 check has to take into account

Another session runs that check, and this decision doesn't duplicate it.
1. Upstream DeckCraft now pins craft-libs at **`82ae596`** (2026-11-30), not `8fa4db6`. Rebase `slidecraft/ext-slots` onto upstream's pin on the day.
2. "Every crate on the fork" includes the crates SlideCraft pins and upstream DeckCraft doesn't: craft-zip, craft-color, craft-color-transform, craft-text, craft-cms, craft-fig, craft-figma-rest and craft-idml, plus craft-web-api and craft-web-host in `apps/deckcraft-web`.
3. Moving craft-pdf and krilla off `63196e6` touches PDF/X-4 and PDF/A. Run veraPDF on the samples and the corpus again after the move.

## For the owner (optional)

A short note on #4410 asking a maintainer to approve the CI run. Nothing was posted from here.
