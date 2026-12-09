# 010: The native extension stays `.slidecraft`

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; nothing to change · **Closes:** pre-Phase 8 item 6, [Phase 6 report](../reports/phase-6.md) §5.1

## Decision

SlideCraft keeps **`.slidecraft`** for its archive (`brand::NATIVE_EXT`). SlideCraft doesn't pick a new extension, and doesn't ask upstream to drop its legacy `.slidecraft` support.

## Why

Upstream DeckCraft was called SlideCraft until 2026-10-06, and still opens its old `.slidecraft` packages. Both apps decide by the `mimetype` inside the file, not by its name, so nothing is misread:
- DeckCraft refuses a SlideCraft archive ("not a DeckCraft file"). It never registers `.slidecraft` with the operating system, so double-clicking one never opens DeckCraft.
- SlideCraft opens DeckCraft's legacy `.slidecraft` packages through the migration.

Evidence, with file and line references: [pre-Phase 8 questions §6](pre-phase-8-questions.md#6-the-slidecraft-clash-checked-in-upstreams-code).

## Consequences

- Installers (decision 019), the user guide and the file-format spec use `.slidecraft`.
- `NATIVE_EXTS` keeps `.deckcraft` too, so both open.
- Revisit only before the first public release. After it, a new name means migrating users' files and associations.
