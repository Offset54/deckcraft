# 011: `.deckcraft` stays DeckCraft's package

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; decision 001 corrected · **Closes:** pre-Phase 8 item 7, [Phase 6 report](../reports/phase-6.md) §5.2

## Decision

`.deckcraft` stays the **DeckCraft package** (`application/vnd.storyteller.deckcraft+zip`). SlideCraft writes it only through Export ▸ Change File Type ▸ DeckCraft, so DeckCraft users can open what SlideCraft gives them. The SlideCraft archive is never written under `.deckcraft`.

## Why

Upstream owns `.deckcraft`. craft-libs' `deckcraft-format` defines it (`EXTENSION = "deckcraft"`), and DeckCraft registers `*.deckcraft` with the operating system. If the archive were written under that name, DeckCraft would refuse files that carry its own extension.

## What changed

[Decision 001](001-product-identity.md)'s row "both are the same package" no longer held after Phase 6. It now points here.
