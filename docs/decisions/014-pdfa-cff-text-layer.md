# 014: PDF/A keeps CFF fallback text off 1000 units per em out of the text layer

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; nothing to change · **Closes:** pre-Phase 8 item 10, [Phase 6 report](../reports/phase-6.md) §5.5

## Decision

The PDF/A guard stays: text set in a CFF font whose units per em aren't 1000 is drawn as artwork and left out of the searchable text layer (`crates/pdf/src/print.rs:83–87`).

## Why

craft-pdf has no conversion path to switch on instead. On craft-libs `main` `16b04b3`, the vendored krilla scales CID widths to 1000 units, and nothing rewrites a CFF `FontMatrix`. The affected text is fallback glyphs (GNU Unifont, 64 units per em), which stay visible. Without the guard, 5 of 14 corpus decks failed ISO 19005-2 §6.2.11.5. With it, all pass.

## Revisit if

krilla (or craft-pdf) learns to embed such fonts consistently. The fix belongs there, as its own upstream issue, not in SlideCraft.
