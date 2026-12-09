# 021: The checks the cloud can't run are the owner's

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** accepted by the owner; not run yet · **Closes:** pre-Phase 8 item 17

## Decision

The owner runs these on their own machines:
1. **PowerPoint (Windows or Mac):** confirm the corpus fixes:
   - deck 01's chained by-paragraph builds;
   - fill-less theme lines (deck 06);
   - deck 11's narration lengths, so that each Play effect plays its clip to the end after SlideCraft saves the deck ([`pptx-corpus/HANDOFF.md`](../pptx-corpus/HANDOFF.md) items 4 and 7).
2. **Windows:** run `docs/pptx-corpus/fetch.ps1` once (item 2 there).
3. **A mid-range laptop:** canvas pan and zoom at 60 fps (brief §5), recorded in the Phase 8 report.

## Why

None of them can run in the cloud environment. Only the 60 fps check is a Phase 8 acceptance check. It's needed by the end of Phase 8, not before it starts.
