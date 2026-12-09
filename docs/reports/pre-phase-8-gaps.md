# Pre-Phase 8 gaps

> **Date:** 2026-12-09 · **Branch:** `claude/upstream-merge-craft-libs-fork` (draft PR
> [Offset54/deckcraft#1](https://github.com/Offset54/deckcraft/pull/1)) · **Base:** the upstream
> merge (`5a33ed8`, decision 023) · **Status:** every gap that can be closed from the cloud is
> closed; what's left needs the owner (checklist at the end). Phase 8 has not started.

## 1. Gaps

| # | Gap | State | Commit | Left for |
|---|---|---|---|---|
| 1 | GitHub CI on the PR | **Blocked on settings**, not code (§2) | — | Owner: enable the disabled workflows; fix or drop the fork's own Windows build in a CI-only change |
| 2a | SlideCraft logo | **Done, provisional**: an original mark in About, Backstage Home and Backstage About; every icon size packaging needs | `c21a122` | Owner: approve or replace the mark (§4) |
| 2b | Agent help text and agent folder naming the ArtCraft Launcher | **Done**: neutral text; default agent folder `Documents/SlideCraft/Agents` | `c21a122`, `b292643` | — |
| 2c | Other DeckCraft/ArtCraft names a SlideCraft user sees | **Done** for messages; the rest kept on purpose (§5) | `c21a122` | — |
| 3 | SlideCraft commands reachable without the menu bar | **Done**: 13 commands that had only the palette got pane or menu places | `70da129` | — |
| 4 | Installer patch on the merged base | **Done, held**: rebased, macOS rename and the vendor mimetype added, checked as far as Linux allows | `46c9abd` | Owner: decision 007's checklist on real machines |
| 4b | Updater off after the merge | **Confirmed**: `SELF_UPDATE = false` (`crates/ui-egui/src/dialogs/updates_ui.rs:18`) | — | — |
| 5 | Upstream-merge loose ends | **One left open**: SlideCraft's own panes (Variables, Assets, Frame) still use their older colour grid, which has no Eyedropper; the ribbon's colour menus have both, with Recent Colors. Otherwise none beyond gap 3. Corpus, veraPDF, PDF/X-4 and every bench budget re-run and pass (§3) | — | Phase 8 polish (moving the panes onto upstream's shared colour menu) |
| 6 | Phase 7 leftovers (decision 009) | **Nothing open before Phase 8**: the owner put the Plugins parameter form in Phase 8 (009), as the Save-upgrade notice (012) | — | Phase 8 |
| 7 | Docs Phase 8 builds on | **Fixed where wrong**: `mcp.md`, `control-protocol.md`, porting log, fork patches, decision 007 | `b292643`, this commit | — |
| 8 | Stale branches | **Listed** (§6); none deleted | — | Owner |

## 2. GitHub CI on the PR

What ran on the PR head: two workflows only.

| Check | Result | Why |
|---|---|---|
| Lockfile is in sync | **Fails** | `custom-windows.yml` (fork patch 12, the ArtCraft Launcher mirror build) uses seven actions that `.github/workflows/actions.lock` doesn't pin (`actions/checkout@3d3c42e…`, four `storytold/craft-common-actions/actions/*@main`, `step-security/dtolnay-rust-toolchain@8dd6079…`, `step-security/rust-cache@8871c8b…`). A fork problem, not a code problem: upstream has no such workflow. |
| Nightly .app (aarch64, unsigned) | Skipped | Its own guard: not a Nightly run |
| **CI** (`cargo xtask ci` through `storytold/craft-common-actions`' gate) | **Never started** | Disabled in this repository's Actions settings (`disabled_manually`) |
| Packaging lint, House rules, FreeBSD, Nix, Windows ARM64, SonarCloud, Release | Never started | Also `disabled_manually` |

So the required check, `CI`, is a **settings problem**: nothing in the code stops it. Whether it
then passes on GitHub's runners is untested; it may also need the repository's Actions policy to
allow `storytold/craft-common-actions` reusable workflows. Locally it is green (§3).

**Proposal for the Lockfile check** (a workflow change, so not made here; `AGENTS.md` rule 17):
either
- (a) in a CI-only branch, run `gh extension install github/gh-actions-lock --pin v0.4.1 && gh
  actions-lock` and commit the updated `.github/workflows/actions.lock`; or
- (b) drop `custom-windows.yml`: it builds for the ArtCraft Launcher's mirror, which no longer
  applies once the installer identity patch lands (decision 007, "What it breaks"). Recommended
  when the patch is applied; (a) until then.

**Owner's choice, 2026-12-09: (b).** `custom-windows.yml` is deleted, which clears both the
Lockfile failure and the `lint` job's shellcheck findings (SC2129, SC2086), which were in that file
only. CI, Packaging lint and House rules were enabled the same day.

SonarCloud and Release need secrets the fork doesn't have; keep them off.

## 3. Check results

| Check | Result |
|---|---|
| `CARGO_INCREMENTAL=0 cargo xtask ci` | All 8 steps pass (fmt, pdf-deps, clippy, test, doctest, assets, layers, wasm) before each commit; **2,687 tests passed, 0 failed**, 7 ignored (timing tests) |
| Golden pictures | **Unchanged** (no file under `samples/` changed) |
| `.pptx` corpus, 14 decks, `Offset54/slidecraft-pptx-corpus` at `b94da4b` (SHA-256 checked, outside the repo) | **14 of 14**: 0 parts damaged on open, 0 losses after save and reopen (38 s) |
| PDF/A-2b, veraPDF 1.28.2 greenfield (Maven Central) | **Pass** on the seven sample decks, the built-in sample and all 14 corpus decks (22 files); the screen PDF fails, as it should |
| PDF/X-4 structure (`qpdf --check`, `pdfinfo` subtype, PDF 1.6, `GTS_PDFX` intent, no DeviceRGB, no Type 3, a trim box per page) | **22 of 22** pass |
| Fork-patch tests | In `cargo xtask ci` (the `patch_tests` modules), pass |

Bench budgets, release build, 4-vCPU container, `deckcraft-cli bench --runs 9` on a 100-slide deck
built from commands as in Phase 7 (Harbor kit; 33 blocks of a library slide, its Dark duplicate
with Smart Animate, the next library slide with Morph; 51 KiB):

| Step | Phase 7 | Now | Budget |
|---|---|---|---|
| Open | 14.5 ms | 12.3 ms | 1,500 ms ✔ |
| Variable mode switch | 2.1 ms | 1.9 ms | 100 ms ✔ |
| Smart Animate frame, median (slowest) | 1.8 (2.7) ms | 1.6 (1.9) ms | 16.7 ms ✔ |
| Morph frame, median (slowest) | 2.2 (3.1) ms | 2.3 (3.3) ms | 16.7 ms ✔ |
| Save / open `.slidecraft` | 9.3 / 15.2 ms | 7.7 / 12.8 ms | 500 / 1,500 ms ✔ |
| Export PDF/X-4 / PDF/A-2b | 4.24 / 4.05 s | 5.50 / 5.17 s | 10 s ✔ |
| Plugin: empty run; extra cost of a call through a plugin | 0.015 ms; 0.66 µs | 0.015 ms; 0.58 µs | 5 ms; 20 µs ✔ |
| `make_deck`, 20 slides, with previews (slowest) | 56.7 (70.7) ms | 79.5 (192.1) ms | 2 s ✔ |

The PDF exports are ~25% slower than Phase 7's numbers, on a deck of the same shape but not the
same deck, on a shared container; still about half the budget. Worth watching in Phase 8. 60 fps
pan and zoom can't be measured here (no display; decision 021).

The installer patch (gap 4) was checked on a scratch branch with it applied: `git apply --check`;
`every_desktop_offers_the_same_file_types` and the Windows icon test (2 passed); the Flatpak
test (1); the window app id test (1); `cargo xtask assets`; fmt and clippy; `desktop-file-validate`;
`appstreamcli validate --no-net`; `update-mime-database` maps `*.slidecraft` to
`application/vnd.offset54.slidecraft-archive+zip`; `bash -n` on the Linux, FreeBSD and macOS
package scripts; the DMG layout regenerated and compared entry by entry. Not run: any installer
build, WiX, `packaging-lint`.

## 4. Decisions for the owner

1. **The provisional mark.** `assets/app-icon/slidecraft-mark.svg`: an indigo tile with two
   stacked slides, a title bar and a small rising chart in amber. It is an original drawing and
   takes nothing from DeckCraft's or ArtCraft's marks. Approve it, or swap it: replace that one
   SVG and run `packaging/slidecraft-icons.sh` (it writes the 1024 px master, the hicolor sizes,
   `.ico` and `.icns`). About and Backstage read it through `flavor::MARK_SVG`; the app and
   installer icons switch to it when the installer patch is applied.
2. **The DMG window background** (`packaging/macos/dmg/background.svg`) still shows DeckCraft's
   app icon on DeckCraft's orange. It's MIT-licensed upstream art, not a trademark, but a
   SlideCraft DMG would show it. Redraw it for SlideCraft with the installer arc, or keep it.
3. **The Lockfile check**: proposal (a) or (b) in §2.
4. **Agents in the open window.** SlideCraft isn't in any suite launcher's catalog, so its window
   lets agents in only when started with `--control`; plain `deckcraft-cli mcp` otherwise works
   without a window. A SlideCraft-own switch (in Preferences) would be a Phase 8 feature, if
   wanted.

## 5. Old names kept on purpose

| Name | Where | Why |
|---|---|---|
| Built-in theme "DeckCraft" | `crates/model/src/theme.rs`, Photo Album | A theme's name in files people already have (`brand.rs` notes it) |
| "DeckCraft Presentation (*.deckcraft)", `application/x-deckcraft` | Save As, Change File Type, installers | The DeckCraft package's own format name (decisions 011, 015) |
| "based on DeckCraft by the ArtCraft team", About's link to DeckCraft | `brand::BASED_ON`, About | The credit the brand licence allows and the MIT/Apache licences require |
| Launcher catalog id `deckcraft` | `agents::LAUNCHER_APP_ID` | The suite's switch file names apps by catalog id; SlideCraft has none |
| Crate, binary and macro names `deckcraft-*` | everywhere | Code, not branding (decision 001) |
| Nightly strings ("DeckCraft Nightly", `ai.storyteller.deckcraft.nightly*`, `--version` text) | `apps/deckcraft`, `packaging/*nightly*`, `profile_root.rs` | Upstream's Nightly protocol for the ArtCraft Launcher; SlideCraft builds no Nightly. Rename them if it ever does |
| Plist keys `DeckCraftVersion`, `DeckCraftBuildCommit` | `Info.plist.in` | Read by upstream's Nightly tooling; not shown |
| Code comments describing the launcher switch | `agents.rs`, `main.rs` | Accurate history of upstream's design; not user-visible |

## 6. Branches

Fully contained in `claude/upstream-merge-craft-libs-fork` (candidates to delete once the PR
merges; none deleted):

`claude/new-session-lm99ab`, `claude/owner-decisions`, `claude/phase-3-canvas`,
`claude/phase-4-design-system`, `claude/phase-5-presenting`, `claude/phase-6-import-export`,
`claude/phase-7-extensibility`, `claude/pptx-corpus-losses`, `claude/pptx-corpus-manifest`,
`claude/pre-phase-8-decisions`, `claude/sleepy-einstein-ea484b`, and `custom/patches` (the
repository's **default branch**, so change the default to `main` first) and `main` itself.

Also a candidate: `claude/pensive-gates-mw50t6` is one commit ahead, but its only file
(`docs/brief/slidecraft-agent-prompt.md`) is identical in the PR branch.

**Not** candidates:
- `claude/craft-libs-upstream-check`: four docs commits not in the PR (a 2026-11-30 status
  report, the #4410 PR text, newer versions of the fork plan and the extension-slots issue). Merge
  what is still wanted, then delete.
- `review/windows-tests-15094d8`: one commit changing `custom-windows.yml` to run review tests on
  hosted Windows; not in the PR.

Tags `v0.18.2-custom.1`–`.3` stay (they mark the fork's earlier builds).

## 7. Owner-only steps before Phase 8

- [ ] **Enable the PR's CI.** In [Actions](https://github.com/Offset54/deckcraft/actions),
  enable the workflows *CI*, *Packaging lint* and *House rules* (each shows "This workflow was
  disabled manually" → *Enable workflow*), and in *Settings › Actions › General* allow
  `storytold/craft-common-actions` reusable workflows. Then re-run the PR's checks
  ([PR #1](https://github.com/Offset54/deckcraft/pull/1)) and tell the session what fails, if
  anything.
- [ ] **Lockfile check**: choose (a) or (b) in §2; (a) is
  `gh extension install github/gh-actions-lock --pin v0.4.1 && gh actions-lock` on a CI-only branch.
- [ ] **Installer patch on real machines** (decision 007's checklist): on a scratch branch,
  `git am docs/packaging/slidecraft-installer-identity.patch`, then
  - Windows: `packaging/windows/package.ps1 -Arch x64`; install per user and per machine; check
    `Programs\Offset54\SlideCraft`, Start menu, Apps & Features, double-click `.slidecraft` and
    `.deckcraft`, Open with for `.pptx`, a same-version upgrade, `check-install-policy.ps1`, and
    that a DeckCraft install is untouched;
  - macOS: `packaging/macos/package.sh`; check the menu bar and Dock name, Finder's Open With for
    `.slidecraft`, `.deckcraft`, `.pptx`, the DMG window (SlideCraft.app at its place), DeckCraft
    beside it;
  - Linux: `packaging/linux/package.sh` (deb, rpm, AppImage), then the Flatpak; check the menu
    entry, window icon and grouping, double-clicking `.slidecraft`, `appstreamcli validate`.
- [ ] **Approve or replace the provisional mark** (§4.1), and decide the DMG background (§4.2).
- [ ] **craft-libs #4410**: approve its CI run on
  [storytold/craft-libs#4410](https://github.com/storytold/craft-libs/pull/4410) so it can merge;
  then the pins go back to `storytold/craft-libs` ([fork plan §5](../upstream/craft-libs-fork-plan.md)).
- [ ] **Corpus fixes in PowerPoint** (decision 021): open the round-tripped decks named in
  [`pptx-corpus/HANDOFF.md`](../pptx-corpus/HANDOFF.md) in PowerPoint, deck 11's narration
  lengths first.
- [ ] **Run `docs/pptx-corpus/fetch.ps1` once on Windows** (decision 021).
- [ ] **Review and merge PR #1** (decision 017), then mark it ready yourself; the session doesn't.
- [ ] **Delete stale branches** (§6), after changing the default branch from `custom/patches`.
