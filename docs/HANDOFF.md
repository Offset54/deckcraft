# SlideCraft: handoff

Status on 2026-12-10: **Phase 8 done except packaging** on `claude/phase-8-polish-release`
(draft PR into `main`; [`reports/phase-8.md`](reports/phase-8.md)): ribbon key tips, the canvas's
objects for screen readers, interface contrast in Light and Dark, a keyboard path test for every
command (23 pointer-only gaps listed), [`shortcuts.md`](shortcuts.md), the
[user guide](user-guide.md), docs for the merged base. The installer patch is **still held**: the
owner said the decision 007 checklist isn't done (decision 019). What the owner does before a
first release is the checklist in the report's §6.

Status on 2026-12-09: **ready for Phase 8 once the owner-only steps are done**
([`reports/pre-phase-8-gaps.md`](reports/pre-phase-8-gaps.md) §7: enable the PR's CI workflows,
the installer checklist on real machines, the provisional mark, #4410, the PowerPoint and
`fetch.ps1` checks, merging draft PR #1, stale branches). Every gap closable from the cloud is
closed on the PR branch: a provisional SlideCraft mark, agent text without the ArtCraft Launcher,
pane and menu places for palette-only commands, the installer patch rebased (still held), and
corpus, veraPDF and bench re-runs all passing.

Status on 2026-12-08: **upstream DeckCraft is merged** (`680f2bb`, 800 commits) on `claude/upstream-merge-craft-libs-fork`, with every craft-libs crate on the `Offset54/craft-libs` fork (decision 023: the owner moved decision 020's 2026-12-14 date up and turned that scheduled check off). Every open question is answered (decisions 010–023). Next: one PR of the stack into `main` (017, needs the owner's word), then Phase 8 once the owner says go. Start here if you know nothing about this project.

## Goal

This job turns this fork of DeckCraft into **SlideCraft**: one native Rust presentation app with
Figma Slides–style ease of use. It takes canvas and design-system features from FigCraft and
typography from DesignCraft, and keeps DeckCraft's presenting and `.pptx` compatibility.

The source of truth is the owner's brief,
[`brief/slidecraft-agent-prompt.md`](brief/slidecraft-agent-prompt.md). It is kept verbatim with
its `{{…}}` placeholders. The values that fill them are in decision 001, and in decision 006 for
the `{{OPTIONAL: …}}` image-generation bridge. It sets out the phases,
the acceptance checks and the rule to **stop after each phase and wait for the owner's
go-ahead**.

Repository rules are in [`AGENTS.md`](../AGENTS.md). Two of them matter here:
- No PowerPoint-produced files in this repository.
- No CI changes in feature work.

## Decisions

Made:
- **Product identity** ([`decisions/001-product-identity.md`](decisions/001-product-identity.md)):
  - name SlideCraft
  - application identifier `io.github.offset54.slidecraft`
  - native extension `.slidecraft` (since Phase 6 the SlideCraft archive,
    [`slidecraft-format.md`](slidecraft-format.md); `.deckcraft` stays the DeckCraft package)
  - phases continue on `claude/new-session-lm99ab`
- **Base moved onto upstream DeckCraft v0.19.0** before Phase 1 (merge `86be392`, no conflicts;
  [`recon.md`](recon.md) §11 item 2).
- **Upstream merged 2026-12-08 on the craft-libs fork** ([`decisions/023-upstream-merge-moved-up.md`](decisions/023-upstream-merge-moved-up.md)):
  `.pptx` goes through `craft-pptx` with the fork's extension slots
  ([`fork-patches.md`](fork-patches.md#craft-libs-fork)); the interface is upstream's craft-ui
  rebuild with every SlideCraft control carried over ([`porting-log.md`](porting-log.md#upstream-merge-2026-12-08)).
  Back to `storytold/craft-libs` once #4410 merges. The history before it:
- *Was:* **Upstream merge deferred until 2026-12-14** ([`decisions/004-upstream-merge-deferred.md`](decisions/004-upstream-merge-deferred.md)):
  upstream now delegates `.pptx` to `craft-pptx`, which can't yet keep Phase 2's paragraph,
  run, table and shape-level extensions.
  - The owner posts [`upstream/craft-pptx-extension-slots.md`](upstream/craft-pptx-extension-slots.md)
    to `storytold/craft-libs`.
  - If the slots haven't landed by **2026-12-14**, follow
    [`upstream/craft-libs-fork-plan.md`](upstream/craft-libs-fork-plan.md): fork to
    `Offset54/craft-libs` (the owner creates the repository), patch, point the five PPTX-family
    crates at the fork, merge upstream.
  - Either way, new `.pptx` work follows Phase 2's extension pattern until then.
- **Collaboration: pinned comments only** ([`decisions/005-collaboration-scope.md`](decisions/005-collaboration-scope.md)):
  live sessions, cursors, per-person undo and the sync server are dropped. Comment polish stays in
  Phase 7.
- **Image-generation bridge: a generic local command hook**
  ([`decisions/006-image-generation-hook.md`](decisions/006-image-generation-hook.md)). This fills
  the brief's `{{OPTIONAL: …}}` placeholder: opt-in, the user configures a local program,
  SlideCraft makes no network calls, and no ArtCraft naming appears.
- **Installer identity: prepared, held until tested**
  ([`decisions/007-installer-identity.md`](decisions/007-installer-identity.md)). The change is in
  [`packaging/slidecraft-installer-identity.patch`](packaging/slidecraft-installer-identity.patch)
  and isn't applied. The owner installs it on macOS, Windows and Linux first. The update channel
  and the macOS bundle and DMG rename are still to do.
- **Phase 4 and 5 open questions** ([`decisions/008-phase-4-5-open-questions.md`](decisions/008-phase-4-5-open-questions.md)):
  Smart Animate stays its own transition, the Labs flag stays an app preference, votes stay undo
  steps, Dark palettes stay derived by rule, and **library layouts are now master layouts with
  placeholders** (applied on `claude/phase-5-presenting`, merged into `claude/phase-6-import-export`; reflow given up).
- **Phase 7 open questions** ([`decisions/009-phase-7-open-questions.md`](decisions/009-phase-7-open-questions.md)):
  everything stays as shipped. Only the person sets up the image generator, plugin file access is
  one switch per plugin, the Plugins menu's parameter form is Phase 8 polish, `make_deck` picks
  layouts by rule, and PowerPoint's own comment shape anchors are not written.
- **Before Phase 8** (decisions 010–022, 2026-12-07, all as recommended in
  [`decisions/pre-phase-8-questions.md`](decisions/pre-phase-8-questions.md)):
  - `.slidecraft` stays the archive's extension, and `.deckcraft` stays DeckCraft's package (010, 011).
  - Old packages are upgraded on Save; a one-time notice is Phase 8 polish (012).
  - FOGRA39 is the PDF/X-4 intent, with a `NOTICE` line (013), and the PDF/A CFF guard stays (014).
  - The `vnd.offset54` mimetype stays, and the installers will register it (015).
  - Shared crates come from craft-libs (016).
  - One PR of the stack into `main` after the upstream merge (017).
  - **The in-app updater is off**: it offered upstream DeckCraft releases (018).
  - The installer patch is tested by the owner, then applied as Phase 8's first packaging arc (019).
  - Fork craft-libs on 2026-12-14 unless #4410 has merged (020); moved up to 2026-12-08 and done, with the upstream merge (023).
  - The owner runs the PowerPoint, `fetch.ps1` and 60 fps checks (021).
  - View mode stays window state (022).
- **Real-world test decks** live in the separate public repo
  [Offset54/slidecraft-pptx-corpus](https://github.com/Offset54/slidecraft-pptx-corpus), not here
  ([`pptx-corpus/`](pptx-corpus/manifest.md)).

Earlier questions (all decided now; context in [`recon.md`](recon.md) §11 and
[`reports/phase-1.md`](reports/phase-1.md) §5):
1. **Shared crates.** Use `craft-text`, `craft-fig`, `craft-idml` and `craft-pdf` from
   `craft-libs`, or copy the code from DesignCraft and FigCraft. Recommended: use the shared
   crates. *Decided 2026-12-07: use the shared crates (decision 016).*
2. **Document tree.** *Decided 2026-11-23: keep the nested tree
   ([`decisions/002-document-tree.md`](decisions/002-document-tree.md)).*
3. **Collaboration.** *Decided 2026-11-24: pinned comments only (decision 005).*
4. **Branches and merging.** *Decided 2026-12-07: one PR of the stack into `main` after the
   upstream merge (decision 017).*
5. **Image-generation bridge.** *Decided 2026-11-24: keep it as a generic local hook (decision 006).*
6. **Installer identity step.** *Decided 2026-11-24: prepared and held (decision 007).* Still
   waiting on the owner: install the patch on real machines and work through the checklist in 007; it is then Phase 8's
   first packaging arc (decision 019). The updater is off (decision 018).
   Building or publishing anything for release needs its own yes.

## Progress

| Phase | State | Report |
|---|---|---|
| 0: reconnaissance | Done | [`reports/phase-0.md`](reports/phase-0.md), [`recon.md`](recon.md), [`fork-patches.md`](fork-patches.md) |
| 1: foundations | Done: golden images, `.pptx` round trip by pixels, command audit, undo bench | [`reports/phase-1.md`](reports/phase-1.md), [`command-audit.md`](command-audit.md), [`porting-log.md`](porting-log.md) |
| 2: typography | Done: paragraph composer, hyphenation, optical margins, styles, baseline grid, threaded text, text wrap, table column formats | [`reports/phase-2.md`](reports/phase-2.md) |
| 3: canvas and layout | Done on `claude/phase-3-canvas` (not yet merged into the main work branch): Grid view switch, editing inside groups, measurement, frames, constraints, auto layout, vector networks, editable booleans, blur and noise, Display P3 | [`reports/phase-3.md`](reports/phase-3.md), [`decisions/003-view-mode.md`](decisions/003-view-mode.md) |
| 4: design system | Done on `claude/phase-4-design-system`; library layouts became master layouts with placeholders in decision 008 (from `claude/phase-3-canvas`, with `claude/new-session-lm99ab` and `claude/owner-decisions` merged; now the most complete branch): variables with modes and aliases, paint/effect/grid styles, text styles on variables, components with variants, properties and overrides, the theme kit (every built-in theme in Light and Dark), a 34-layout library, Tidy up; a contact-sheet check of 544 slides for overflow, clipping and WCAG AA | [`reports/phase-4.md`](reports/phase-4.md) |
| 5: presenting | Done on `claude/phase-5-presenting` (now the most complete branch): Smart Animate matching layers by stable node id and layer name through auto layout frames and component variants, mapped to PowerPoint's Morph; Rehearse Timings with Pause, Repeat and one undo step; talk length and pace in the presenter view; polls, alignment scales and prototype links behind the Labs flag; a 16.7 ms frame budget for Smart Animate and Morph on a 100-slide deck (2.4 ms and 3.8 ms median at 1×); decision 008 answered its open questions | [`reports/phase-5.md`](reports/phase-5.md), [`decisions/008-phase-4-5-open-questions.md`](decisions/008-phase-4-5-open-questions.md) |
| 6: import/export | Done on `claude/phase-6-import-export` (with decision 008 merged; included in Phase 7's branch): the native `.slidecraft` archive (versioned, migration from the DeckCraft package, spec in [`slidecraft-format.md`](slidecraft-format.md), `file.inspectNative`, `deckcraft-cli inspect`); PDF/X-4 and PDF/A-2b (veraPDF passes PDF/A-2b on every sample and all 14 corpus decks); `.fig` frames and IDML pages imported as slides (`deckcraft-import`, `file.importDesign`); budgets: save/open a 100-slide archive 8 / 18.5 ms, PDF/X-4 export 3.6 s | [`reports/phase-6.md`](reports/phase-6.md) |
| 7: comments, plugins, AI hooks | Done on `claude/phase-7-extensibility` (now the most complete branch): comments pinned to slides and layers (pins follow their layer; threads, resolve, reopen; `.pptx` and archive), sandboxed WebAssembly plugins (FigCraft's metered interpreter; fuel, memory and time limits; commands only, one undo step; files only when granted; sample plugin; [`plugins.md`](plugins.md)), the opt-in image-generation hook (a local program the user sets up; [`image-generation.md`](image-generation.md)), `make_deck` through MCP (an outline into a deck on commands only; four command-surface gaps fixed); budgets: 20-slide outline 57 ms, plugin call overhead 0.66 µs | [`reports/phase-7.md`](reports/phase-7.md) |
| Pre-8 gaps | Done from the cloud (2026-12-09); owner steps left | [`reports/pre-phase-8-gaps.md`](reports/pre-phase-8-gaps.md) |
| 8: polish and release | Done on `claude/phase-8-polish-release` except packaging (installer patch held, decision 019): key tips, canvas objects for screen readers, contrast in Light and Dark, keyboard path test, shortcut reference, user guide | [`reports/phase-8.md`](reports/phase-8.md) |

## `.pptx` corpus

- The fourteen decks are CC-BY-4.0 and live in `Offset54/slidecraft-pptx-corpus` at `b94da4b`.
  Decks 11–14 were added on 2026-11-24 for audio, equations, charts, Mac and 2007. Every SHA-256
  matches [`pptx-corpus/manifest.json`](pptx-corpus/manifest.json).
- [`pptx-corpus/fetch.ps1`](pptx-corpus/fetch.ps1) downloads them, with Zenodo as a fallback.
- Results ([`pptx-corpus/baseline.md`](pptx-corpus/baseline.md)): no crash and no hang. 13 of 14
  decks pass (run again on the Phase 5 branch at `dbc68f9` on 2026-11-30, and on the Phase 6 branch with decision 008 on 2026-12-01: same result). Deck 11 lost each narration's play length on save and reopen; fixed on `claude/pre-phase-8-decisions` (2026-12-07): **14 of 14** pass. On the merged branch (2026-12-08): **14 of 14** again, and all 14 pass PDF/A-2b in veraPDF (decision 023).
- Open items, and details, are in [`pptx-corpus/HANDOFF.md`](pptx-corpus/HANDOFF.md).

## Where things are

| What | Where |
|---|---|
| Main branch for the work | `main` since PR #1 merged everything (Phases 0–7, decisions 001–023, the upstream merge) at `6da4ce0`; Phase 8 on `claude/phase-8-polish-release`, draft PR into `main`. The earlier phase branches are all contained in `main` (pre-Phase 8 gaps §6) |
| Key commits | `87d4bbb` Phase 0 · `86be392` upstream v0.19.0 merge · `d16f329` Phase 1 report · `efe1de7` SlideCraft rebrand · `528c9d9` decision 001 corpus update · `15094d8` Phase 4 with owner decisions · `ce95dfe` `14cf576` `5080fde` Phase 5 arcs · `f3f9060` (P6.1–P6.2) `eb58f9d` (P6.3) `c344e99` (P6.4) Phase 6 arcs · `739f863` decision 008 · `618dfa7` its merge into Phase 6 · `1795618` `3b34b96` `995dc07` `2946834` Phase 7 arcs (P7.1–P7.4) |
| Corpus docs branch | `claude/pptx-corpus-manifest` at `e1504e7`, already merged here |
| Brief's first commit | `claude/pensive-gates-mw50t6` at `4e7ddd2`; the same file is in this branch |
| Test decks | `Offset54/slidecraft-pptx-corpus` `main` at `b94da4b` |
| Upstream | `storytold/deckcraft`. The fork's patches are listed in [`fork-patches.md`](fork-patches.md) |

## First steps for a new session

1. Read these, in order:
   - the brief
   - this file
   - [`reports/phase-1.md`](reports/phase-1.md) and [`reports/phase-2.md`](reports/phase-2.md)
   - [`recon.md`](recon.md) §1 and §11
2. Set up the build:
   - Clone `storytold/craft-fonts` next to the repo as `../craft-fonts`.
   - On Linux, install `libasound2-dev` and `mesa-vulkan-drivers`, and add the Rust target
     `wasm32-unknown-unknown` ([`recon.md`](recon.md) §12).
   - Run `CARGO_INCREMENTAL=0 cargo xtask ci`. With incremental builds, `target/` reaches 28 GB.
3. Phase 7 is done (it includes Phase 6 and decision 008). Every open question is decided
   (decisions 010–023). Upstream is merged on the craft-libs fork (023, 2026-12-08). The order from
   here: one PR of the stack into `main` (017), then Phase 8 from `main` once the
   owner says go. Phase 8's first packaging arc is the installer patch, after the owner's checklist
   (019); its polish list includes the Plugins parameter form (009) and the Save-upgrade notice (012).
4. Phase 4's design system: `crates/model/src/{variables,design_styles,component,design_kit}.rs`,
   the engine's design pass `crates/engine/src/design_system.rs`, the library
   `crates/engine/src/library.rs`, commands in `crates/engine/src/cmd/{variables,design_styles,components,library}.rs`.
   `SLIDECRAFT_CONTACT_SHEET=<file.png> cargo test -p deckcraft-engine --test it contact_sheet`
   writes the design-check contact sheet.
5. Phase 5's presenting: Smart Animate `crates/anim/src/smart.rs` (Morph's frame builder in
   `crates/anim/src/morph.rs`), the rehearsal clock and pace `crates/anim/src/rehearse.rs`,
   interactive elements `crates/model/src/interactive.rs`, commands in
   `crates/engine/src/cmd/{presenting,interactive}.rs` and `transition.smartPairs`. Interactive
   commands need `labs.set {interactive: true}` first. `deckcraft-cli bench FILE` now times
   Smart Animate and Morph frames.
6. Phase 6's import and export:
   - the archive: `crates/format/src/archive.rs` (spec [`slidecraft-format.md`](slidecraft-format.md));
   - print PDF: `crates/pdf/src/print.rs`;
   - import: the `deckcraft-import` crate (`crates/import/`, test inputs built in code in
     `fixtures.rs`);
   - commands: `file.inspectNative`, `file.importDesign`, `file.export {standard}`.

   `deckcraft-cli bench FILE` now times the archive and both print standards. To validate
   PDF/A, use veraPDF: it isn't installed, and `software.verapdf.org` is blocked here; fetch
   `org.verapdf.apps:greenfield-apps` from Maven Central (report §3).
7. Phase 7's pieces:
   - comment pins: `crates/engine/src/comments.rs` (the pass after every edit), the commands in
     `crates/engine/src/cmd/review.rs`, `.pptx` `sc:commentPins` in `crates/pptx`;
   - plugins: the sandbox crate `crates/plugin`, the policy `crates/engine/src/plugins.rs`, the
     sample `plugins/examples/stamp`, the API [`plugins.md`](plugins.md);
   - the image hook: `crates/engine/src/imagegen.rs`, [`image-generation.md`](image-generation.md);
     `deckcraft-cli mcp --image-generator PROGRAM`;
   - the deck flow: `crates/mcp/src/deck_flow.rs` (MCP tool `make_deck`; [`mcp.md`](mcp.md)).

   Timing tests (release, ignored): `plugin_timing` (`-p deckcraft-engine --lib`) and
   `make_deck_timing` (`-p deckcraft-mcp --test it`).
8. For corpus work, follow [`pptx-corpus/HANDOFF.md`](pptx-corpus/HANDOFF.md).
