# Phase 8 report: polish and release

> **Date:** 2026-12-10 · **Branch:** `claude/phase-8-polish-release` (from `main` at `6da4ce0`) ·
> **Commits:** `032f706` (accessibility and keyboard) · `02efc91` (docs) · the commit with this
> report · **Packaging:** the installer identity patch is **still held**: the owner said on
> 2026-12-10 that decision 007's checklist is not done (decision 019)

## 1. What shipped

| Arc | What | Where |
|---|---|---|
| P8.1 Accessibility | **The slide canvas publishes its objects** to AccessKit: each visible, non-decorative object on the current slide by its layer name, with its alt text (else its text) as the description, its kind ("Picture", "Text box", "Frame"…), whether it is selected, its place in the slide's order and its box on screen. Before, a screen reader found one "Slide canvas" node and nothing in it | `crates/ui-egui/src/canvas/access.rs` |
| | **Names**: the Variables pane's Collection and This slide lists, and Action Settings' link target list ("Link to"), had none | `panels/variables.rs`, `dialogs/action.rs` |
| | **Contrast in the app's own interface**, Light and Dark. SlideCraft's pane tokens: a deeper accent (`#AD4310`; white text on it was 3.9:1 in light and 3.1:1 in dark), faint text readable at 4.5:1, check box and slider fills at 3:1 against their background (they were 1.3–1.5:1), a separate selection fill. The craft components (ribbon, menus, dialogs, File view, presenter view) draw from the suite theme, which failed 15 of its own contrast checks in standard contrast; SlideCraft now gives it its accent seed and leaves two dark-mode pins (`text.faint`, `state.pressed`) to the theme's own contrast pass, and it fails none | `theme.rs` (`Tokens`, `interface_theme`) |
| P8.2 Keyboard | **Ribbon key tips**: press and release Alt, or F10 (on macOS only F10), and each tab shows a letter; type it and the tab's controls show theirs; typing them runs the control. Alt with a tab's letter opens it at once; the File tab keeps F, so Alt+F still opens the File view for the keyboard. Letters come from the captions in the interface language. craft-menu's `Keytips`, which no Craft app had wired yet | `ribbon.rs` (`keytips`) |
| | **A keyboard path for every command**, checked by a test that fails when a new command has none (§3). 23 pointer-only gestures are listed as known gaps (§4) | `keyboard_tests.rs` |
| | **Shortcut reference**, generated from the command catalogue and the show's keys, and checked against the file | [`docs/shortcuts.md`](../shortcuts.md) |
| | `ui.inspect` reports `keyTips`: the commands the key tips reach on the shown tab | `control.rs`, [`control-protocol.md`](../control-protocol.md) |
| P8.3 Docs | **User guide** ([`user-guide.md`](../user-guide.md)): the window, decks, themes and variables, typography, frames and auto layout, components, animation, presenting, comments, files, plugins, agents, keyboard and accessibility, preferences | `docs/` |
| | Brought up to date for the merged base: [`mcp.md`](../mcp.md) (the file formats and PDF standards the tools handle), [`control-protocol.md`](../control-protocol.md), the [file-format spec](../slidecraft-format.md) (decisions 010 and 015, desktop registration with the held patch, Phase 7's contents, version 0.20), the [porting log](../porting-log.md) (Phase 8), `ATTRIBUTION.md` | |
| | **The provisional mark** is shown, captioned *provisional, awaiting the owner's approval*, at the top of `README.md` (which showed DeckCraft's icon under the SlideCraft heading) and of the user guide; `ATTRIBUTION.md` says where it is shown | |
| P8.4 Builds | Linux release builds of `deckcraft` and `deckcraft-cli` (23 min, 4 vCPU); the web/WASM build (`cargo xtask wasm`, in `cargo xtask ci`). macOS and Windows go through the repository's CI on the PR; no workflow was enabled or changed | — |
| P8.5 Packaging | **Not applied** (decision 019): the owner has not run decision 007's checklist. The patch, the macOS rename, the vendor mimetype and the updater staying off are ready in [`packaging/slidecraft-installer-identity.patch`](../packaging/slidecraft-installer-identity.patch), as rebased on 2026-12-09 | — |

No new command: key tips run existing commands, so nothing new needed MCP exposure. No golden
picture or round trip changed (no file under `samples/` changed).

## 2. Ported and re-implemented

| Item | Decision | Why |
|---|---|---|
| FigCraft's accessibility tests | **Re-implemented** (read for the approach, nothing copied): one sweep opens 76 surfaces and walks the AccessKit tree with egui_kittest's own naming rules over more roles (menu items, tabs, links) | After the upstream merge most of the interface is craft-ui components, which already publish names, roles and states and move real focus (F6 between panes, Tab within); FigCraft's widget helpers have nothing left to cover |
| Key tips | **Depended on** craft-menu's `Keytips` (craft-libs, already a dependency) | Shared component; standards/accessibility.md rule 1 asks for Alt/F10 into the ribbon |
| Contrast | **Depended on** craft-theme's `contrast_ratio` and its resolve warnings | One WCAG implementation for the suite |

No craft-libs pin moved and no fork branch was added (§5.2).

## 3. Checks

| Check | Result |
|---|---|
| `CARGO_INCREMENTAL=0 cargo xtask ci` | **All 8 steps pass** (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm) before each commit: **2,695 tests passed, 0 failed**, 7 ignored (timing tests); 2,687 before Phase 8 |
| Names on every surface (`every_control_on_every_surface_has_a_name`) | The ten ribbon tabs and the Shape Format, Table Design, Layout and Slide Master tabs; eight task panes (Format, Animation, Selection, Comments, Designer, Background, Variables, Assets); Grid, Sorter, Outline, Notes Page and Reading views; eight File pages; every hosted dialog (32 forms and Paragraph, Tabs, Hyperlink, Find, Spelling, About); Preferences; the palette; the slide show. **3,126 controls on 76 surfaces, none unnamed** after the fixes. The presenter view (with and without its slide grid) in `every_presenter_control_has_a_name` |
| Canvas objects (`the_canvas_lists_the_slides_objects_for_screen_readers`) | A picture with its alt text, a decorative picture left out, a selected text box with its text, inside the canvas |
| Contrast (`the_panes_meet_wcag_aa_in_light_and_dark`, `the_suite_theme_passes_its_contrast_checks_in_light_and_dark`) | Pass: text 4.5:1 and control fills 3:1 on every surface the panes draw on; the interface theme in Light and Dark × standard and high contrast × both densities, for the theme and its DeckCraft overrides. The slides themselves are covered by Phase 4's design check |
| Keyboard (`every_command_has_a_keyboard_path`) | 499 commands: 71 by key, 66 by a key tip the test saw on the ribbon, 169 by the palette, 128 in a ribbon tab's menu or gallery (the key tip opens the tab; the test trusts the place the registry gives), 13 in a pane, 20 by other keys (typing, the thumbnails, a dialog), 9 agent-only queries, **23 known gaps** (§4) |
| Key tips (`the_key_tips_open_a_tab_and_run_a_control`) | F10, Insert's letter, New Slide's letters: a slide is added |
| `docs/shortcuts.md` (`the_shortcut_reference_is_current`) | Matches what the catalogue generates |
| Golden pictures, `.pptx` round trips of the samples, fork-patch tests | Unchanged, pass (in `cargo xtask ci`) |
| `.pptx` corpus, 14 decks, `Offset54/slidecraft-pptx-corpus` at `b94da4b` (SHA-256 checked, outside the repo) | **14 of 14**: 0 parts damaged on open, 0 losses after save and reopen (42 s) |
| PDF/X-4 structure (`qpdf --check`, `pdfinfo` subtype, PDF 1.6, `GTS_PDFX` intent, no DeviceRGB, no Type 3, no encryption, a trim box per page) | **22 of 22** (the seven sample decks, the built-in sample, the 14 corpus decks) |
| PDF/A-2b, veraPDF | **Not run.** The 22 PDF/A-2b files were written, pass `qpdf --check` and declare part 2 in XMP, but running the downloaded veraPDF jar was refused by this session's safety check. The owner should run it (§6) |
| Release timing tests | `plugin_timing`: empty run 0.017 ms, a call through a plugin 0.72 µs more (budgets 5 ms, 20 µs) ✔; `make_deck_timing`: 20 slides 66.4 ms with previews (slowest 204.2), 55.7 ms without (budget 2 s) ✔ |

Bench budgets, release build, `deckcraft-cli bench --runs 9` on a 100-slide deck rebuilt from
commands as before (Harbor kit; 33 blocks of a library slide, its Dark duplicate with Smart
Animate, the next library slide with Morph; 45 layouts, 51 KiB):

| Step | Pre-Phase 8 | Now | Budget |
|---|---|---|---|
| Open | 12.3 ms | 17.2 ms | 1,500 ms ✔ |
| Variable mode switch | 1.9 ms | 2.8 ms | 100 ms ✔ |
| Smart Animate frame, median (slowest) | 1.6 (1.9) ms | 1.9 (2.8) ms | 16.7 ms ✔ |
| Morph frame, median (slowest) | 2.3 (3.3) ms | 2.6 (4.3) ms | 16.7 ms ✔ |
| Save / open `.slidecraft` | 7.7 / 12.8 ms | 12.6 / 18.0 ms | 500 / 1,500 ms ✔ |
| Export PDF/X-4 / PDF/A-2b | 5.50 / 5.17 s | 6.90 / 7.01 s | 10 s ✔ |

Phase 8 changed nothing below the interface, so these are the same code on a different container
and a deck of the same shape. Everything is within budget, but the PDF exports keep rising (4.2 s
in Phase 7, 5.5 s, now 6.9–7.0 s, a screen PDF 7.0 s too) and are the budget to watch: a profile
of the export before the first release is worth it.

**Not measured here** (no display, no real OS): 60 fps pan and zoom (decision 021), screen readers
(NVDA, VoiceOver, Orca), the Windows UI Automation scan, installers.

## 4. Known gaps

- **Pointer-only commands (23)**, listed in `KNOWN_GAPS` in `keyboard_tests.rs`: Edit Points
  (moving, adding and deleting points and segments, their types, opening and closing a path),
  moving a vector network's point, adjust handles, drawing a connector, moving and deleting guides,
  selecting table cells by dragging, the media bar's scrubber, voting in a poll (Labs), adding to
  the Quick Access Toolbar (right-click), and three commands with no control at all
  (`slide.rename`, `format.caps`, `font.add`). Agents reach all of them through MCP. The
  standard's exception covers freehand drawing only, so the rest are real gaps.
- **"Ribbon tab's menu"** is trusted from the registry's place (128 commands): the test sees the
  tab's key tip, not every gallery item inside a menu; that craft-ui's menus and galleries take
  arrows and Enter is the framework's behaviour, not checked here menu by menu.
- **Key tips** reach the ribbon only: no digit badges for the Quick Access Toolbar yet (the
  component supports them).
- **Canvas**: objects are listed for the current slide's top level; a group's members aren't
  children of its node, and a shape's text is published as a description, not as text with a
  caret and selection.
- **Contrast**: SlideCraft overrides two dark pins of the suite theme in the app; the fix belongs
  in craft-libs' `artcraft.json` (§5.2).
- **Phase 8 polish not done:** the Plugins menu's parameter form (decision 009), the one-time
  Save-upgrade notice (decision 012), and moving the Variables, Assets and Frame panes onto
  upstream's shared colour menu (pre-Phase 8 gap 5; their swatches are named only by tooltips).
- **Packaging** held (decision 019). The DMG background still shows DeckCraft's art (pre-Phase 8
  §4.2).

## 5. Decisions for the owner

1. **The installer patch.** Held until decision 007's checklist runs on Windows, macOS and Linux.
   Then the next session applies it (with the macOS rename, the vendor mimetype, the updater off)
   and runs the packaging tests.
2. **The suite theme's contrast.** Fix it in craft-libs (a new branch on `Offset54/craft-libs`
   changing the two dark pins in `crates/theme/themes/artcraft.json`, offered upstream), which
   needs a pin move decision 023 doesn't allow now; or keep SlideCraft's in-app override.
   Recommended: keep the override until #4410 merges and SlideCraft goes back to
   `storytold/craft-libs`, then propose the pin change upstream.
3. **The accent.** The interface accent is now a deeper orange (`#AD4310`) for contrast; the
   provisional mark is indigo. If the mark is approved, the accent could follow it.
4. **The 23 keyboard gaps** (§4): which, if any, must have a keyboard path before the first
   release. Recommended: Edit Points and adjust handles by arrow keys, and Rename Slide.

## 6. Release-readiness checklist (owner)

- [ ] Run decision 007's installer checklist on Windows, macOS and Linux; then say so, and a
      session applies the patch (decision 019).
- [ ] Approve or replace the provisional mark (`assets/app-icon/slidecraft-mark.svg`), and decide
      the DMG background.
- [ ] Run veraPDF (PDF/A-2b profile) on the PDF/A exports of the samples and corpus decks:
      `deckcraft-cli run --in DECK --export out.pdf --export-params '{"standard":"pdfa2b"}'`.
- [ ] Measure 60 fps pan and zoom on a mid-range laptop (decision 021).
- [ ] Try the core tasks with a screen reader on each platform (NVDA or Narrator, VoiceOver, Orca):
      open, type, edit a slide, reach the ribbon by key tips, save. The tree tests don't prove
      what a screen reader says.
- [ ] Confirm the corpus fixes in PowerPoint and run `docs/pptx-corpus/fetch.ps1` on Windows
      (decision 021).
- [ ] Watch this PR's CI (macOS and Windows builds run there) and merge it.
- [ ] craft-libs #4410: once merged, move the pins back to `storytold/craft-libs`.
- [ ] Decide §5.2–5.4.
- [ ] A release needs its own yes: signing, a release feed for the updater (decision 018), tags.
