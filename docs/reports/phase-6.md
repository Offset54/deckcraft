# Phase 6 report: import and export

> **Date:** 2026-11-30 · **Branch:** `claude/phase-6-import-export` (from `claude/phase-5-presenting`
> at `dbc68f9`) · **Commits:** `f3f9060` (P6.1–P6.2) · `eb58f9d` (P6.3) · the commit with this
> report (P6.4: the sample deck, golden pictures, the GUI's PDF standard, a PDF/A fix, the
> benchmarks and the docs) · `618dfa7` merges decision 008 from the Phase 5 branch (§6)

## 1. What shipped

![The Phase 6 sample deck, four slides](../images/phase-6-sample.png)

Every feature below is a command, so the GUI, CLI, control channel and MCP all reach it.
Everything that worked before still works:
- `.pptx` open and save;
- screen PDF;
- PNG and JPEG;
- animated GIF.

Every earlier golden picture is byte-identical.

| Arc | What | Commands | GUI / CLI |
|---|---|---|---|
| P6.1 | **The native SlideCraft archive** (`.slidecraft`, format version 1, [spec](../slidecraft-format.md)). A ZIP with its own stored `mimetype` (`application/vnd.offset54.slidecraft-archive+zip`, at byte 38), a manifest and the document. The manifest holds the magic, the format version, the oldest reader version, the generator, the contents and the SlideCraft features the deck uses. The archive stores the whole model: variables and modes, styles, components and overrides, frames and auto layout, vector networks, Smart Animate, stable nodes, polls, scales, prototype links, the talk length, media and chart parts. **Versioned with migration:** version 0 is the DeckCraft package (what `.slidecraft` and `.deckcraft` files were before). It opens through a JSON-level step, and Save upgrades it | `file.save` / `saveAs` by extension (`.slidecraft` writes the archive, `.deckcraft` the DeckCraft package), `file.saveBytes {format}`, `file.inspectNative` (query) | `deckcraft-cli inspect FILE`, `convert`, `render`; Backstage ▸ Export ▸ Change File Type (SlideCraft, or DeckCraft for a copy DeckCraft can open) |
| P6.2 | **Print-grade PDF.** **PDF/X-4**: PDF 1.6 with a CMYK output intent (Coated FOGRA39, CC0, from `craft-cms`), transparency blended in CMYK, every colour ICC-based, a trim box on every page, PDF/X identification and the XMP dates PDF/X-4 requires. **PDF/A-2b**: PDF 1.7 with Krilla's PDF/A-2b validator. Both are reproducible for a given `created` date. A screen PDF is as before | `file.export {standard: none\|pdfx4\|pdfa2b, created?}` (MCP `export` takes both) | Backstage ▸ Export ▸ Create PDF Document ▸ Standard / Print (PDF/X-4) / Archive (PDF/A-2b) |
| P6.3 | **Import, best effort.** A **Figma `.fig`** file's top-level frames become slides: shapes, vectors as custom geometry, text, frames, groups and instances as groups, image fills, rotation. An **IDML** package's pages become slides: rectangles, ovals, polygons and lines with their paths, text frames with their stories, swatches and tints, embedded pictures. What doesn't map is listed as warnings | `file.importDesign {path} \| {data, name}`; `file.open` and `file.openBytes` take them too (`importWarnings`); `slide.reuse` brings pages in | File ▸ Import Figma or IDML…; the desktop and web Open dialogs list `.fig` and `.idml` |

Upstream DeckCraft and craft-libs still read `.slidecraft` as their own old package, so the
archive was designed not to be taken for one (§5, decision 1):

- **Mimetype.** DeckCraft's check (`craft_deckcraft_format::sniff`) doesn't recognise the
  archive's mimetype.
- **No `presentation.json`.** DeckCraft's reader looks for that member first, finds none, and
  refuses the file as "not a DeckCraft file".
- **Order of checks.** SlideCraft checks the mimetype before reading anything else.

The test `an_archive_is_never_taken_for_a_deckcraft_package_and_back` checks both directions.
The extension is in one place, `deckcraft_model::brand::NATIVE_EXT`. The format doesn't depend on
it: the manifest records it for information only.

**How it fits:**
- **Archive:** `deckcraft_format::archive` writes members with `craft-zip` and reads them with the
  shared package's bounded reader. It reuses the package's media and chart-part code, so both
  containers keep media the same way.
- **Print PDF:** `deckcraft_pdf::print` gives the file around the pages; the slide pipeline is
  unchanged (artwork plus the searchable text layer).
- **Import:** a new layer-3 crate, `deckcraft-import`, builds a presentation on the Blank layout,
  then the engine repairs and settles it like any file it opens.

**The sample deck**, [`samples/phase-6.slidecraft`](../../samples/phase-6.slidecraft), is the
first sample in the archive format. It is built only through MCP `tools/call` requests
(`crates/mcp/tests/it/phase6_sample.rs`):

- **Import:** `file.importDesign` brings in a `.fig` file of two frames (a title card, and a
  card grid with image fills, strokes, corner radii, a rotated star, a gradient and a hidden
  layer).
- **Reuse:** `slide.reuse` adds an IDML page (a band, a headline, a framed picture, an oval, a rule
  and a two-paragraph story).
- **Closing slide:** made with `add_slide` and `add_shape`. Smart Animate brings it in from the
  IDML page: its band and circle share their layer names, so they move.
- **Notes:** every slide has speaker notes.

The `.fig` and IDML inputs are written in code (`deckcraft_import::fixtures`) with the crates' own
writers. No Figma- or InDesign-made file is in the repository. The test checks three things:
- the stored file is what the script builds;
- two runs give the same bytes;
- each Phase 6 step leaves its mark, including PDF/X-4 and PDF/A-2b exports through MCP's
  `export` tool and `file.inspectNative` reading the manifest.

The deck renders headlessly:

```bash
deckcraft-cli inspect samples/phase-6.slidecraft
deckcraft-cli render samples/phase-6.slidecraft --all --scale 1 out/
deckcraft-cli run --in samples/phase-6.slidecraft --export print.pdf --export-params '{"standard":"pdfx4"}'
```

I looked at every slide and at the Smart Animate frame before blessing the golden pictures. I
also looked at the rendered imports, and at a kittest render of the Export page with the new
Standard menu open. Problems found that way are in §3.

## 2. Ported and re-implemented

`craft-libs` was checked first. Every shared crate used is at a pin the workspace already had;
no pin moved (decision 004):
- `craft-pdf`, `craft-cms`, `craft-fig`, `craft-figma-rest` and `craft-idml` at `63196e6`, the pin
  of `craft-pdf`;
- `craft-zip` at `254e9a4`, the pin of `craft-deckcraft-format`.

Details are in [`porting-log.md`](../porting-log.md).

- **Depended on:**
  - `craft-pdf`'s print settings, Krilla's PDF/A-2b validator, `craft-cms`'s CC0 FOGRA39 profile;
  - `craft-fig` (container, kiwi canvas, the mapping onto Figma's REST JSON) and
    `craft-figma-rest`;
  - `craft-idml` (package, spreads, pages, items, stories, swatches);
  - `craft-zip` and `craft-deckcraft-format`'s bounded reader.
- **Adapted (copied):** DesignCraft's `make_pdfx4`, which writes the XMP dates PDF/X-4 needs as
  an incremental update. Credited in `NOTICE`.
- **Re-implemented against the host model:**
  - the `.fig` and IDML mappings onto slides. FigCraft and DesignCraft map onto their own
    document models (decision 002);
  - the archive's identity, manifest, versioning and migration.
- **Kept development-only:** the parser-based PDF checks. `xtask pdf-deps` keeps PDF reading out
  of the production exporter (a guard that says why), so they live in tests, and veraPDF runs
  outside the repository.

## 3. Tests, benchmarks and round trips

| Check | Result |
|---|---|
| `cargo xtask ci` (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm) | **All 8 steps passed at each commit.** Tests (test and doctest steps), 0 failed: 2,558 at the Phase 5 tip (re-run here), 2,577 at `f3f9060`, 2,596 at `eb58f9d`, **2,601** at the P6.4 commit. P6.1–P6.3 were tested in a worktree holding exactly what was committed |
| Fork patch tests | Pass (part of the above) |
| Golden images | Pass. 4 new Phase 6 slide pictures and 1 Smart Animate mid-frame; every built-in, Phase 1–5 picture byte-identical (the golden and `.pptx` round-trip tests now also read `samples/*.slidecraft`) |
| **Archive round trip** | Every sample deck (Phases 1–6): archive → open is the same presentation, and saving again gives the same bytes. Every `.deckcraft` sample also opens through the migration as the same deck. Hostile cases: missing, garbled, oversized or redirected manifest and document, wrong magic, a document of another format, truncation, NaN, a newer `minReaderVersion` (refused, named as newer), and a newer file this reader may open (opens, unknown fields ignored) |
| **Archive on the 14 real-world decks** | All 14 `Offset54/slidecraft-pptx-corpus` decks (fetched at `b94da4b`, SHA-256 checked, kept outside the repo): `.pptx` → `.slidecraft` → `.deckcraft` gives the same bytes as `.pptx` → `.deckcraft` |
| `.pptx` round trip, samples | Pass (six sample decks, by structure and pixels; Phase 6 deck included) |
| `.pptx` round trip, corpus | 13 of 14 pass, as in the baseline. Deck 11 still loses each narration's play length (corpus item 7). Phase 6 didn't touch that code |
| **PDF/A-2b, veraPDF** | veraPDF 1.28.2 (greenfield, from Maven Central; the veraPDF site is blocked here), profile 2b. **Pass**: all six sample decks (Phases 1–6) and the built-in sample (slides and 3-up handouts), with the final build; all 14 corpus decks (after the fix below). **Negative control**: a screen PDF fails 2b, as it should |
| **PDF/X-4** | **No open-source PDF/X validator was available** (veraPDF has no PDF/X profile). Checked instead: `qpdf --check` (no errors) and poppler's `pdfinfo` ("PDF subtype: PDF/X-4"). Checked by script and in tests: PDF 1.6, a `GTS_PDFX` output intent with a CMYK destination profile, `GTS_PDFXVersion` in the info dictionary and in XMP, `xmp:MetadataDate` and `xmpMM:VersionID`, `/Trapped /False`, a trim box on every page, no DeviceRGB, no Type 3 fonts, no encryption, a title. All six sample decks, the built-in sample's notes pages and all 14 corpus decks pass these checks. A page rendered with poppler matches the screen PDF, with colours slightly muted by the FOGRA39 intent, as expected |
| `.fig` and IDML import | 16 unit tests (and an ignored timing test) on inputs built in code: slide sizes and fitting, frames and sections, groups, text, colours (RGB, CMYK, tints), images, rotation, gradients, hidden layers, pasteboard items, threading, deep nesting (bounded at 32). Fuzzing by truncation and byte flips (700 cases) never panics. Engine tests: open, openBytes, importDesign, and saving an import as an archive |
| Every new feature reachable from MCP | The sample deck is built from MCP calls only: import, reuse, notes, transition, save as archive, inspect, PDF/X-4 and PDF/A-2b export |
| GUI | kittest: Backstage ▸ Export with the PDF standard set writes PDF/X-4; Change File Type writes the archive (SlideCraft) and the package (DeckCraft). I looked at a render of the menu |
| Registry audit | `file.inspectNative` (query) and `file.importDesign` (outside undo, opens a document) are in the reviewed lists |

**Bugs found and fixed:**
- **PDF/A-2b failed on 5 of 14 real-world decks.** All failures were ISO 19005-2 §6.2.11.5:
  glyph widths in the font dictionary didn't match the embedded font program. The cause is
  characters the decks' fonts don't have, such as private-use bullets. They fall back to a
  system font, here GNU Unifont: CFF outlines at 64 units per em, whose embedded widths veraPDF
  reads as inconsistent. For PDF/A, text set in a CFF font whose units per em aren't 1000 is now
  left out of the searchable text layer. The page still shows it, because the slide is drawn as
  artwork. Test: `cff_fonts_off_1000_units_stay_out_of_a_pdfa_text_layer`. After the fix, 14 of
  14 pass. The sample decks passed before the fix.
- **Change File Type ▸ SlideCraft Presentation would have written the old package.** This was a
  P6.1 bug in `f3f9060`: the UI's native id was mapped to the DeckCraft package. Fixed in P6.4;
  the kittest above covers it.
- **Found by looking at the imports:**
  - a `.fig` text style of "Bold" wasn't applied (only a numeric weight was read);
  - an IDML picture frame's stroke was drawn under its picture (InDesign draws it on top).
- **Found by looking at the sample:**
  - my fixture's headline overlapped the band;
  - the first Smart Animate placement cross-faded unrelated slides. It now runs between slides
    that share layer names.

**Performance budgets (new).** Release build, 4-vCPU Linux container, `deckcraft-cli bench --runs
9`. The deck has 100 slides: the Harbor kit, 66 library layouts and 33 duplicates coming in with
Smart Animate. `bench` now times the archive and both print standards. The import times come from
`cargo test --release -p deckcraft-import import_timing -- --ignored`, on 100 frames and 100
pages built in code.

| Step (100 slides) | Median | Budget |
|---|---|---|
| **Save `.slidecraft`** | **8.0 ms** | 500 ms ✔ |
| **Open `.slidecraft`** | **18.5 ms** | 1,500 ms ✔ |
| **Open an old package (migration)** | **56.2 ms** | 1,500 ms ✔ |
| **Export PDF/X-4** (200 dpi artwork) | **3.60 s** | 10 s (100 ms a slide) ✔ |
| **Export PDF/A-2b** (200 dpi) | **3.44 s** | 10 s ✔ |
| Export screen PDF (for comparison) | 3.54 s | — |
| **Import `.fig`, 100 frames** | **28.4 ms** | 1,500 ms ✔ |
| **Import IDML, 100 pages** | **16.2 ms** | 1,500 ms ✔ |
| Open, Phase 4/5 budgets (re-measured) | 21.4 ms; mode switch 5.3 ms; Smart Animate frame 1.5 ms (slowest 2.8 ms) | 1,500 ms / 100 ms / 16.7 ms ✔ |

On a heavier deck (corpus deck 01: 137 slides, 7 MB of pictures; 5 runs):
- save `.slidecraft`: 69.5 ms;
- open: 65.0 ms;
- open of the old package: 194.2 ms;
- PDF/X-4: 9.48 s (69 ms a slide);
- PDF/A-2b: 9.29 s.

Migration costs about three times a plain open: the document's JSON is read once to migrate it,
then typed.

What was not measured: 60 fps pan and zoom (no display, as in Phases 1–5), and import of
real-world `.fig` and IDML files (none may be committed; see §4).

## 4. Known gaps and risks

**Limits of what shipped:**
- **`.fig` import** is checked only on files written in code from the public REST shape, not on
  files Figma wrote. Real files carry many more node kinds and properties; `craft-fig` maps them
  and the warnings list what was skipped. Not imported:
  - effects (shadows, blurs), blend modes, masks;
  - auto layout settings (layers keep their positions), constraints;
  - prototyping, variables, components as components (instances become groups), comments;
  - gradients come in as their first colour;
  - image fills stretch to the layer (Fill, Fit and Crop modes are not kept);
  - a picture's corner radius is lost;
  - text styles inside one text layer (one style per layer).
- **IDML import** likewise. Not imported:
  - parent (master) spread items;
  - linked pictures (only embedded ones are in the package; their frames come in empty);
  - tables in stories, anchored items, paragraph and character styles (direct formatting is
    kept);
  - text wrap, gradients, effects, layers;
  - stories threaded through several frames are shown whole in the first frame;
  - CMYK is converted without a profile;
  - an embedded picture fills its frame (its offset and scale inside the frame are lost).
- **PDF/X-4** is checked structurally, not by a PDF/X validator (none open-source was
  available). Trim boxes equal the page: slides have no bleed. The output intent is Coated
  FOGRA39 only; there is no choice of printing condition. Interactive elements print as their
  current results (Phase 5's open question).
- **PDF/A-2b**: text in a CFF fallback font whose units per em aren't 1000 is not searchable in
  the PDF (it is still drawn). PDF/A-2a/2u (tagged, Unicode) are not offered.
- **The archive** has no preview picture for file browsers, and no partial loading (the whole
  document is one JSON member). Migration exists from version 0 only; the step mechanism is
  tested, but no later version exists yet.
- **The GUI's** Save dialog always suggests `.slidecraft`; a DeckCraft copy is made from
  Export ▸ Change File Type.
- **Not run here:**
  - PowerPoint, Acrobat preflight, Figma, InDesign (none here);
  - the desktop app on a display;
  - the web build in a browser (only the wasm compile check);
  - macOS and Windows.

**Risks for Phase 7:**
- **Plugins and the agent "make me a deck" flow will write archives.** Any model change needs a
  format version bump only when an older reader would misread the file. Rule: add fields freely;
  raise `minReaderVersion` only for meaning changes, with a migration step.
- **Decision 004 (2026-12-14):** the fork plan says every craft-libs crate moves together. The
  new `craft-cms`, `craft-fig`, `craft-figma-rest`, `craft-idml` and `craft-zip` dependencies
  join that list.

## 5. Decisions for the owner

> **All answered 2026-12-07** (the owner: "go with all as recommended"; [pre-Phase 8
> questions](../decisions/pre-phase-8-questions.md)):
> 1. `.slidecraft` stays ([010](../decisions/010-native-extension-stays-slidecraft.md)). DeckCraft never registers it with the
>    OS, and both apps decide by content.
> 2. `.deckcraft` stays DeckCraft's package ([011](../decisions/011-deckcraft-extension-stays-deckcraft-package.md)).
> 3. Old packages are upgraded on Save, and in Phase 8 the user is told once ([012](../decisions/012-old-packages-upgraded-on-save.md)).
> 4. FOGRA39 is confirmed, with a Fogra line in `NOTICE` ([013](../decisions/013-fogra39-output-intent.md)).
> 5. The PDF/A guard stays ([014](../decisions/014-pdfa-cff-text-layer.md)).
> 6. `vnd.offset54` stays, and the installers will register it ([015](../decisions/015-mimetype-vendor-tree.md)).
> 7. Shared crates ([016](../decisions/016-shared-crates.md)), branches ([017](../decisions/017-branches-and-merging.md)),
>    the updater, now off ([018](../decisions/018-updater-off.md)), the installer patch ([019](../decisions/019-installer-patch-timing.md))
>    and craft-libs ([020](../decisions/020-craft-libs-fork-on-2026-12-14.md)) are decided. ROADMAP and the parity docs go in Phase 8's docs arc.
> 8. Corpus item 7 is fixed on `claude/pre-phase-8-decisions`: 14 of 14 decks pass.

1. **The `.slidecraft` name clash (open; not decided here).** Upstream DeckCraft was called
   SlideCraft until 2026-10-06. It and `craft-deckcraft-format` still open `.slidecraft` files as
   their own old package. What exists now:
   - The archive can't be confused with that package: different mimetype, no
     `presentation.json`, magic in the manifest. DeckCraft refuses it with "not a DeckCraft file"
     rather than misreading it.
   - The extension is defined once (`brand::NATIVE_EXT`), and the format doesn't depend on it.

   Options:
   - **(a)** keep `.slidecraft` (today);
   - **(b)** pick a new extension, such as `.slidecraftx` or `.scdeck`. One constant changes, and
     old `.slidecraft` files still open by content;
   - **(c)** ask upstream to stop claiming `.slidecraft` as legacy.

   With (a), a DeckCraft user who double-clicks a SlideCraft file gets a refusal, not data loss.
2. **`.deckcraft` stays the DeckCraft package**, so DeckCraft can open files SlideCraft writes
   under that name (Export ▸ Change File Type ▸ DeckCraft). Decision 001 said both extensions
   were the same package; that is no longer true. Say if `.deckcraft` should also become the
   archive.
3. **Old `.slidecraft` files are upgraded on Save** (they open as themselves and Save writes the
   archive), as the brief's "older versions read through a migration" suggests. Say if Save
   should keep the old container until the user chooses.
4. **The CMYK output intent** is `craft-cms`'s Coated FOGRA39: generated by craft-cms, fitted to
   Fogra's published FOGRA39 data, and dedicated to the public domain by craft-cms (CC0-1.0,
   listed in `ATTRIBUTION.md`). Please confirm that is acceptable, or name another printing
   condition.
5. **PDF/A text layer** leaves out text set in CFF fallback fonts that aren't at 1000 units per
   em (§3). The alternative, converting such fonts before embedding, is a craft-pdf change.
6. **The mimetype** uses the vendor tree `vnd.offset54` (not registered with IANA). Say if it
   should name the product instead (`vnd.slidecraft.archive+zip`).
7. **Answered since:** Phase 4's and Phase 5's questions were answered by
   [decision 008](../decisions/008-phase-4-5-open-questions.md), now merged here (§6): Smart
   Animate stays its own transition, the Labs flag stays an app preference, votes stay undo steps,
   Dark palettes stay derived by rule, and library layouts become master layouts with
   placeholders. **Still open from before:**
   - shared crates, branches and merging, the installer identity step (decision 007);
   - the craft-libs slots and the 2026-12-14 date (decision 004);
   - ROADMAP.md and the parity docs (upstream DeckCraft's) were not updated, as in Phases 2–5.
8. **Corpus item 7** (deck 11 loses narration length on save) was not in scope. Phase 6 didn't
   touch the narration or media timing code.

## 6. After merging decision 008

On 2026-12-01 decision 008 (`739f863`, the last Phase 5 commit) was merged into this branch
(`618dfa7`, no conflicts). It makes `slide.fromLibrary` build a `Library: <name>` master layout
with placeholders instead of slide content. Everything was checked again on the merged tree.

**What broke: nothing.** No Phase 6 test, sample or golden picture uses the library:
- the Phase 6 sample is built from `.fig` and IDML imports, `add_slide` and `add_shape`;
- the Phase 5 sample and its goldens don't use `slide.fromLibrary`;
- the Phase 4 sample (`samples/phase-4.deckcraft`) was already rebuilt through MCP by decision
  008 itself.

So no code changed, no sample was rebuilt and **no golden picture was re-blessed**. The working
tree was clean after the full run: every Phase 1–6 picture is byte-identical.

| Check | Result after the merge |
|---|---|
| `CARGO_INCREMENTAL=0 cargo xtask ci` | **All 8 steps passed** (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm). Tests: 2,602 passed, 0 failed (2,601 at P6.4, plus decision 008's library test) |
| Archive and `.pptx` round trips, samples | Pass in the test suite (archive → open → save gives the same bytes; `.pptx` by structure and pixels). Also run by hand with `deckcraft-cli convert`: each of the six samples gives the same bytes when saved to `.slidecraft` twice, and goes through `.pptx` and back |
| PDF/A-2b, veraPDF 1.28.2 (profile 2b) | **Pass**: all six samples and the built-in sample. Negative control: a screen PDF fails, as it should |
| PDF/X-4 structural checks (as in §3) | **Pass**: all six samples and the built-in sample |
| Corpus, 14 decks at `b94da4b` (SHA-256 checked, kept outside the repo) | `.pptx` round trip: **13 of 14**, as before; deck 11 still loses each narration's play length (corpus item 7). PDF/A-2b (veraPDF) and PDF/X-4 checks: **14 of 14**. `.pptx` → `.slidecraft` → `.deckcraft` gives the same bytes as `.pptx` → `.deckcraft`: **14 of 14** |

**Benchmarks, re-measured.** The bench deck was rebuilt from commands in the same shape as
before: the Harbor kit, 66 library slides and 33 Dark duplicates coming in with Smart Animate,
100 slides in all. The library slides now sit on 34 `Library: …` master layouts (45 layouts in
all). Release build, 4-vCPU Linux container, `deckcraft-cli bench --runs 9`:

| Step (100 slides) | Before (§3) | After decision 008 | Budget |
|---|---|---|---|
| Save `.slidecraft` | 8.0 ms | 14.1 ms | 500 ms ✔ |
| Open `.slidecraft` | 18.5 ms | 26.8 ms | 1,500 ms ✔ |
| Open an old package (migration) | 56.2 ms | 64.6 ms | 1,500 ms ✔ |
| Export PDF/X-4 | 3.60 s | 4.42 s | 10 s ✔ |
| Export PDF/A-2b | 3.44 s | 4.37 s | 10 s ✔ |
| Import `.fig` / IDML, 100 frames or pages | 28.4 / 16.2 ms | 47.1 / 16.8 ms | 1,500 ms ✔ |
| Open; mode switch | 21.4 ms; 5.3 ms | 23.2 ms; 2.5 ms | 1,500 ms / 100 ms ✔ |
| Smart Animate frame, median (slowest) | 1.5 ms (2.8 ms) | 2.2 ms (4.2 ms) | 16.7 ms ✔ |
| Morph frame, median (slowest) | — | 3.0 ms (5.4 ms) | 16.7 ms ✔ |

All budgets still pass. The deck is a little bigger (55 KiB): the layouts carry the artwork.
The mode switch is faster, because library slides no longer hold component instances. Times on
this shared container vary by tens of percent between runs, so the small rises in save, open and
export are within its noise.

**Found while rebuilding the bench deck (not fixed here; it predates the merge):**
`slide.fromLibrary` moves the current slide to the new one but leaves the slide selection on the
slide that was selected before. A following `transition.set` with no `index` then changes the
previously selected slide. `slide.new` resets the selection, and `slide.fromLibrary` should too.
The bench script works around it with `slide.go` after each library slide.

**Not changed:** the open Phase 6 questions in §5 (first the `.slidecraft` name clash), CI,
`docs/upstream/`, the craft-libs pins and the installer patch.
