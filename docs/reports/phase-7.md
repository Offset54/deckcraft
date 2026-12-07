# Phase 7 report: comments, plugins, image hook, agent flow

> **Date:** 2026-12-02 · **Branch:** `claude/phase-7-extensibility` (from
> `claude/phase-6-import-export` at `5b93e81`, which includes decision 008) · **Commits:**
> `1795618` (P7.1) · `3b34b96` (P7.2) · `995dc07` (P7.3) · `2946834` (P7.4) · the commit with this
> report (P7.5)

## 1. What shipped

![The Phase 7 sample deck, eight slides, made from an outline through MCP](../images/phase-7-sample.png)

Every feature below is a command, so the GUI, CLI (`run --cmd`), control channel and MCP all
reach it. The owner's decisions narrowed the brief's Phase 7:
- decision 005: comments, not live sessions;
- decision 006: a generic local image hook;
- decision 008: library layouts are master layouts with placeholders.

| Arc | What | Commands | GUI |
|---|---|---|---|
| P7.1 | **Pinned comments.** DeckCraft's comment threads become comments pinned to a slide or to a layer. A pin on a layer keeps its place in the layer's box, so it follows the layer when it moves, resizes or turns, in groups and frames too. A deleted layer leaves the pin where it was. Threads (replies), resolve and reopen, edit, move, pin and unpin. **`.pptx`:** PowerPoint's modern comments keep threads, resolved state and the pin's place; the layer rides in a slide extension (`sc:commentPins`, Phase 2's pattern). **Archive:** stored, and the manifest lists `pinnedComments` | `comment.add {id?, slide?, date?}`, `reply`, `resolve`, **`reopen`**, **`edit`**, **`move`**, **`attach`**, **`threads {status}`** (query), `delete`, `list`, `next`, `prev` | Pins on the canvas (resolved ones faded); a click opens the thread; Comments pane filter All / Open / Resolved |
| P7.2 | **Sandboxed WebAssembly plugins.** FigCraft's metered interpreter (`wasmi`, no JIT, no WASI), ported as `deckcraft-plugin`. Limits on fuel, memory and **wall-clock time** (new). A plugin reads and writes the deck only through commands; each run is **one undo step**, and a failed run changes nothing. No files unless the user grants it; no network at all. A manifest per plugin, the API in [`plugins.md`](../plugins.md), and a sample plugin, [`plugins/examples/stamp`](../../plugins/examples/stamp/) | `plugin.import`, `list`, `run`, `grant`, `remove` | Insert ▸ Plugins: each plugin's commands, file access, Import Plugin… |
| P7.3 | **Image-generation hook** (opt-in, off by default). Sends the prompt and the shape's size as JSON to a **local program the user sets up**, and fills the shape or placeholder with the picture it writes (one undo step). SlideCraft makes no network call; no product is named. See [`image-generation.md`](../image-generation.md) | `picture.generateFill`, `picture.generatorInfo` (query) | Preferences ▸ Image generation; Insert ▸ Generate Picture… |
| P7.4 | **"Make me a deck" through MCP.** An outline in Markdown or JSON becomes a deck through commands only. The steps: pick a library layout per slide; fill its placeholders and remove the empty ones; apply the theme and mode; place pictures, and generate them when a generator is set up; line loose pictures up with Tidy; shrink text that would overflow; add notes; render previews. Four gaps in the command surface were found by building it, and fixed (§3) | MCP tool `make_deck`; `slide.library {slots}`, `slide.inspect` (`placeholderIdx`), `format.autofit {ids}` | — (an agent's tool) |

**The plugin sandbox's limits** (defaults, and the most `plugin.run {fuel, timeMs}` may set):

| Limit | Default | At most |
|---|---|---|
| Fuel (instructions) | 10⁹ | 10¹⁰ |
| Time, the plugin's commands included | 10 s | 60 s |
| Memory | 64 MiB | — |
| Module | 16 MiB | — |
| Host calls | 100,000 | — |

Plugins can never call:
- `file.*`, except `file.saveBytes`, and `file.export` with file access;
- `plugin.*`, undo and redo;
- the show, views and windows;
- `labs.set`;
- the image hook.

**The image hook is set up only by the person:** Preferences, or `deckcraft-cli mcp
--image-generator PROGRAM`. No command sets it, so an agent can use the hook but can't choose what
runs.

![Comment pins on the canvas, and the Comments pane](../images/phase-7-comments.png)

![Insert ▸ Plugins with the sample plugin](../images/phase-7-plugins.png)

**The sample deck**, [`samples/phase-7.slidecraft`](../../samples/phase-7.slidecraft), is built
only through MCP `tools/call` requests (`crates/mcp/tests/it/phase7_sample.rs`):

1. **`make_deck`** on an 8-slide Markdown outline in the Harbor theme. The outline asks for a
   title, an agenda, three cards, three numbers, a quote, a slide with one picture and one with
   four, and a closing question. `make_deck` picks Title, Agenda, Three Up, Three Stats, Quote,
   Image Left, Title and Bullets, and Questions.
   - The five pictures come from a stub image generator built in the test, set up as the
     operator would with `--image-generator`.
   - The four loose pictures are lined up by Tidy.
2. **Review:** comments pinned to the "0" number and to the quote, a reply, a resolved thread,
   and a loose comment.
3. **The Stamp plugin**, run through `plugin.run`: FOR REVIEW on every slide.

The test checks three things: the stored file is what the script builds, two runs give the same
bytes, and each feature is in the saved deck (layouts, no library sample text left behind, the
theme, generated pictures, Tidy's frame, pinned comments, the manifest's `pinnedComments`, the
stamps, notes).

I looked at every slide of the flow's previews, and again in a headless render of the saved file,
before blessing the 8 golden pictures. What that found is in §3.

```bash
deckcraft-cli inspect samples/phase-7.slidecraft
deckcraft-cli render samples/phase-7.slidecraft --all --scale 1 out/
```

## 2. Ported and re-implemented

`craft-libs` has no plugin sandbox, comment model or outline flow. The interpreter is `wasmi` from
crates.io, as FigCraft uses it. **No craft-libs crate was added and no pin moved**, so nothing
joins the fork plan's list (decision 004). Details are in [`porting-log.md`](../porting-log.md).

- **Adapted from FigCraft** (`e75a954`, MIT OR Apache-2.0, credited in `NOTICE`):
  - the sandbox and manifest (`crates/plugin`). Panels, widgets, settings and file saving were
    left out. Added: the time limit, and WebAssembly text as a module;
  - the plugin policy (`crates/engine/src/plugins.rs`). FigCraft's path checks are replaced by
    DeckCraft's automation roots: a plugin without a grant runs confined to no folders.
- **Re-implemented** on DeckCraft's own comment threads: pins that follow their layer
  (`crates/engine/src/comments.rs`). FigCraft's comments live in its `imbl` document (MPL-2.0).
- **Built here:**
  - the image hook (`crates/engine/src/imagegen.rs`);
  - the deck flow (`crates/mcp/src/deck_flow.rs`).
- **Not ported** (decision 005): FigCraft's `collab` and `collab-net`. No sync server, cursors or
  per-person undo.

New dependencies, all MIT or offering MIT/Apache-2.0:
- `wasmi` 2.0.4 and its crates;
- `wat`, `wast`, `wasmparser`, `wasm-encoder`;
- `spin`, `string-interner`, `leb128fmt`.

The browser build has no plugin runtime and no image hook. Both say so.

## 3. Tests, benchmarks and round trips

| Check | Result |
|---|---|
| `cargo xtask ci` (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm) | **All 8 steps passed at each commit.** Tests passed, 0 failed: 2,602 at the start (re-run here), 2,609 at P7.1, 2,630 at P7.2, 2,634 at P7.3, **2,644** at P7.4 |
| Fork patch tests | Pass (part of the above) |
| Golden images | Pass. 8 new Phase 7 slide pictures; every earlier picture byte-identical |
| Design check (brief §5) | The contact-sheet test builds the 34 library layouts in the 8 built-in themes, Light and Dark: **all 544 slides pass** (no overflow or clipping, WCAG AA). The library's layouts didn't change in Phase 7 (only `slide.library` describes them), so the sheet is the one in the [Phase 4 report](phase-4.md) |
| `.pptx` round trip, samples | Pass: seven sample decks (Phases 1–7), by structure and pixels. Pinned comments keep their layer and anchor; hostile `sc:commentPins` data reads as unpinned comments |
| `.pptx` round trip, corpus | 14 decks of `Offset54/slidecraft-pptx-corpus` at `b94da4b` (SHA-256 checked, kept outside the repo): **13 of 14**, as before. Deck 11 still loses each narration's play length (corpus item 7, not in scope; Phase 7 didn't touch that code) |
| Archive | Pinned comments survive save and open with the same bytes; a deck without them is unchanged. No `minReaderVersion` change: fields were only added |
| Everything reachable from MCP | The sample deck is built from MCP calls only: `make_deck`, the `comment.*` commands, `plugin.import` and `plugin.run`, the image hook (through `make_deck`) |
| Plugins, hostile | Sandbox tests: endless loops (fuel; time with unlimited fuel), slow commands that use up the time, memory bombs, bad pointers and lengths, invalid UTF-8, call and log floods, WASI imports, wrong signatures, endless start functions, deep recursion, junk modules. Engine tests: each misbehaving plugin edits first, then fails; the deck is put back and no undo step is added |
| Plugins, policy | Read-only plugins can't edit; allowlists; the denied commands; files refused until granted, and only for a plugin that asks; a new version loses its grant |
| Image hook | A stub program built in the test (the test binary itself, run as an ignored test). It fills a shape at the right size in one undo step, and handles PNG and JPEG. Failures change nothing and leave no temporary folder: a program that fails (its message shown), hangs (stopped at its limit), writes junk, writes nothing, writes a picture too large, or can't start |
| GUI (kittest) | Pins follow a moved layer; a click on a pin opens its thread; the filter hides resolved threads and their pins. Insert ▸ Plugins runs a plugin as one undo step; Preferences sets up the image generator. I looked at each render |

**Gaps in the command surface**, found by building the deck flow on commands only, all fixed:
1. **No way to know what a library layout's placeholders are for.** Its text layers are mostly
   unnamed. `slide.library {slots: true}` now lists, per layout:
   - each placeholder: its index, the library layer's name, its type role (from the size variable
     it is set in) and the sample text;
   - where the layout's pictures stand in.
2. **`slide.inspect` didn't say which placeholder a shape is.** It now reports `placeholderIdx`.
3. **`slide.fromLibrary` left the slide selection on the slide selected before**, so a following
   `transition.set` with no index changed the wrong slide (noted in Phase 6). It now selects the
   new slide.
4. **`format.autofit` and the other text box settings acted only on the selection.** They now
   take `ids`: `format.anchor`, `direction`, `columns`, `autofit`, `wrap`, `margins` and
   `textWarp`. `execute` lets a command without a selection run only when its documented
   parameters include `ids`. A command that ignores them is still refused rather than doing
   nothing.

P7.1 also added `slide?` and `date?` to `comment.add` and `comment.reply`: agents can comment on
any slide without moving to it, and scripts can give the same file every time.

**Found by looking, and fixed:**
- **The Stamp plugin's stamp sat on the library's titles** at the top left, then over a generated
  picture at the bottom left (red on purple). It is now at the bottom left on a white box.
- **The flow's loose pictures sat low,** with a gap under the text. They now follow the text and
  span the content width.
- **A long stat label** was shrunk to fit (correct, but uneven); the sample's outline says it
  shorter.

**Also fixed on the way:**
- **The soak test's edit floor** ("at least a tenth of the random steps edit the deck") failed for
  one seed when new commands reshuffled its random picks: 37 of 400 for seed 7,777,777, with
  nothing broken (traced). The floor now holds across its four seeds together: 214 of 1,600 at
  P7.1.
- **A Preferences test** took "the last text input" to be the name field; it now finds it by its
  label (the image-generation fields come after it).

**Performance budgets.** Release build, 4-vCPU Linux container.

The two new budgets come from ignored timing tests:
`plugin_timing` (`-p deckcraft-engine --lib`) and `make_deck_timing` (`-p deckcraft-mcp --test it`).

| Step | Median | Budget |
|---|---|---|
| **Plugin: an empty run** (compile, start, one call, the undo step) | **0.015 ms** | 5 ms ✔ |
| **Plugin: a command called from a plugin**, more than called directly (10,000 calls) | **0.66 µs** | 20 µs ✔ |
| **`make_deck`, 20-slide outline**, with previews at half size | **56.7 ms** (slowest 70.7) | 2 s ✔ |
| `make_deck`, 20 slides, no previews | 42.3 ms | — |

The standing budgets were re-measured with `deckcraft-cli bench --runs 9`. The deck has 100
slides, built from commands as in Phases 5 and 6: the Harbor kit, then 33 blocks of a library
slide, its Dark duplicate coming in with Smart Animate, and the next library slide coming in with
Morph. It has 45 layouts and is 55 KiB.

| Step (100 slides) | Phase 6 | Phase 7 | Budget |
|---|---|---|---|
| Open | 23.2 ms | 14.5 ms | 1,500 ms ✔ |
| Variable mode switch | 2.5 ms | 2.1 ms | 100 ms ✔ |
| Smart Animate frame, median (slowest) | 2.2 ms (4.2) | 1.8 ms (2.7) | 16.7 ms ✔ |
| Morph frame, median (slowest) | 3.0 ms (5.4) | 2.2 ms (3.1) | 16.7 ms ✔ |
| Save / open `.slidecraft` | 14.1 / 26.8 ms | 9.3 / 15.2 ms | 500 / 1,500 ms ✔ |
| Export PDF/X-4 / PDF/A-2b | 4.42 / 4.37 s | 4.24 / 4.05 s | 10 s ✔ |

The deck was rebuilt from a command file of my own, not from Phase 6's script, so the two columns
compare decks of the same shape, not the same deck. Times on this shared container vary by tens
of percent between runs.

**Not measured:**
- 60 fps pan and zoom: no display here, as in Phases 1–6;
- a real image generator: only the stub;
- plugins written in another language: only WebAssembly text was run.

## 4. Known gaps and risks

**Limits of what shipped:**
- **Comments**
  - A pin follows its layer on the slide it is on. A layer moved to another slide (cut and paste)
    leaves its pin behind, unpinned.
  - The anchor is a fraction of the layer's box: a pin beside a small layer keeps its offset
    relative to the layer's size.
  - PowerPoint shows the pin at its place on the slide, not attached to the shape. Modern
    comments' shape anchors (`ac:deMkLst`) aren't written, because they couldn't be checked
    against PowerPoint here.
  - Comments are local to the deck (decision 005): no mentions, no notifications.
- **Plugins**
  - No Rust SDK yet. FigCraft's shows the pattern; the import module and entry point differ.
  - No plugin panels or settings (FigCraft has both), and no plugin directory.
  - A run blocks the app until it ends, at most its time limit.
  - File access is all or nothing per plugin (within any automation roots), not per folder.
  - The Plugins menu runs a command with its parameters' defaults. There is no form for the
    others yet; `plugin.run` takes them.
- **Image hook**
  - It runs synchronously: the app waits for the program, up to its time limit (120 s by
    default).
  - Generated pictures fill the shape's box. The size asked for matches the box, so nothing is
    stretched, but a program that ignores the size is stretched to it.
  - Not available in the browser.
- **The deck flow**
  - **Its layout choice is a rule, not judgement:** by what each slide holds. An outline can name
    any layout.
  - **What it fills:**
    - the layouts it picks, and the common layer names;
    - text only, on Pricing, Key Facts, Chart and Logo Wall when named. Chart has no chart data;
      those slots are removed.
  - **What a slide holds:**
    - at most 12 items, bullets or pictures;
    - more items than a layout has cards are left out (the library's layouts are fixed since
      decision 008);
    - pictures beyond the layout's go in one row of up to 4.
  - **Previews:** rendered headlessly (or by the app with `--connect`); the flow doesn't judge
    them.
  - `slide.fromOutline` (PowerPoint's plain outline import) is unchanged and separate.

**Risks for Phase 8:**
- **Accessibility:**
  - pins and the Plugins menu need AccessKit names and keyboard paths. The pins are mouse-only
    today; the Comments pane is the keyboard path;
  - the Insert ▸ Plugins button has no icon.
- **The craft-libs date (2026-12-14, decision 004).** Phase 7 added no craft-libs crate, so the fork
  plan's list is unchanged. `wasmi` comes from crates.io.

## 5. Decisions for the owner

> **Items 1–5 answered 2026-12-03** ([decision 009](../decisions/009-phase-7-open-questions.md)):
> each keeps what shipped. Only the person sets up the image generator; plugin file access stays
> one switch per plugin; the Plugins menu's parameter form is Phase 8 polish; `make_deck` keeps
> picking layouts by rule; PowerPoint's own comment shape anchors are not written.
>
> **Items 6 and 7 answered 2026-12-07** ([pre-Phase 8 questions](../decisions/pre-phase-8-questions.md),
> decisions 010–022). Every question left over from Phase 6 and before is decided. The updater is off
> (018). The craft-libs fork happens on 12-14 unless #4410 has merged (020). ROADMAP and the parity docs are
> Phase 8 docs work. Corpus item 7 is fixed: 14 of 14 decks pass.

1. **Who may set up the image generator.** Today only the person: Preferences, or the
   `--image-generator` flag. No command sets it, and the control channel and MCP can't either.
   This keeps an agent from running a program of its choosing. Say if a command should set it
   (for scripted setups), perhaps confirmed in the app.
2. **Plugin file access is one switch per plugin.** Say if it should be per folder (as the
   automation roots are), or asked each run.
3. **The Plugins menu runs with default parameters.** A parameter form (as FigCraft has) is Phase 8
   polish unless you want it sooner.
4. **`make_deck` picks layouts by rule.** Say if it should leave the choice to the agent and only
   fill (the agent can already name layouts per slide).
5. **Modern-comment shape anchors in `.pptx`.** Pins ride in SlideCraft's extension, and
   PowerPoint sees the pin's place on the slide. Writing PowerPoint's own shape anchor needs a
   check in PowerPoint, which isn't available here.
6. **Still open from before:**
   - Phase 6 §5: first the `.slidecraft` name clash (not decided here; the extension stays in
     `brand::NATIVE_EXT`);
   - shared crates, branches and merging, the installer identity step (decision 007);
   - the craft-libs slots and the 2026-12-14 date (decision 004);
   - ROADMAP.md and the parity docs, not updated, as in Phases 2–6.
7. **Corpus item 7** (deck 11's narration length) stays out of scope: Phase 7 didn't touch that
   code.
