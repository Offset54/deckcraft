# 018: The in-app updater is off until SlideCraft publishes its own releases

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** applied · **Closes:** pre-Phase 8 item 14, [decision 007](007-installer-identity.md) "Update channel"

## Decision

SlideCraft doesn't look for updates. The check at start-up is off. Help ▸ Check for Updates (`app.checkUpdates`) checks nothing and says that new versions are published at github.com/Offset54/deckcraft.

## Why

`UPDATE_APP` (`crates/ui-egui/src/lib.rs`) is craft-update's `suite::DECKCRAFT`, whose feed is `storytold/deckcraft`. Every desktop build without `CRAFT_CUSTOM_BUILD` checked upstream DeckCraft's releases at start-up and offered them as updates. Installing one would replace SlideCraft with DeckCraft. This held on every phase branch, not only with the installer patch.

## What changed

- `crates/ui-egui/src/dialogs/updates_ui.rs` has one constant, `SELF_UPDATE = false`. `enable` and `request_check` follow it.
- Test: `slidecraft_never_asks_deckcraft_releases_for_updates`. It fails with the constant set to `true`.
- The updater code, its menu item and its tests are untouched.

## Revisit when

`Offset54/deckcraft` publishes signed release assets under craft-update's naming. Then point `UPDATE_APP` at that repository and set the constant to `true`. That is a publishing decision, and needs its own yes.
