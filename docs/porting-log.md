# Porting log

Every capability brought into this app from FigCraft, DesignCraft or `craft-libs`: what was
taken, how (lifted as a crate, depended on, or re-implemented against the host model), and why.
The capability-by-capability plan is in [`recon.md`](recon.md) §9; decisions that need the owner
go to `docs/decisions/`.

## Phase 1: Foundations (2026-11-18)

Nothing was ported. Every Phase 1 item was either already in the host or built here.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Base | storytold/deckcraft `main` | Merged upstream `main` (v0.19.0, `5c69849`) into the fork | The owner chose to move first. 132 commits, no conflicts; the patches' tests and `cargo xtask ci` pass on the result. Brings the `craft-libs` cut-overs (DrawingML geometry and colour, the `.deckcraft` package layer, video codecs) that later phases build on |
| Enforced layering | DesignCraft `xtask/src/layers.rs` | Keep the host's | The host already has `cargo xtask layers` with the same shape (layer table, UI-crate ban below L6, dev-dependency exceptions) and it runs in `cargo xtask ci`. 18 crates, no violations |
| Command registry | FigCraft `cmd.rs` (`spec!`), DesignCraft `cmd.rs` | Keep the host's; add audit tests | The host and DesignCraft registries are the same design; FigCraft's lacks `enabled` and keeps menus apart. What was missing was a check, not a mechanism ([`command-audit.md`](command-audit.md)) |
| Copy-on-write document, O(1) undo | FigCraft `imbl` node map; DesignCraft `Arc` spreads | Keep the host's; measure it | The host already shares every untouched slide, master and media item between undo steps (`Arc<Slide>`, `Arc<Master>`, `Arc<Vec<u8>>`), with a byte budget. `imbl` is MPL-2.0, outside the licence allowlist. Measured: an undo step keeps ~28 KiB on a 100-slide deck against ~21 KiB on an 8-slide one, so the cost follows the slide edited, not the deck |
| Golden-image harness | DesignCraft's damage-region pixel tests; FigCraft's retained-render random walk | Built in the host | Both siblings compare renders inside their own renderer's tests against their own document model. The host needed whole-deck comparison against stored pictures: `deckcraft_render::golden` (compare with a channel and area tolerance, a diff picture, PNG decode) and `crates/engine/tests/it/golden.rs` |
| `.pptx` round trip by pixels | — | Built in the host | `crates/engine/tests/it/pptx_roundtrip.rs`: each sample deck goes through `.pptx` and must still match its golden pictures; `DECKCRAFT_PPTX_CORPUS=<folder>` runs a loss report over decks kept outside the repository |

## Phase 2: Typography (2026-11-23)

The owner gave the go-ahead on 2026-11-23 without choosing between the shared crates and copies
(recon §11 item 3); this phase uses the recommended default, the shared `craft-text`, which is
also upstream's rule for `craft-libs`.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Paragraph composer (Knuth–Plass) | DesignCraft `compose::breaker`; `craft-text::linebreak` | Depend on `craft-text` (`linebreak`, `hyphen`) at the rev the workspace already pins (`63196e6`); re-implement the item builder against the host's shaped cells (`crates/text/src/compose.rs`) | `compose` takes DesignCraft's `Document`/`Story` and cannot be lifted (recon §1 item 4). `craft-text` is the same breaker extracted with no document types: box/glue/penalty items, three elasticity tiers, rag, hyphenation zone, hanging edges, and a greedy fallback with bounded work. The host keeps its shaping, bidi and placement; only the choice of breaks changes |
| Hyphenation | DesignCraft `compose::hyphen`; `craft-text::hyphen` | `craft-text`, US English only | Bundled public-domain dictionary plus CC0 patterns. The other languages' hypher patterns carry licences outside the allowlist, so no language feature is enabled; non-English runs (by `lang`) are not hyphenated |
| Optical margin alignment | DesignCraft `compose::breaker::hang` | Copied the protrusion table; applied through `craft-text`'s `Item::hang` | Sibling Craft code (MIT OR Apache-2.0) may be copied (AGENTS.md §2). The table is standard protrusion amounts; the placement change is the host's |
| Where the switch lives | — | Three optional `ParaProps` fields (`composer`, `hyphenate`, `opticalMargin`) that inherit through masters, layouts and placeholders like every other paragraph property | Unset means the single-line breaker, so every existing deck and every `.pptx` lays out exactly as before (tested). New decks can opt in per style level |
| `.pptx` storage | — | An `a:pPr/a:extLst/a:ext` with SlideCraft's own URI and `sc:typography` | PowerPoint has no markup for these. Extensions with unknown URIs are kept and ignored, so SlideCraft round-trips them and PowerPoint breaks lines its own way. Saved text never changes: an automatic hyphen is drawn, not inserted |
| Paragraph and character styles | DesignCraft `doc::styles` (paragraph/character styles with based-on chains) | Re-implemented on the host model (`crates/model/src/text_style.rs`, `style.*` commands) | DesignCraft's styles hang off its own story model. Here a style is a named `ParaProps` + `RunProps` pair; paragraphs and runs name one, and `resolve::para`/`resolve::run` put it between direct formatting and the placeholder chain. Built-ins (Title, Subtitle, Heading, Body, Caption, Quote, Big Number; Strong, Emphasis, Accent) use theme fonts and colours, so they restyle with the theme; Phase 4's variables will take over that binding |
| Styles in `.pptx` | — | Flattened into direct formatting per shape on export; ids in `a:pPr`/`a:rPr` extensions; the deck's definitions as JSON in a `p:presentation` extension; the reader strips what the styles supply | PowerPoint has no named text styles. Flattening shows the same text in PowerPoint; stripping on import makes the round trip exact, so editing a style later still reaches the paragraphs |
| Readable coloured styles | — | Built here | A style's text colour with under 3:1 contrast against the shape's solid fill gives way to the shape's own text colour, in rendering and in the `.pptx` flattening alike. Found when Big Number (Accent 1) vanished on the default Accent 1 shape |
| Baseline grid | DesignCraft `compose::grid` (page grid, align-to-grid per paragraph) | Re-implemented (`BaselineGrid` on slide, layout and master; `ParaProps::snap_to_grid`; `snap_to_grid` in `crates/text/src/layout.rs`) | The idea is the same: lines of opted-in paragraphs move down onto the next grid line, later lines move with them. The grid is resolved once into `resolve::Ctx`, so every caller of `layout` (drawing, carets, hit testing) sees the same lines without a new option. Only horizontal text in unrotated, unflipped shapes snaps; shapes inside groups snap by their own coordinates. `.pptx` keeps it in a `p:extLst` extension that the reader takes back out of the kept extensions |
| Threaded text | DesignCraft `compose` threaded frames (a story laid out frame after frame) | Re-implemented (`Shape::thread_next`; `deckcraft_render::thread`; `text.threadTo`, `text.unthread`) | DesignCraft's stories live apart from frames; here the first box holds the text and `thread::flow` lays it out box after box, cutting at the first line a box cannot hold, so drawing, PDF and placed text all use the same flowed slide. Editing a later box edits the first. `.pptx` gets each box's part as real text (PowerPoint has no threads) plus a `cNvPr` extension naming the next box and whether a paragraph was cut; the reader joins it all back into the first box. The flow runs in the engine before export, because the layering keeps `pptx` from depending on `render` |
| Text wrap | DesignCraft `compose::wrap` (contour and bounding-box wrap with per-line exclusions) | Re-implemented, bounding box only (`Shape::text_wrap`; obstacles in `resolve::Ctx`; per-line cuts in `crates/text/src/layout.rs`; `arrange.textWrap`) | The obstacle carries the wrap, as in page layout. Each line keeps the wider side of every obstacle it meets, from line positions estimated at the paragraph's line pitch; both breakers take per-line widths, so the paragraph composer still balances the cut lines. Text not anchored at the top is stacked twice so the cuts follow where anchoring puts the lines (found on a screenshot of a middle-anchored box). Unrotated shapes, one column, horizontal text. `.pptx` keeps the margin in a `cNvPr` extension; PowerPoint lays the text out unwrapped |
| Pro tables | DesignCraft `compose::table` (column styles, decimal tabs) | Re-implemented on the host's tables (`Table::col_formats`, `Table::header_style`; `table.columnFormat`, `table.headerStyle`) | Banding, header/total rows and first/last columns were already the host's (PowerPoint has them). Added per-column alignment, alignment on the decimal point and paragraph styles, and a header-row style, applied in `deckcraft_render::table::cell_body`, the one path drawing, carets and typing share. Decimal alignment right-aligns each paragraph and pads it by how much narrower its shaped fraction is than the column's widest (counting digits failed: Inter's figures are proportional). `.pptx`: alignment and styles are written onto the cells, marked as coming from the column, and the formats ride in an `a:tblPr` extension; the reader takes the derived settings back out. Decimal padding is not written (PowerPoint gets right alignment) |

## Phase 3: Canvas and layout (2026-11-23)

`storytold/craft-libs` was checked first (AGENTS.md "Shared libraries"): it has no layout,
path-boolean or vector-network crate. FigCraft (`storytold/figcraft` `main`) is the behavioural
reference; its `figcraft-layout` and `figcraft-pathops` work on `figcraft_doc::Document`, whose
node store is `imbl` (MPL-2.0, outside the allowlist), so nothing was lifted from them.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Grid view and single-slide view | FigCraft's canvas board; the host's Slide Sorter | Keep the host's sorter as Grid view; add `view.grid` (Cmd/Ctrl+Alt+B) to switch in one keystroke | The sorter already has sections (add, rename, fold, drag), drag to reorder, multi-select and zoom. The view is window state ([`decisions/003-view-mode.md`](decisions/003-view-mode.md)) |
| Editing inside groups | FigCraft's selection (enter a frame or group, Esc out) | Re-implemented (`edit.selectChildren`, `edit.selectParent`; Enter, Shift+Enter, Esc; a double-click into a group; clicks pick members once inside) | The host kept members in each group's child space, so a member's stored box was not where it was drawn once the group moved; selection handles and drags would be off. `deckcraft_model::canvas::normalize_groups` now keeps every unrotated, unflipped group's child space equal to its box (on open and after each edit, for the slides the edit touched), which draws identically. Rotated and flipped groups are not entered |
| Distance measurement | FigCraft's Alt-hover measurement | Re-implemented (`arrange.measure` query; Alt over the canvas draws the distances) | Pure geometry (`cmd::canvas::measure`): gaps between boxes apart, edge to edge for boxes inside one another or overlapping |
| Frames | FigCraft `NodeKind::Frame` | Re-implemented as optional fields on a group (`Shape::frame`: clip, corner radius; the group's own `fill`, `line`, `effects`), as decision 002 says | A frame draws its box behind its members, may clip them, is not refitted to them, and stops fill/outline commands from recolouring its members. `frame.create`, `frame.set` |
| Constraints | FigCraft `apply_constraints` | Re-implemented (`Shape::constraints`; `canvas::constrain`; `layout.constraints`) | Applied in the same normalisation pass: when a frame's box differs from its child space it was moved or resized, so its members are placed by their pins (start, end, both, centre, scale) instead of being scaled |
| Auto layout | FigCraft `figcraft-layout` (flow, wrap, grid tracks, hug/fill/fixed) | Re-implemented as a pure solver (`deckcraft_model::autolayout::solve`) applied by the engine's canvas pass, innermost frame first; behaviour and tests modelled on FigCraft's | The FigCraft solver mutates its own document. Here the solver takes sizes and returns boxes, so it is tested without a document; the engine writes the boxes into the tree after every edit of a slide that has frames. `layout.set`, `layout.child`, `layout.remove`. Text is measured by the host's own autofit, not by the solver |
| Vector networks | FigCraft `VectorNetwork` (vertices, segments with tangents, regions) | Re-implemented (`deckcraft_model::vector`; `vector.create`, `vector.set`, `vector.moveVertex`, `vector.fromPath`, `vector.get`) | The network is stored on the shape in its own box and its geometry is derived from it: one fill-only custom path per region and one stroke-only path for the segments, runs through two-way points drawn as one path so corners join. The renderer, hit testing and `.pptx` (`custGeom` paths can be fill-only or stroke-only) need nothing new. A network whose outline is changed another way (Edit Points, Change Shape) becomes a plain path |
| Pen and pencil | FigCraft pen and pencil tools | Kept the host's: Curve and Freeform (pen), Scribble (pencil); `vector.fromPath` turns what they draw, or any preset, into a network (points that meet are merged) | The host's tools already draw Bézier and freehand paths with Edit Points; what was missing was the network, not the tool |
| Editable booleans | FigCraft `BooleanOp` nodes; `figcraft-pathops` (`linesweeper`) | Re-implemented on the host's Merge Shapes polygon overlay (`i_overlay`, already a dependency): a group with `Shape::boolean` (union, subtract, intersect, exclude) whose `geom` is the result, recomputed by the canvas pass after every edit; drawn with the group's own fill, outline and effects (`boolean.create`, `boolean.setOp`, `boolean.flatten`) | `figcraft-pathops` depends on `figcraft-doc`; `linesweeper` would be a second boolean engine next to `i_overlay`. Operands stay members, edited in place (P3.2) |
| Effects | FigCraft layer blur, background blur, noise (`figcraft-render`, tiny-skia) | Re-implemented on `vello_cpu` (`Effects::layer_blur`, `background_blur`, `noise`; `format.blur`, `format.noise`) | Layer blur is a blur filter layer around the shape. Background blur draws the slide's backdrop and the shapes below again, blurred, inside the shape's outline, before the shape (top-level shapes). Noise is a fixed grain tile (deterministic, so goldens are stable) over the fill |
| Display P3 colour | FigCraft `figcraft-color` (P3 colour spaces) | Depend on `craft-color-transform` and `craft-color` from `craft-libs` (rev `249a41b`) for the P3 → sRGB matrix and transfer curve; `Shape::p3` keeps the originals (`format.p3`) | The shared crate already has Display P3 primaries and Bradford adaptation. The renderer and window are sRGB, so the fill or outline holds the nearest sRGB colour (clipped per channel) and is what is drawn and saved to `.pptx`; the P3 original survives SlideCraft's own files and is dropped if the colour is changed another way |
| Phase 3 in `.pptx` | — | One shape-level extension, `sc:canvas` on `p:cNvPr` (JSON of the canvas fields; `crates/pptx/src/canvas_ext.rs`), plus two writer steps for PowerPoint: a frame's background rectangle as its first member (dropped on reading) and an editable boolean written as one `p:sp` with its result `custGeom` (rebuilt from its operands on reading) | PowerPoint keeps unknown extensions and ignores them, so it shows the nearest static result: resolved boxes, the frame's box, the boolean's result, the network's outline, the sRGB colour. One JSON extension rather than one element per feature keeps the 2026-12-14 slot migration to a single `Shape.raw_ext` line (`docs/upstream/craft-libs-fork-plan.md` §3) |

## Phase 4: Design system (2026-11-25)

`storytold/craft-libs` was checked first (AGENTS.md "Shared libraries"): it has no variables,
styles or components crate. FigCraft (`storytold/figcraft` `main`) is the behavioural reference;
its `figcraft-doc` keeps variables and components in its `imbl` node store (MPL-2.0, outside the
allowlist), so nothing was lifted.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Variables, collections, modes, aliases | FigCraft variables (collections with modes; colour, number, string, boolean; aliases) | Re-implemented (`deckcraft_model::variables`; `Presentation::design`, an `Arc` shared between undo steps; `variable.*` commands; View ▸ Variables pane) | Same concepts and limits (alias chains are bounded and cycles refused). The deck has a mode per collection; a slide may use another (`Slide::modes`) |
| Colour bindings resolved when drawn | FigCraft resolves bound paints at render time | A new colour base, `ColorBase::Var { id, last }`, resolved by `resolve::Ctx::color` against the deck's variables and the slide's modes | Any colour in the deck (fills, outlines, text, gradient stops through `{variable: id}` colour params) can name a variable. A Light/Dark switch changes one value in the deck and copies no slide, as recon §4.2 planned. `last` is what readers without the variables (PowerPoint, an older SlideCraft) see; the engine refreshes it before `.pptx` export |
| Theme ↔ variables | — | Built here: a colour variable may map to one of the theme's 12 colour slots, a string variable to the heading or body font; the engine's design pass keeps every master's theme equal to those variables' active mode, and takes a theme changed by Design ▸ Themes/Colors/Fonts back into the active mode | Everything that already uses theme colours (placeholders, theme-coloured shapes, backgrounds, colour pickers) restyles with a mode switch, and `.pptx` gets a real theme in the active mode, which is the brief's mapping |
| Number, string and boolean bindings | FigCraft binds variables to layout and text fields | `Shape::bindings` (corner radius, gap, cross gap, padding, width, height, outline width, font size, font family, text, visibility), written into the field by the engine's design pass on the slides that bind a changed variable, then laid out by the canvas pass | These drive auto layout and text layout, which read the stored fields; resolving them only when drawing would leave layout, hit testing and `.pptx` stale. Only slides with bindings are visited, and a slide whose fields already hold their values is not copied |
| Variables in `.pptx` | — | The design system as JSON in a `p:presentation` extension (`sc:design`); a slide's modes in a `p:sld` extension (`sc:modes`); a shape's bindings and colour-variable paths in its existing `sc:canvas` JSON | PowerPoint shows the resolved colours, sizes and text. No new craft-pptx slot beyond the Phase 2/3 ones (`docs/upstream/craft-libs-fork-plan.md` §3 step 3) |
| Paint, effect and grid styles | FigCraft paint, effect and layout-grid styles | Re-implemented (`deckcraft_model::design_styles`; `Shape::styles`, `Slide::grid_style`; `designStyle.create/update/apply/delete/list`; Assets pane) | A style's look is written into the shapes that use it by the engine's design pass when the style changes; a shape whose fill, outline or effects are changed by another command (Shape Fill…) forgets that link, as Figma detaches a style when the property is edited. A paint style's colour may name a colour variable, so it restyles with a mode switch. Grid styles are drawn over the slide or frame while editing only |
| Text styles on variables | — | Phase 2's paragraph and character styles gain `bindings` (font size, family) and take a colour variable in `run.fill` (`style.bind`) | The deck's text styles live at deck level, so the design pass rewrites the style, not the slides; every paragraph using it follows |
| Components, variants, properties, instances, overrides, swap | FigCraft components, component sets, component properties (text, boolean, instance swap) and instances | Re-implemented (`deckcraft_model::component`; `DesignSystem::components`; `Shape::instance`, `Shape::main_of`; `component.*`, `instance.*`; Assets pane) | An instance is a frame whose members are built from its component (`component::materialize`) with its property values and overrides, under ids of its own kept in a map, so selections survive updates. The main may sit on a slide and is edited with every tool: the design pass copies it into the library and rebuilds each instance of a changed component, keeping overrides. Typing into an instance, or changing a layer's fill or visibility, is captured as an override; other edits inside an instance are reset (geometry follows the component). Variant switches and swaps carry overrides across by layer name. Nested instances expand to depth 8 |
| Styles and components in `.pptx` | — | In the same `sc:design` JSON and `sc:canvas` keys (`styles`, `instance`, `mainOf`); a slide's grid style as `sc:modes/@gridStyle` | PowerPoint sees the instances' members as ordinary shapes in a group (they are written as drawn) |
| Built-in themes on variables (the theme kit) | — | Built here (`deckcraft_model::design_kit`; `design.kit`): each built-in theme becomes a `Theme` collection with Light (the theme as designed, text and links darkened only where they would miss WCAG AA) and a derived Dark mode (a deep background in the theme's own hue, light text, accents and links lifted until they read), its 12 colours and 2 fonts mapped to the theme, semantic colours (`color/surface`, `color/on-accent`, `color/accent-text`, `color/border`), spacing, radius and type scales. Design ▸ Themes refreshes both modes of a deck that has the kit | FigCraft has no slide themes; the themes, colours and numbers are our own. Contrast rules are checked for every theme in both modes by a model test and by the contact sheet |
| Layout library (34 layouts) | FigCraft templates (none for slides); the brief's list | Built here (`crate::library`; `slide.fromLibrary`, `slide.library`; Assets pane ▸ Layouts): frames with auto layout, kit variables bound to font sizes, gaps, padding and radii, kit colours, and nine library components (stat card with Small/Large variants, feature card, quote, person, step, agenda item, logo, price tier with Default/Highlight variants, check item) added to the deck on first use. Text boxes size to their text (`library_fit`), and the design pass does the same for instances it rebuilds, so layouts reflow when the words or the theme's fonts change | Recon §4.2 suggested placing placeholders in auto layout frames on master layouts. PowerPoint keeps placeholders at the top level of a layout, and the frames that make the layouts reflow are groups, so the library makes slide content on the Blank layout instead (decision for the owner, report §5). Pictures are gradient stand-ins: the repository ships no photographs |
| Tidy up | FigCraft's Tidy up (selection → evenly spaced grid) | Re-implemented (`arrange.tidy`): rows found from the objects' vertical centres, each row left to right, the gap from the median of the gaps (or given), then one undo step of `frame.create` + reordering + `layout.set` grid with hug columns | Uses Phase 3's frames and auto layout, so the result stays tidy as members change |

## Phase 5: Presenting (2026-11-30)

`storytold/craft-libs` was checked first (AGENTS.md "Shared libraries"): it has no animation,
show or prototyping crate. FigCraft's Smart Animate and prototyping connections live in its
`imbl`-based document (MPL-2.0, outside the allowlist), so they were the behavioural reference
only. Everything below is re-implemented against the host model, as decision 002 says.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Smart Animate | FigCraft Smart Animate (layers matched by name within their parents) | Re-implemented in `deckcraft_anim::smart` next to the host's Morph: layers matched level by level by stable node id, then layer name, then Morph's own fallbacks (same text, same preset geometry); matched unrotated groups and frames whose child space is their box are opened, their own box drawn as an empty frame and their members matched in turn. Easing options; `bouncy` overshoots | Reuses Morph's frame builder (colour blends, crop and outline morphs, word morphs) and the renderer's `render_blend`, so Smart Animate draws exactly as Morph does, shape by shape. Morph itself is unchanged for decks that use it |
| Stable node ids | FigCraft node ids (stable across duplication within a file) | `Shape::node`: `slide.duplicate` gives each copy the node of the shape it was copied from (`Shape::node_id`); every shape still has its own deck-wide id | Ids are deck-wide in the host, so the copy cannot keep its source's id; the node is what "the same layer" means across slides. Component instances rebuild their members, so those match by layer name (variant switches keep layer names) |
| Smart Animate in `.pptx` | — | PowerPoint's Morph (Objects) plus a slide extension (`sc:transition`) that restores Smart Animate; nodes in `sc:canvas` | PowerPoint plays the closest effect it has. A Morph that PowerPoint replaced with something else stays what PowerPoint made it |
| Rehearse Timings | The host's rehearsal (one `transition.timing` per slide, no pause) | Kept, with a clock of its own (`deckcraft_anim::Rehearsal`: Pause, Repeat, a slide's visits add up) and one undo step for every slide's time (`show.rehearsal`) | Same behaviour where nothing is paused; undoing a rehearsal no longer takes one undo per slide |
| Talk length and pace | — | `ShowSettings::target_secs` (`show.target`), `deckcraft_anim::{plan, pace}` and `show.pace`; the presenter view shows the target, the time left and ahead/behind | The plan is the rehearsed times, the target shared among slides without one. In `.pptx` as an `sc:talkTarget` extension of `p:showPr` |
| Polls and alignment scales | FigCraft has none; Figma Slides' live polls and alignment scales (observed behaviour) | `deckcraft_model::interactive`: the data on a frame (`Shape::interactive`), its members made from it (question, rows of bars or columns of steps); `interactive.*` commands; votes by click in the show, kept in the deck | Members are ordinary shapes, so every renderer, export and PowerPoint show the results so far without new drawing code |
| Prototype links | FigCraft prototyping connections (on click → navigate, with an animation) | A shape's ordinary slide link (`Shape::click`) plus `Shape::proto` (instant, dissolve or Smart Animate, and a duration); the show plays that animation instead of the slide's own | PowerPoint follows the plain link. On-hover and after-delay triggers are not done |
| Labs flag | — | `Prefs::labs_interactive` (`labs.set`, Preferences ▸ Labs), off by default: the interactive commands are disabled and the show neither votes nor plays prototype animations | The brief asks for interactive slides behind a flag; a session preference keeps decks the same whether the flag is on or off |

## Phase 6: Import/export (2026-11-30)

`storytold/craft-libs` was checked first (AGENTS.md "Shared libraries"). It has `craft-pdf`
(PDF/X output intents, Krilla's PDF/A validators), `craft-cms` (a CC0 FOGRA39 profile),
`craft-fig` (the `.fig` container, the kiwi canvas and a mapping onto Figma's REST JSON) and
`craft-idml` (IDML packages and their layout and story model). All four are used at the craft-libs
pin the workspace already had for `craft-pdf` (`63196e6`); no pin moved.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Native archive | DesignCraft's and FigCraft's native packages; the DeckCraft package (`craft-deckcraft-format`) | Built here: `deckcraft_format::archive`, a ZIP with its own `mimetype`, a manifest (magic, format version, oldest reader version, contents, features) and the document; members read with the shared package's bounded reader, written with `craft-zip` | The document model is the host's, so the archive stores it as the package does; what is new is an identity that can't be confused with DeckCraft's legacy `.slidecraft`, versioning and migration. Spec: [`slidecraft-format.md`](slidecraft-format.md) |
| PDF/X-4, PDF/A-2b | DesignCraft's `designcraft-pdf` (`Standard`, `pdfx.rs`) on `craft-pdf` | Depended on `craft-pdf`'s print settings and Krilla's PDF/A-2b validator; **adapted** DesignCraft's `make_pdfx4` (XMP dates as an incremental update) into `crates/pdf/src/print.rs`; its parser-based checks became development-only tests | The host draws each slide as artwork plus a text layer, so the slide pipeline stays; only the file around it changes. `xtask pdf-deps` keeps PDF reading out of production, so the PDF/X-4 checks that parse the result run in tests and in the report (veraPDF for PDF/A-2b) |
| `.fig` import | FigCraft's `.fig` importer (`crates/format/src/fig/`: the REST JSON onto FigCraft's document) | Depended on `craft-fig` (container, kiwi canvas, `to_rest`) and `craft-figma-rest` (the typed REST model); **re-implemented** the mapping onto slides in `deckcraft_import::fig` | FigCraft maps onto its own `imbl` document, which the host doesn't have (decision 002). The REST JSON is a public, documented shape, so the host's mapping reads only that: top-level frames become slides; layers become preset shapes, custom geometry, text boxes, pictures and groups |
| IDML import | DesignCraft's IDML import (`crates/idml/`, onto DesignCraft's stories and frames) | Depended on `craft-idml` (package, spreads, pages, page items, stories, swatches); **re-implemented** the mapping onto slides in `deckcraft_import::idml` | DesignCraft's import targets its threaded-story document model; the host needs pages as slides, so only the reading is shared |
| Test inputs for both | — | `deckcraft_import::fixtures`: `.fig` and IDML files written in code with the crates' own writers (`craft_fig::write_archive`, `craft_idml::write_package`) | No Figma- or InDesign-produced file may be committed (AGENTS.md §1.1) |

## Phase 7: Comments, plugins, image hook, agent flow (2026-12-02)

`craft-libs` was checked first: it has no plugin sandbox, comment model or outline flow. The
plugin interpreter is `wasmi` from crates.io, as FigCraft uses it, so no craft-libs crate joins the
fork plan's list (decision 004) and no pin moved.

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Pinned comments | FigCraft's comments (in its `imbl` document, MPL-2.0 store) | **Re-implemented** on DeckCraft's own `comment.*` and `Slide.comments`: an anchor in the layer's box, kept by an engine pass after every edit (`crates/engine/src/comments.rs`); `.pptx` keeps PowerPoint's modern comments and adds `sc:commentPins` | Decision 005 keeps comments only; DeckCraft already had threads and resolve |
| Plugin sandbox | FigCraft's `figcraft-plugin` (`sandbox.rs`, `manifest.rs`, `wasmi`) | **Adapted** into `deckcraft-plugin`: the same metered interpreter, host-call pattern and limits; panels, widgets, settings and file saving left out; a **wall-clock limit added** (fuel handed out in slices); WebAssembly text accepted as a module | Self-contained and document-free, as Phase 0 expected; the time limit is the brief's |
| Plugin policy | FigCraft's `crates/engine/src/extensions/plugins.rs` | **Adapted** into `crates/engine/src/plugins.rs`: deny list, read-only check, rollback of refused calls; file access through DeckCraft's automation roots (`AutomationRoots::none` unless granted) | DeckCraft's command registry and file checks differ from FigCraft's |
| Image hook | — (decision 006) | Built here: `crates/engine/src/imagegen.rs` | No product is named; nothing to port |
| "Make me a deck" | — | Built here: `crates/mcp/src/deck_flow.rs`, on commands only | The brief's proof of the command surface |

## Phase 8: Polish and release (2026-12-09)

| Item | Source considered | Decision | Why |
|---|---|---|---|
| Accessibility tree checks | FigCraft's `a11y.rs` and `a11y_tests.rs` (read for the approach) | **Re-implemented** as `crates/ui-egui/src/a11y_tests.rs`: one sweep opens every surface (ribbon tabs, panes, views, File pages, every hosted dialog, Preferences, the palette, the slide show) and walks the AccessKit tree for operable nodes without a name, with egui_kittest's own rules (placeholder names a field; read-only fields need none) over more roles | After the upstream merge most of the interface is craft-ui components, which already publish names, roles and states and move real focus (F6 between panes, Tab within); FigCraft's own widget helpers have nothing left to cover. No code copied |
| Ribbon key tips | `craft-menu`'s `Keytips` (craft-libs, already a dependency) | **Depended on**: wired over SlideCraft's ribbon in `ribbon::keytips`, letters from the captions in the interface language (`assign_keytips`), File keeps F to match Alt+F | The shared component exists and no Craft app had wired it yet; it gives Alt/F10 access to every ribbon control, which standards/accessibility.md rule 1 asks for |
| Interface contrast | `craft-theme`'s `contrast_ratio` and `resolve` warnings | **Depended on**: the pane tokens and the suite theme are checked in Light and Dark (`theme.rs` tests); SlideCraft's own pane tokens were changed to pass | One WCAG implementation for the suite |
| Shortcut reference | The command catalogue (`app::catalog::build`) and the show's `ShowCommands` | Built here: `docs/shortcuts.md` is generated and checked by `keyboard_tests` | Stays true as commands change |

## Attribution carried over

None in Phase 1: no code or asset was copied from FigCraft, DesignCraft or `craft-libs`. The new
sample deck, its picture and the golden pictures are contributor-original (`ATTRIBUTION.md`).

Phase 2: the optical margin protrusion table in `crates/text/src/compose.rs` (`hang`) is copied
from DesignCraft's `crates/compose/src/breaker.rs` at `d3190ef` (MIT OR Apache-2.0, Copyright (c)
2026 ArtCraft Team and the DesignCraft contributors); `NOTICE` carries that line. The US English hyphenation
dictionary and patterns come in through the `craft-text` dependency and are listed in
`ATTRIBUTION.md` under "Bundled through dependencies".

Phase 5: nothing copied. The sample deck and its pictures are contributor-original (`ATTRIBUTION.md`).

Phase 6: `make_pdfx4` and its byte helpers in `crates/pdf/src/print.rs` are adapted from
DesignCraft's `crates/pdf/src/pdfx.rs` and `transitions.rs` at `602c4ed` (MIT OR Apache-2.0);
`NOTICE` carries that line. The Coated FOGRA39 output intent profile comes in through
`craft-cms` (CC0-1.0) and is listed in `ATTRIBUTION.md`.

Phase 8: nothing copied. FigCraft's accessibility tests were read for the approach only; the key
tips and contrast helpers come in through craft-libs, already a dependency.

Phase 7: the plugin sandbox and manifest (`crates/plugin/src/sandbox.rs`, `manifest.rs`) and the
plugin policy (`crates/engine/src/plugins.rs`) are adapted from FigCraft at `e75a954` (MIT OR
Apache-2.0); `NOTICE` carries that line. The sample deck, its pictures (drawn by a stub program in
the test), the sample plugin and the golden pictures are contributor-original (`ATTRIBUTION.md`).


## Upstream merge (2026-12-08)

[Decision 023](decisions/023-upstream-merge-moved-up.md): upstream DeckCraft `main` at `680f2bb`
(800 commits) merged on the craft-libs fork. Upstream replaced two things SlideCraft had built on,
so SlideCraft's work was carried over onto the replacements rather than merged line by line.

**`.pptx`.** Upstream now reads and writes through `craft-pptx`. SlideCraft's own reader and
writer were removed. `crates/pptx/src/slidecraft.rs` writes every `sc:` extension (typography,
runs, grid, threads, wrap, columns, canvas, modes, transitions, comment pins, talk target, design
system, text styles) into the fork's `raw_ext` slots and reads them back; `p:presentationPr`
(Recent Colors and the talk target) is patched after `craft-pptx` writes the package. A
presentation saved by the older SlideCraft writer still opens: its `p:showPr` talk target is read.

**Interface.** Upstream rebuilt the ribbon, panes, dialogs, canvas and Backstage on craft-ui
components (typed dialogs, `Menu`/`MenuItem`, `SplitButton`, `RibbonGroup`, a canvas view). Every
SlideCraft control was moved onto them:

| Where | SlideCraft controls |
|---|---|
| Home | Text Styles menu (paragraph and character styles, Update Style to Match Selection); Typography in the Line Spacing menu (Paragraph Composer, Hyphenate, Snap to Baseline Grid, Optical Margins) |
| Insert | Plugins menu (commands, file access, Remove, Import Plugin…); Generate Picture…; Labs: Poll, Alignment Scale, Prototype Link |
| Design | Baseline Grid menu |
| Shape Format | Convert to Vector Network; the editable Merge Shapes ops; Link Text Boxes menu |
| Picture Format | Crop is a split button: Crop mode, plus Crop to Shape, Aspect Ratio, Fill, Fit and the preset crops |
| Table | Column menu (column alignment, decimal tabs, column and header row styles) |
| Animations | Reverse Path Direction in Effect Options for a motion path |
| Canvas | Grid style bands, comment pins, Ink Replay frames; right-click Crop and Save as Picture… |
| Comments pane | All / Open / Resolved filter (the pins follow it) on upstream's shared comments panel |
| Font dialog | Kerning for fonts |
| Backstage | PDF standard (screen, PDF/X-4, PDF/A-2b); `.slidecraft`, `.deckcraft`, TIFF and BMP in Change File Type |
| Presenter view | The talk's pace (target, time left, ahead or behind) |
| Colour menus | Recent Colors row in upstream's shared colour menu; More Colors and Eyedropper colours join it |
| Help | Check for Updates stays off (decision 018) on top of upstream's Nightly rule |

Upstream has no menu bar any more. Of the old menu bar's 91 entries, every SlideCraft one has a
ribbon, pane, context-menu or shortcut path on upstream's interface (Grid View keeps its Cmd+Alt+B
chord; Variables and Assets are View panes; frames and components are in the Format and Assets
panes); the one entry left without a path is upstream's own Right-to-Left Text Direction
(`format.rtl`). SlideCraft commands that never had a path outside the palette got one on
2026-12-09 ([pre-Phase 8 gaps](reports/pre-phase-8-gaps.md)):

| Where | Commands |
|---|---|
| Variables pane, "⋯" beside the collection and beside the modes | `variable.renameCollection`, `variable.deleteCollection`, `variable.renameMode`, `variable.deleteMode` |
| Assets pane, each component's "⋯" | `component.update` (rename), `component.addProperty`, `component.removeProperty`, `component.delete` |
| Home ▸ Text Styles | New Style from Selection (`style.define`, `style.apply`, `style.matchSelection`), Delete Style (`style.delete`), Bind Size / Color to Variable (`style.bind`) |
| Format pane ▸ Size ▸ Poll / Alignment Scale (Labs) | `interactive.set`, `interactive.reset` |

Still palette or MCP only: `comment.attach` (a new comment already pins to the selected layer),
upstream's `comment.edit` and `comment.move`, and queries such as `variable.list` that only read.

The settings folder is SlideCraft's own (`SlideCraft` on macOS and Windows, `slidecraft` on
Linux), as before, under upstream's new settings layer.
