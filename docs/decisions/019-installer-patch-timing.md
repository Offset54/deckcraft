# 019: The installer patch is tested on real machines, then applied in Phase 8

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; the patch is still held · **Closes:** pre-Phase 8 item 14b, [decision 007](007-installer-identity.md)

## Decision

[Decision 007](007-installer-identity.md)'s patch stays held until the owner has run its checklist on Windows, macOS and Linux. Then it is Phase 8's **first packaging arc**, together with:
- the macOS `.app`, executable, volume and DMG rename (007, "macOS bundle and DMG names");
- registering `application/vnd.offset54.slidecraft-archive+zip` for `.slidecraft` (decision 015);
- the update channel, already settled: off (decision 018).

## Why

Phase 8's native builds need SlideCraft's own identity. An MSI that won't upgrade, or a Flatpak that won't start, would otherwise be found only by a user.

## Not changed

The patch was not applied, and no CI or publishing changed.
