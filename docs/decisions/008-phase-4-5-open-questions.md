# 008: Answers to the open questions of the Phase 4 and Phase 5 reports

> **Decided:** 2026-11-30 by the owner · **Status:** applied on `claude/phase-5-presenting` ·
> **Closes:** [Phase 4 report](../reports/phase-4.md) §5 items 1–2,
> [Phase 5 report](../reports/phase-5.md) §5 items 1–4

## Decisions

| Question | Decision | What changed |
|---|---|---|
| Smart Animate: its own transition, or Morph opening frames? (Phase 5 §5.1) | **Its own transition.** Morph keeps PowerPoint's behaviour | Nothing; as shipped |
| Library layouts: slide content on Blank, or master layouts? (Phase 4 §5.1) | **Master layouts with placeholders**, for better `.pptx` compatibility. Losing automatic reflow is accepted | `slide.fromLibrary` changed (below) |
| Labs flag: app preference or deck setting? (Phase 5 §5.2) | **App preference** | Nothing |
| Votes: undo steps in the deck? (Phase 5 §5.3) | **Undo steps**, kept in the deck | Nothing |
| Dark palettes: derived by rule or hand-tuned? (Phase 4 §5.2) | **Derived by rule** | Nothing |

## Library layouts as master layouts

`slide.fromLibrary` still builds a library layout from frames, auto layout, the theme kit's
variables and the library components, and lays it out once at the kit's current sizes. It then
flattens the result into a layout of the deck's first master, named `Library: <name>` (made the
first time and reused after that; `crates/engine/src/library.rs`, `to_layout`):

- Every shape with text becomes a placeholder at the layout's top level. The first one named
  `Title` is the title placeholder, and the others are body placeholders numbered from 11. Their
  paragraphs state outright what a text box takes by default (no bullet, no indent, no space
  before, single spacing), so the master's title and body styles add nothing.
- Every other shape, and the box of every frame that draws one (fill, outline, effects; a
  corner radius becomes a rounded rectangle), becomes the layout's artwork.
- The new slide holds one placeholder per text placeholder, with the text, and takes its place
  from the layout.

**What is gained:** PowerPoint sees real layouts (`p:sldLayout` with placeholders), so its
Layout menu, Reset and Slide Master view work on library slides.

**What is lost** (accepted):
- **Reflow.** Placeholders don't move when their text changes, and changing a number variable
  (type scale, spacing, radius) after a slide was made doesn't resize it.
- **Instances.** Library slides hold no component instances. The nine library components stay
  in the deck's Assets pane for placing by hand.

**What is kept:**
- Colours that name the kit's variables, on the layout and on the slide, still follow the deck's
  Light and Dark modes.
- The look: every Phase 4 golden picture is byte-identical after the change, and the 544-slide
  contact-sheet check passes (it now checks the layout's artwork and the slide's placeholders at
  their inherited boxes).

A colour variable on layout artwork follows the deck's mode, not a slide's own mode (layouts are
drawn without the slide's mode overrides). This affects only a library slide set to a different
mode from the deck.
