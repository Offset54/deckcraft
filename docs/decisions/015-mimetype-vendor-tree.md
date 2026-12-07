# 015: The archive's mimetype stays in the `vnd.offset54` tree, and desktops use it too

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** decided; the desktop part applies with the installer patch (decision 019) · **Closes:** pre-Phase 8 item 11, [Phase 6 report](../reports/phase-6.md) §5.6

## Decision

- The archive keeps `application/vnd.offset54.slidecraft-archive+zip` (`crates/format/src/archive.rs:40`). It is not registered with IANA for now.
- When the installer patch is applied (decision 019), the operating systems register **this** type for `.slidecraft`, not the patch's `application/x-slidecraft`. The file's own type and the desktop's then agree, as ODF's do.

## Why

[RFC 6838 §3.2](https://www.rfc-editor.org/rfc/rfc6838#section-3.2) lets the vendor tree name the producer, followed by a product designation. `offset54` is that producer form. A `vnd.slidecraft` product name would sit beside upstream's own legacy `application/vnd.storyteller.slidecraft+zip`. Upstream also uses unregistered `vnd.<producer>` types. [RFC 6648](https://www.rfc-editor.org/rfc/rfc6648) deprecates `x-` names.

## Follow-up

When the patch is applied, change the `.slidecraft` entries in `docs/packaging/slidecraft-installer-identity.patch` (Linux `mime.xml`, Windows `ContentType`). `application/x-deckcraft` stays as it is: that is DeckCraft's type.
