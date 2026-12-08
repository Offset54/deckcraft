# 023: Merge upstream DeckCraft now, on the craft-libs fork

> **Decided:** 2026-12-08 by the owner ("Yes, merge now and disable the 12-14 task") · **Status:** carried out on `claude/upstream-merge-craft-libs-fork` · **Replaces:** the date in [decision 020](020-craft-libs-fork-on-2026-12-14.md) · **Closes:** [decision 004](004-upstream-merge-deferred.md)

## Decision

Decision 020 said: on 2026-12-14, fork craft-libs unless PR #4410 has merged, then merge upstream
DeckCraft. The owner chose not to wait for that date:
- fork now: every craft-libs crate SlideCraft uses points at `Offset54/craft-libs`;
- merge upstream DeckCraft now, so Phase 8 starts on the merged base;
- turn off the scheduled 2026-12-14 check, which has nothing left to decide.

#4410 stays open. Once it merges, SlideCraft goes back to `storytold/craft-libs` at a merged
`rev` and the fork is dropped ([fork plan §5](../upstream/craft-libs-fork-plan.md)).

## What was done

| Step | Result |
|---|---|
| Fork branch | `Offset54/craft-libs` `slidecraft/ext-slots-82ae596`, head `7590a5a`: upstream DeckCraft's pin `82ae596` + #4410's five commits + three writer fixes (see [`fork-patches.md`](../fork-patches.md#craft-libs-fork)) |
| Pins | All 28 craft-libs crates in the root `Cargo.toml` at `git = "https://github.com/Offset54/craft-libs", rev = "7590a5a…"`. None point at `storytold/craft-libs` |
| Merge | `storytold/deckcraft` `main` at `680f2bb` (2026-12-07, 800 commits) into the Phase 7 + decisions branch (`52c9e2d`) |
| `.pptx` | SlideCraft's own reader and writer are gone; `crates/pptx` is upstream's adapter over `craft-pptx`, and `crates/pptx/src/slidecraft.rs` maps every `sc:` extension through the fork's `raw_ext` slots |
| Interface | Upstream rebuilt the interface on craft-ui components. Every SlideCraft control was carried over onto them; the list is in the [porting log](../porting-log.md#upstream-merge-2026-12-08) |
| Scheduled check | The 2026-12-14 task is off (the owner asked, 2026-12-08) |
| Sample decks | `samples/phase-2`, `-5`, `-6` and `-7` re-saved: upstream's model now records which slides have a notes page (`hasNotesSlide`) and each paragraph's end formatting (`endProps`), so the MCP scripts build those fields. Phase 2's thread columns also asked for 16 pt, which an empty text box used to drop; it now keeps the size, so the script asks for the 18 pt the columns were always drawn at. **Every golden picture is unchanged** |

## Departures

- **Rule 10 of `AGENTS.md`** ("Git dependencies SHOULD come only from storytold"). The
  craft-libs crates come from `Offset54/craft-libs` until #4410 merges. Why: the `sc:` extensions
  need the extension slots, and upstream DeckCraft's merge needs craft-libs at its own pin.
  Undoing it: [fork plan §5](../upstream/craft-libs-fork-plan.md).
- **Decision 017** (one PR of the stack into `main`) is unchanged and still needs the owner's
  word. No PR was opened.
