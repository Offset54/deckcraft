# 016: Shared crates come from craft-libs

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; confirms what Phases 2–7 did · **Closes:** pre-Phase 8 item 12, HANDOFF "Open" item 1

## Decision

SlideCraft uses shared crates from `storytold/craft-libs` rather than copying code from DesignCraft, FigCraft or other apps: craft-text, craft-pdf with krilla, craft-cms, craft-fig, craft-figma-rest, craft-idml, craft-color, craft-color-transform and the rest of the 23 pinned crates.

## Why

It is what Phases 2–7 already did. `AGENTS.md` ("Shared libraries") also requires checking and reusing craft-libs before adding format, codec or protocol code. App-specific policy stays in the app.

## Consequences

The craft-libs fork (decision 020) has to cover every one of these crates, not only the PPTX family.
