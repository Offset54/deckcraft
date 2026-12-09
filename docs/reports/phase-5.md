# Phase 5 report: presenting

> **Date:** 2026-11-30 · **Branch:** `claude/phase-5-presenting` (from `claude/phase-4-design-system`
> at `15094d8`) · **Commits:** `ce95dfe` (P5.1) · `14cf576` (P5.2) · `5080fde` (P5.3) · the commit
> with this report (P5.4: the sample deck, golden pictures, the frame-time bench, a Smart Animate
> fix and the docs)

## 1. What shipped

![The Phase 5 sample deck, eight slides](../images/phase-5-sample.png)

Every feature below is a command (so the GUI, CLI, control channel and MCP reach it), is saved in
`.deckcraft`, and round-trips through `.pptx`. Every new field is absent unless used, so existing
decks and `.pptx` files are unchanged and every earlier golden picture is byte-identical.

| Arc | What | Commands | GUI |
|---|---|---|---|
| P5.1 | **Smart Animate.** A new transition that matches layers level by level: by **stable node id** (a duplicated slide's shapes keep the node of their source), then by **layer name** (component instances, slides built twice from the library), then by Morph's own fallbacks (same text, same shape). Matched groups and frames are opened, so the members of an **auto layout frame** move one by one when the frame goes from a row to a column, and the layers of a **component instance** move when it switches **variant**. Options: ease in and out, ease out, ease in, linear, bouncy (overshoots and settles) | `transition.set {kind: smartAnimate}`, `transition.smartPairs` (query: what matches what, and why) | Transitions gallery (Subtle) |
| P5.2 | **Rehearse Timings, kept intact and polished.** The rehearsal runs on a clock with **Pause** and **Repeat** (time this slide again); a slide's visits add up; every slide's time is kept in **one undo step** (it used to be one step per slide). **Talk length**: a target for the talk. **Presenter view pace**: the target, the time left, and how far ahead or behind the plan the talk is (the plan is the rehearsed times, with the target shared among slides that have none) | `show.rehearsal`, `show.target`, `show.pace` (query) | Rehearse bar (Pause, Repeat); Slide Show ▸ Talk Length; Presenter View header |
| P5.3 | **Interactive slides, behind the Labs flag.** **Polls** and **alignment scales**: frames whose members (question, bars, counts, average) are made from their data; in the slide show a click on an option or a step votes, and the results are stored in the deck. **Prototype links**: a shape's slide link plus the animation the show plays to get there (instant, dissolve, Smart Animate) | `labs.set`, `labs.get`, `interactive.poll`, `scale`, `set`, `vote`, `reset`, `results` (query), `link` | Preferences ▸ Labs; Insert ▸ Poll, Alignment Scale, Prototype Link (shown with Labs on) |

**Smart Animate**, from the sample deck: a row of cards in an auto layout frame turning into a
column (above), and a switch component going from its Off variant to its On variant with the
bouncy easing (below). Each row: the slide before, the frames at 25 %, 50 % and 75 %, the slide after.

![Smart Animate frames](../images/phase-5-smart-animate.png)

**How it fits.** Smart Animate (`crates/anim/src/smart.rs`) shares Morph's frame builder
(`crates/anim/src/morph.rs`, refactored, behaviour unchanged): colour blends, crop and outline
morphs and word morphs work the same. The renderer, the show and `render-transition` draw it
through the same `render_blend` path as Morph. The show treats both as "shape transitions"
(`is_shape_transition`); going back plays them forward from the slide left, as Morph did.

**`.pptx` (decision 004's extension pattern).**
- Smart Animate is written as PowerPoint's **Morph (Objects)**, with a slide extension
  (`sc:transition`) that brings it back. A Morph that PowerPoint replaced stays what PowerPoint made.
- Stable nodes, polls, scales and prototype links ride in the shape's `sc:canvas` extension.
- The talk length rides in an `sc:talkTarget` extension of `p:showPr`, next to PowerPoint's own
  extension there.
- How interactive elements degrade in PowerPoint: a poll or scale is a group showing the results
  at save time, and a prototype link is a plain slide link, which PowerPoint follows when clicked
  in its show.

**The flag.** Labs is a session preference (saved with the app's preferences), off by default.
With it off, the `interactive.*` commands are disabled, and the show neither votes nor plays
prototype animations: polls draw as their current results and links jump without an animation.
Decks are the same whichever way the flag is set.

**The sample deck**, [`samples/phase-5.deckcraft`](../../samples/phase-5.deckcraft), is built only by
MCP `tools/call` requests (`crates/mcp/tests/it/phase5_sample.rs`). It contains:
- the Harbor theme kit;
- a row of three cards in an auto layout frame, then a duplicate turned into a column with
  Smart Animate;
- a switch component with Off and On variants, then an instance Off and a duplicate switched On
  with bouncy Smart Animate;
- a poll with seven votes and a prototype link back to the cards;
- an alignment scale with eight votes;
- a ten-minute talk length, rehearsed times for three slides, and speaker notes.

The test checks three things: the stored file is what the script builds, two runs agree, and each
feature is in the saved deck. The deck renders headlessly:

```bash
deckcraft-cli render samples/phase-5.deckcraft --all --scale 1 out/
deckcraft-cli render-transition samples/phase-5.deckcraft --slide 2 --t 0.25,0.5,0.75 smart.png
```

I looked at every slide and at transition frames at 25, 50 and 75 % before blessing the golden
pictures. Two problems turned up that way, both fixed (§3).

## 2. Ported and re-implemented

`craft-libs` has no animation, show or prototyping crate. FigCraft's Smart Animate and prototyping
connections live in its `imbl`-based document (MPL-2.0, outside the allowlist), so nothing was
lifted; FigCraft and Figma Slides' observed behaviour were the reference. Details are in
[`porting-log.md`](../porting-log.md).

- **Re-implemented against the host model:**
  - Smart Animate matching and frames (`deckcraft_anim::smart`);
  - stable nodes (`Shape::node`);
  - polls, scales and prototype links (`deckcraft_model::interactive`, `crates/engine/src/cmd/interactive.rs`).
- **Built here:**
  - the rehearsal clock and the pace (`deckcraft_anim::rehearse`, `crates/engine/src/cmd/presenting.rs`);
  - the Labs flag.
- **Kept from the host:**
  - Morph and every other transition;
  - Rehearse Timings, its toolbar and its result (each slide advances after its time; Use Timings
    turned on);
  - the presenter view's notes, timer, clock, next slide, grid and zoom.

## 3. Tests, benchmarks and round trips

| Check | Result |
|---|---|
| `cargo xtask ci` (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm) at each arc's commit | All 8 steps passed at `ce95dfe`, `14cf576`, `5080fde` and the P5.4 commit; 2,558 tests (test and doctest steps), 0 failed, at the last (2,523 at the end of Phase 4) |
| Fork patch tests | Pass (part of the above) |
| Golden images | Pass. 8 new Phase 5 slide pictures and 2 Smart Animate mid-frame pictures (`samples/golden/phase-5-transitions/`, a new check for decks that use Smart Animate); every built-in, Phase 1, 2, 3 and 4 picture byte-identical |
| `.pptx` round trip of the six sample decks, by structure and pixels | Pass, Phase 5 deck included |
| `.pptx` round trip of the Phase 5 fields | Smart Animate (and its easing), nodes, polls and scales with their votes, prototype links, talk length: `crates/pptx/tests/it/presenting.rs`. The written XML is checked for `p159:morph option="byObject"` and the slide link |
| The real-world decks (the 14-deck corpus) | **Run later on 2026-11-30**, at `dbc68f9`, release build (`DECKCRAFT_PPTX_CORPUS` set to `Offset54/slidecraft-pptx-corpus` at `b94da4b`; all 14 SHA-256 match the manifest): **13 of 14 pass**, as at the Phase 4 baseline. Deck 11 loses each narration's play length on save and reopen (9 losses, corpus item 7, unchanged). No crash, no hang, 0 parts damaged on open |
| What PowerPoint does with the files | **Not observed** (no PowerPoint here): the Morph mapping and the slide-link fallback are checked on the XML only |
| Every new feature reachable from MCP | The sample deck is built from MCP calls only, Labs flag included |
| GUI | kittest: the rehearse bar's Pause stops the clock without advancing and the rehearsal ends in one undo step; a click on a poll option votes and does not advance; a prototype link plays its own animation; the presenter pace text |
| Hostile input | Tests for each arc: NaN and infinite boxes and clocks, overshooting easing, 200-deep nested frames (matching stops at depth 16), bad slide indices and timings, polls with 1 or 11 options, scales with 1 or 300 steps, choice 0 or past the end, unknown link animations, damaged interactive data in a file. Refused commands leave the deck as it was |

**Bugs found and fixed along the way:**
- **Moved layers cross-faded instead of moving solid.** Morph's "same content" check counted the
  new stable node, so a duplicated card that had only moved was drawn as two copies fading into
  each other. This happened with Smart Animate and with plain Morph between duplicated slides;
  P5.1 introduced it. Opened frames also compared their child spaces. Found on the sample's
  frames and fixed in P5.4, with a test that fails without the fix
  (`a_duplicated_layer_that_only_moved_stays_solid`).
- **The column state of the sample's cards ran off the slide.** This was my script's card
  height; I changed the script.

**Performance budget (new): transition frame time.** Measured with a release build on a 4-vCPU
Linux container, `deckcraft-cli bench --runs 9`. The deck has 100 slides: the Harbor kit, then 33
blocks of a library layout, a duplicate in the Dark mode coming in with Smart Animate, and the next
library layout coming in with Morph. The bench now times each Smart Animate and Morph slide's frame
halfway through. The budget is **16.7 ms per frame (60 fps)**, building and drawing at 1×:

| Step | Median over the slides | Slowest slide | Budget |
|---|---|---|---|
| Smart Animate: match layers and build the frame | 0.1 ms | 0.3 ms | — |
| **Smart Animate frame (match, build, draw at 1×)** | **2.4 ms** | **3.2 ms** | **16.7 ms ✔** |
| Morph: match and build | 0.0 ms | 0.2 ms | — |
| **Morph frame (1×)** | **3.8 ms** | **6.6 ms** | **16.7 ms ✔** |
| Open (100 slides) | 23.6 ms | — | 1,500 ms ✔ |
| Variable mode switch across the deck | 7.3 ms | — | 100 ms ✔ |

Notes on what was not measured:
- Picture transitions (Fade, Push and the others) are drawn by the show on the GPU from two cached
  slide textures. This headless container can't time them, as in Phases 1–4 for 60 fps pan and
  zoom.
- The show draws shape-transition frames at the window's size. On a 1920-pixel-wide screen that
  is 2× (about four times the pixels of 1×), which was not measured here. At 2× the slowest
  Morph frame could pass 16.7 ms (§4).

## 4. Known gaps and risks

**Limits of what shipped:**
- **Smart Animate** opens only unrotated, unflipped groups and frames whose child space is their
  box (the canvas pass keeps unrotated groups that way). Rotated groups, booleans and SmartArt
  move whole, as in Morph.
- **Layers that change parent** between the two slides (moved into or out of a frame) are not
  matched: they fade out and in.
- **Clipping frames** do not clip their members during the transition.
- **Colours blend in sRGB.** Orange to green passes through olive (visible in the sample).
- **Instance members** are rebuilt from their component, so they match by layer name, not by node.
- **Prototype links** trigger on click only; on hover and after a delay are not done. A link is
  also an ordinary slide link, so removing the link (`interactive.link {none: true}`) removes the
  slide link too.
- **Polls and scales** take votes from clicks on the presenting machine only. There are no
  audience devices: collaboration was cut to pinned comments (decision 005), and voting from
  phones would need a network service.
- **Every vote is an undo step**, so undo during a show takes back votes.
- **Resizing a poll or scale** stretches its members by their constraints until the next vote or
  edit makes them again at the new size. The question text is not fitted to its box.
- **The web presenter pop-out** (wasm) does not show the pace yet; the desktop presenter view does.
- **Rehearse Timings** still records without asking "keep the new timings?" (DeckCraft's
  behaviour, kept). Undo is the way back, now in one step.

**Risks for Phase 6:**
- **The native format** (`.slidecraft`, Phase 6) must carry nodes, interactive data, prototype
  links and the talk length. They are already in `.deckcraft` and in the `.pptx` extensions,
  which are listed for the craft-pptx slots (decision 004).
- **Print-grade PDF** of a deck with polls prints the results at save time. That is probably
  right, but worth confirming.

## 5. Decisions for the owner

> **Answered 2026-11-30** ([decision 008](../decisions/008-phase-4-5-open-questions.md)): Smart
> Animate stays its own transition; the Labs flag stays an app preference; votes stay undo steps;
> the Dark palettes stay derived by rule; library layouts became master layouts with placeholders.

1. **Smart Animate is its own transition, not a change to Morph.** Morph keeps PowerPoint's
   behaviour (top-level shapes, groups move whole) so existing decks look as they did. Say if
   you'd rather Morph itself open frames and match by node.
2. **The Labs flag is an app preference, not a deck setting.** A deck with polls opens and
   draws the same everywhere; only making them, voting and prototype animations need the flag.
   Say if it should travel with the deck instead.
3. **Votes are undo steps and live in the deck.** Undo takes back the last vote, and saving keeps
   the results. Say if a show should keep votes outside undo (one step for the whole show) or
   reset them when it starts.
4. **Still open from Phase 4**, unanswered. I kept the current behaviour:
   - library layouts are slide content on the Blank layout, not master layouts;
   - the Dark palettes are derived by rule, not hand-tuned.
5. **ROADMAP.md and the parity docs** (upstream DeckCraft's) were not updated, as in Phases 2–4.
   SlideCraft's progress is in `docs/HANDOFF.md` and the reports.
6. **Corpus item 7** (deck 11 loses narration length on save) belongs to the corpus work. Phase 5
   did not touch the narration or media timing code, so it is not fixed here.
7. Still open from before: shared crates, branches and merging, the installer identity step
   (decision 007), the craft-libs issue's group-level slot, and the 2026-12-14 date in decision 004.
