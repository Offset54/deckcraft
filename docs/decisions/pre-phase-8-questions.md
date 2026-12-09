# Open questions before Phase 8

> **Prepared:** 2026-12-07 on `claude/pre-phase-8-decisions` (from `claude/phase-7-extensibility`
> at `4b32203`) · **Status:** **all answered 2026-12-07** ("go with all as recommended"):
> decisions [010](010-native-extension-stays-slidecraft.md)–[022](022-view-mode-confirmed.md), mapped below. 009 had already closed items 1–5

Phase 8 is polish and release: accessibility, native builds and installers, and docs (the brief,
§4). This page lists every question still open, sorts each one, and gives a recommendation.

- **A:** solvable by work. Done on this branch, with a test.
- **B:** settled by evidence. The evidence is given, with a firm recommendation.
- **C:** truly the owner's call.

## Answers (2026-12-07)

Every item took the recommendation in bold below.

| Item | Decision | Applied |
|---|---|---|
| 6 | [010](010-native-extension-stays-slidecraft.md): keep `.slidecraft` | nothing to change |
| 7 | [011](011-deckcraft-extension-stays-deckcraft-package.md): `.deckcraft` stays DeckCraft's | decision 001 corrected |
| 8 | [012](012-old-packages-upgraded-on-save.md): upgrade on Save, tell the user once | the notice is Phase 8 polish |
| 9 | [013](013-fogra39-output-intent.md): FOGRA39 | `NOTICE` line added |
| 10 | [014](014-pdfa-cff-text-layer.md): keep the PDF/A guard | nothing to change |
| 11 | [015](015-mimetype-vendor-tree.md): keep `vnd.offset54`, desktops use it | with the installer patch |
| 12 | [016](016-shared-crates.md): craft-libs | nothing to change |
| 13 | [017](017-branches-and-merging.md): one PR after the upstream merge | after 2026-12-14 |
| 14 | [018](018-updater-off.md): updater off | **applied**, with a test |
| 14b | [019](019-installer-patch-timing.md): test, then apply in Phase 8 | patch still held |
| 15 | [020](020-craft-libs-fork-on-2026-12-14.md): fork on 12-14 unless #4410 merged | by the scheduled check |
| 17 | [021](021-owner-run-checks.md): the owner runs them | not run yet |
| 19 | [022](022-view-mode-confirmed.md): view mode stays window state | decision 003 confirmed |
| 18 | no decision: Phase 8's docs arc | — |

## The questions as asked

Reply with one line per item, for example `6: a`. **"all as recommended"** answers every item
with the option in bold. Items marked ⛔ block Phase 8.

| # | Question | Reply with |
|---|---|---|
| 6 ⛔ | `.slidecraft` extension | **a** keep · b new extension (name it, e.g. `.scdeck`) · c ask upstream first |
| 7 ⛔ | `.deckcraft` stays DeckCraft's package | **yes** · no (it becomes the archive too) |
| 8 | Old `.slidecraft` packages upgraded on Save | **a** upgrade, and tell the user once · b upgrade silently, as today · c keep the old container until the user chooses |
| 9 | FOGRA39 (CC0, craft-cms) as the PDF/X-4 output intent | **yes**, plus a Fogra line in `NOTICE` · no (name a condition) |
| 10 | PDF/A: CFF fallback text not at 1000 units per em stays out of the text layer | **keep** · fix in craft-pdf (krilla) |
| 11 ⛔ | Mimetype vendor tree | **keep `vnd.offset54`**, and use it for desktop file types too · rename to `vnd.slidecraft.*` · register with IANA |
| 12 | Shared crates from `craft-libs` | **yes** (confirms what Phases 2–7 did) · no |
| 13 ⛔ | Branches and merging | **a** one PR of the stack into `main` after the 12-14 upstream merge · b PR now · c keep stacking until the release |
| 14 ⛔ | Update channel | **a** updater off until SlideCraft publishes releases · b `Offset54/deckcraft` releases |
| 14b ⛔ | Installer patch (decision 007) | **test, then apply in Phase 8** · apply now, untested · keep holding |
| 15 | craft-libs on 2026-12-14 | **fork** (PR #4410 has no review) · wait N more days |
| 17 | Checks only you can run | **ok, I'll run them** (list in row 17) · skip |
| 19 | View mode (decision 003) | **keep** as window state · save it in the deck |

Nothing to answer for 1–5 (decision 009), 16 (fixed here) or 18 (Phase 8 docs work).

## Summary

| Group | Items |
|---|---|
| A: fixed on this branch | 16 (deck 11's narration length) |
| B: settled by evidence | 7, 9, 10, 11, 12, 18 |
| C: owner's call | 6, 8, 13, 14, 15, 17, 19 |
| Already decided | 1–5 (decision 009, 2026-12-03); the `slide.fromLibrary` selection bug (Phase 6 §6) was fixed in P7.4 (`2946834`, test `library_tests.rs:282`) |
| **Block Phase 8** | **6, 7, 11, 13, 14** |

## The questions

| # | Question | Group | Blocks Phase 8 | Recommendation | Evidence |
|---|---|---|---|---|---|
| 1 | Who may set up the image generator | decided | no | Only the person (decision 009) | [009](009-phase-7-open-questions.md) |
| 2 | Plugin file access granularity | decided | no | One switch per plugin (009) | [009](009-phase-7-open-questions.md) |
| 3 | Plugins menu parameter form | decided | no, but it is **on the Phase 8 list** | Phase 8 polish (009) | [009](009-phase-7-open-questions.md) |
| 4 | `make_deck` layout choice | decided | no | By rule (009) | [009](009-phase-7-open-questions.md) |
| 5 | PowerPoint's own comment anchors | decided | no | Not written (009) | [009](009-phase-7-open-questions.md) |
| 6 | `.slidecraft` name clash | C | **yes**: installers register the extension, and the user guide and file-format spec name it | **(a) keep `.slidecraft`.** The clash is narrower than Phase 6 §5 says (§6 below) | §6 below |
| 7 | `.deckcraft` stays the DeckCraft package | B | **yes**: file associations | **Keep.** Upstream owns that extension for its own package, so writing the archive under it would make DeckCraft refuse files carrying its own extension. Correct decision 001's row on "yes" | craft-libs `crates/deckcraft-format/src/lib.rs:24,27` (`MIMETYPE = application/vnd.storyteller.deckcraft+zip`, `EXTENSION = "deckcraft"`); upstream `packaging/linux/ai.storyteller.deckcraft.mime.xml:3–6` registers `*.deckcraft` |
| 8 | Old `.slidecraft` packages upgraded on Save | C | no | **(a)** Upgrade, as the brief's "older versions read through a migration" implies, and tell the user once that DeckCraft can't open the file any more (Export ▸ Change File Type ▸ DeckCraft still writes one it can). The notice is Phase 8 UI polish | Upstream does the opposite for files it can't write: its Save never writes them in place (upstream `crates/ui-egui/src/app/files.rs:485,836`). SlideCraft *can* write the archive, so upgrading in place is consistent; only the warning is missing |
| 9 | FOGRA39 output intent | B | no | **Yes.** On "yes", add one line to `NOTICE`: the profile is fitted to Fogra's FOGRA39 data, and "FOGRA39" names the printing condition, not a Fogra certification or endorsement | craft-libs `ATTRIBUTION.md:13`: `craft-coated-fogra39.icc`, generated by `crates/cms/tests/fogra39.rs`, **CC0-1.0**. `ATTRIBUTION.md:19` gives Fogra's terms for its data: free use, with no implied endorsement. SlideCraft ships only the generated profile (our `ATTRIBUTION.md:114–120`). Our `NOTICE` doesn't mention Fogra yet |
| 10 | PDF/A text layer and CFF fonts not at 1000 upem | B | no | **Keep the exclusion.** No conversion path exists to switch on. The affected text is fallback glyphs (GNU Unifont, 64 upem), which stay visible as artwork; only search and copy of those glyphs is lost. A real fix belongs in krilla's CID font writer, and is worth an upstream issue later | craft-libs `main` `16b04b3` (2026-12-07): `vendor/krilla/src/text/cid.rs:145,296` scales widths to 1000 units, and nothing rewrites a CFF `FontMatrix` (`git grep FontMatrix` finds only Type 3 fonts in `crates/pdf/src/write/raster.rs:383`). Our guard: `crates/pdf/src/print.rs:83–87`; Phase 6 report §3 (5 of 14 decks failed ISO 19005-2 §6.2.11.5 before it) |
| 11 | Mimetype `application/vnd.offset54.slidecraft-archive+zip` | B | **yes**: desktop MIME files | **Keep `vnd.offset54`.** When the installer patch is applied, register *this* type on Linux and Windows instead of the patch's `application/x-slidecraft`, so the file's own type and the desktop type agree, as ODF's do. Registering with IANA is optional and can wait | [RFC 6838 §3.2](https://www.rfc-editor.org/rfc/rfc6838#section-3.2): the vendor tree takes either a well-known product name or "the producer's name … followed by a media type or product designation". `offset54` is the producer form. A `vnd.slidecraft` product form would sit next to upstream's own legacy `application/vnd.storyteller.slidecraft+zip` (craft-libs `deckcraft-format/src/lib.rs:26`). Upstream uses the same unregistered `vnd.<producer>` practice (`vnd.storyteller.deckcraft+zip`). [RFC 6648](https://www.rfc-editor.org/rfc/rfc6648) deprecates `x-` names, and the patch uses one (`docs/packaging/slidecraft-installer-identity.patch:439,662`). Our constant: `crates/format/src/archive.rs:40` |
| 12 | Shared crates | B | no | **Yes, use craft-libs**, which ratifies what was done. `AGENTS.md` ("Shared libraries") already requires reusing craft-libs before adding format or codec code | SlideCraft pins 23 craft-libs crates (`Cargo.toml:15–143`), Phase 2–7 additions included: craft-text, craft-pdf, krilla, craft-cms, craft-fig, craft-figma-rest, craft-idml, craft-color, craft-color-transform |
| 13 | Branches and merging | C | **yes for release builds**: `release.yml` builds from the `release` branch and runs a nightly dry run on `main` (`.github/workflows/release.yml:3–9`), and `main` is still upstream at `ef9ac9ac` (2026-11-13) | **(a)** After the 2026-12-14 upstream merge (item 15), open **one** PR of the whole stack (Phase 7 contains every earlier phase) into `main`, then branch Phase 8 from `main`. Merging before the upstream merge would make the craft-libs move land on `main` as a second large change. House rule 8: `main` changes only through a PR | `git ls-remote`: 14 branches, each phase stacked on the last; HANDOFF "Where things are" |
| 14 | Update channel | C | **yes**: native builds ship the updater | **(a) Turn the updater off.** Today every SlideCraft desktop build without `CRAFT_CUSTOM_BUILD` checks **`storytold/deckcraft`** releases at start-up and offers them as updates. Installing one would replace SlideCraft with upstream DeckCraft. This affects the stacked branches already, not only builds with the patch. The fix is one line in `updates_ui::enable`, and can come before Phase 8 | `crates/ui-egui/src/lib.rs:12–16` (`..craft_update::suite::DECKCRAFT`); craft-update `suite.rs:22` (`repo: "storytold/deckcraft"`); `apps/deckcraft/src/main.rs:302` calls `enable_update_checks()`; `crates/ui-egui/src/dialogs/updates_ui.rs:45–47` turns it on unless `CRAFT_CUSTOM_BUILD` is set. Option (b) only makes sense once `Offset54/deckcraft` publishes signed release assets under craft-update's naming, which is a publishing decision |
| 14b | Installer patch (decision 007) | C | **yes**: Phase 8's native builds need the identity | **Test, then apply in Phase 8.** Run 007's checklist on your machines, then apply the patch as Phase 8's first packaging arc with the macOS `.app`/DMG rename and item 11's MIME type | [007](007-installer-identity.md). The patch is still held, and nothing here applied it |
| 15 | craft-libs slots (decision 004), due 2026-12-14 | C | **yes, for the release**: Phase 8 should ship on the upstream base, not before it | **Fork on 12-14**, as the §0 rule's "PR open" branch allows: the PR has had no review in 7 days. Hand the scheduled 12-14 check the two changes to its plan below | Update since 11-30 below |
| 16 | Corpus item 7: deck 11 loses narration length | **A, fixed** | no | Done: the writer now writes the clip length on the media command's behaviour | §16 below |
| 17 | Checks the cloud can't run | C (owner's hands) | no, but 60 fps is a Phase 8 acceptance check | You run: (1) the corpus fixes in PowerPoint, Windows or Mac: deck 01's chained builds, fill-less theme lines, and now deck 11's narration lengths; (2) `docs/pptx-corpus/fetch.ps1` once on Windows; (3) canvas pan and zoom at 60 fps on a mid-range laptop (brief §5), recorded in the Phase 8 report | `docs/pptx-corpus/HANDOFF.md` items 2 and 4; brief §5 |
| 18 | `ROADMAP.md` and the parity docs not updated since Phase 1 | B | no | **Do it in Phase 8's docs arc.** `AGENTS.md` §7 requires it, and the brief's Phase 8 docs item covers it. No decision needed | Phase 6 report §5.7; Phase 7 report §5.6 |
| 19 | View mode (decision 003, Phase 3 §5.2): window state or saved in the deck | C | no | **Keep** as window state. The owner may still overturn it | [003](003-view-mode.md) |

## Details

### §6 The `.slidecraft` clash, checked in upstream's code

Upstream DeckCraft `main` `e4647a5` (2026-12-06) and craft-libs `main` `16b04b3`:

- **DeckCraft never registers `.slidecraft` with the OS.** Its Linux MIME file lists only
  `*.deckcraft` (`packaging/linux/ai.storyteller.deckcraft.mime.xml:3–6`). Double-clicking a
  SlideCraft file never opens DeckCraft. Phase 6 §5 assumed it would.
- **DeckCraft's Open dialog accepts the name** (`crates/ui-egui/src/app/files.rs:103–105`). It
  then sniffs the content: the legacy type it accepts is
  `application/vnd.storyteller.slidecraft+zip` (craft-libs `deckcraft-format/src/lib.rs:26`).
  SlideCraft's archive carries `application/vnd.offset54.slidecraft-archive+zip`, so DeckCraft
  refuses it ("not a DeckCraft file") and misreads nothing.
- **SlideCraft opens DeckCraft's legacy `.slidecraft` files** by content, through the migration.
- **Both sides decide by content, not by name.** So option (b) changes only the extension: one
  constant, `crates/model/src/brand.rs:37`. Old files still open, and the old name has to stay
  in `NATIVE_EXTS`. Option (c) would ask upstream to give up a compatibility path its users rely
  on, for a refusal SlideCraft users barely see.

Cost of (a): none. Cost of (b): one constant, the tests that name the extension, the installer
patch's MIME entries, and the docs. It is reversible until the first public release. **Answer
before Phase 8**, because installers and the file-format spec freeze the name.

### §15 craft-libs since 2026-11-30

Read-only checks on 2026-12-07. Nothing was posted anywhere.

- **Posted 2026-11-30 by Offset54:** issue
  [#4408](https://github.com/storytold/craft-libs/issues/4408) (claimed: "Working on this."), PR
  [#4410](https://github.com/storytold/craft-libs/pull/4410) (ready for review, five commits, head
  `1437679`, last pushed 2026-11-30), and follow-up issue
  [#4533](https://github.com/storytold/craft-libs/issues/4533) (namespace budget; #4410 says it
  fixes it).
- **No maintainer has replied** on any of the three. No labels, assignees or reviews. Only the
  CodeRabbit bot reviewed #4410, and its findings were answered in later commits. **CI on #4410
  has not run**: the workflows wait for a maintainer to approve a first-time contributor.
- **craft-libs `main` (`16b04b3`) still has no slots**: the §0 `git grep raw_ext` finds nothing.
- **Upstream DeckCraft moved its pin again:** `main` `e4647a5` pins 20 crates at **`82ae596`**
  (2026-11-30), not `8fa4db6`. The set changed too: `craft`, `craft-i18n`, `craft-mcp-server`,
  `craft-nightly`, `craft-pdf` and `krilla` are pinned there now.

**What the 12-14 scheduled check should take into account** (this page doesn't duplicate that
check):
1. `slidecraft/ext-slots` on `Offset54/craft-libs` sits on `8fa4db6`. Rebase it onto upstream's
   pin on the day (`82ae596` today).
2. "Every craft-libs crate on the fork" has to include the **8 crates SlideCraft pins that upstream
   DeckCraft doesn't**: craft-zip, craft-color, craft-color-transform, craft-text, craft-cms,
   craft-fig, craft-figma-rest, craft-idml, plus craft-web-api and craft-web-host in
   `apps/deckcraft-web`. Today they sit on four different revs (`249a41b`, `254e9a4`, `63196e6`,
   `fd5e2fe`). Moving craft-pdf and krilla from `63196e6` to the new rev touches Phase 6's
   PDF/X-4 and PDF/A paths, so run veraPDF again after the move.
3. With no review after 14 days, the rule's "PR open" branch is your choice. The recommendation
   is to fork: keep #4410 open, and drop the fork once it merges (fork plan §5).

**For you to post (optional):** a short, polite ping on #4410 asking a maintainer to approve the
CI run. Nothing else is owed.

### §16 Corpus item 7, fixed

- **Cause:** `crates/pptx/src/write/timing.rs` wrote every media command (`p:cmd`
  `playFrom(0.0)`) with a 1 ms behaviour duration. The reader takes a Play effect's length from
  the longest `p:cTn dur` above 1 ms (`read/timing.rs`, `max_dur`). So the 16–45 s narration
  lengths came back as 0.
- **Fix:** the behaviour gets the effect's duration, clamped as other effects' are. Pause, Stop,
  and Play with no known length still write 1 ms, so new in-app media effects write what they did
  before.
- **Test:** `a_play_effect_keeps_its_clip_length_through_a_round_trip`
  (`crates/pptx/tests/it/media_timing.rs`), on a deck built in code. It fails without the fix
  (`left: [("play", 0), …]`).
- **Deck 11** (fetched from the corpus repo at `b94da4b`, SHA-256 checked, kept outside the
  repository): **0 losses**, down from 9. The full 14-deck run is recorded in
  `docs/pptx-corpus/baseline.md`.
- **Not checked:** whether PowerPoint plays the written file for the full clip. That is item 17(1).

## How this was checked

- `CARGO_INCREMENTAL=0 cargo xtask ci` was green before any change (8 of 8 steps), and again with
  the fix: 8 of 8 steps, 2,645 tests passed, 0 failed.
- Upstream code: shallow clones of `storytold/deckcraft` (`e4647a5`) and `storytold/craft-libs`
  (`16b04b3`), over anonymous git.
- GitHub: `gh api search/issues` for the craft-libs queries of the 11-30 check, plus
  `author:Offset54` and `head:pptx-ext-slots`, and the public issue and PR pages (logged out).
- Not done: no comment or post on any outside repository, no change to craft-libs pins, the
  installer patch or CI.
