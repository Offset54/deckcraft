# 012: Old `.slidecraft` packages are upgraded on Save, and the user is told once

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; the notice is Phase 8 UI work · **Closes:** pre-Phase 8 item 8, [Phase 6 report](../reports/phase-6.md) §5.3

## Decision

A DeckCraft-era `.slidecraft` package opens through the migration, and Save writes the SlideCraft archive in its place, as the brief's "older versions read through a migration" asks. **New:** the first time Save upgrades such a file, SlideCraft tells the user that DeckCraft can no longer open it, and that Export ▸ Change File Type ▸ DeckCraft writes a copy it can.

## Why

Without the notice, someone who shares the file with a DeckCraft user finds out only when it's refused. Upstream never overwrites a file it can't write. SlideCraft *can* write the archive, so upgrading in place is fine; only the warning is missing.

## Follow-up

The notice is on the Phase 8 polish list, with the Plugins menu's parameter form (decision 009). Until then, Save upgrades silently, as it did through Phase 7.
