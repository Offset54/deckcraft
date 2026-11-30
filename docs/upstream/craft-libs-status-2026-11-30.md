# craft-libs extension slots: status on 2026-11-30

> **Read-only check, 2026-11-30.** Nothing was posted, commented, forked or pushed to
> `storytold/craft-libs` or `Offset54/craft-libs`. Context: decision 004
> ([`../decisions/004-upstream-merge-deferred.md`](../decisions/004-upstream-merge-deferred.md)),
> the draft issue ([`craft-pptx-extension-slots.md`](craft-pptx-extension-slots.md)) and the
> fallback ([`craft-libs-fork-plan.md`](craft-libs-fork-plan.md)). The deadline is 2026-12-14,
> 14 days from now.

## Summary

1. **The request has not been posted.** No issue or pull request in `storytold/craft-libs` asks for
   extension slots on paragraph, run, table or shape properties, and nothing has been opened by
   `Offset54`. Nobody has claimed it.
2. **Upstream has not changed.** On craft-libs `main` (`6a4729d`), `ParaProps`, `RunProps` and
   `Table` still have no `raw_ext`. `Shape::raw_ext` is still neither read nor written. The
   fork plan's §0 trigger check finds nothing.
3. **The fork exists but has no patches.** `Offset54/craft-libs` `main` is upstream `249a41b`
   (2026-11-23). It has no `slidecraft/ext-slots` branch and no commits of its own.
4. **Upstream DeckCraft moved its pin.** `storytold/deckcraft` `main` (`03365c2`, 2026-11-29) now
   pins **20** craft-libs crates at `8fa4db6` (2026-11-25), not five at `8048f8e`. This changes
   §1 and §3.2 of the fork plan (see "Fork plan" below).
5. **The draft needs a few corrections** before it's posted. They're listed under "Draft
   fitness". The biggest: "Craft rule 2" isn't how craft-libs numbers its rules, and the
   bounding sentence points at a slot that is never filled.

## 1. Was the request posted?

**No.** These searches of `storytold/craft-libs` ran through the GitHub search API on
2026-11-30, for open and closed issues and pull requests, including comments:

| Query | Issues | Pull requests |
|---|---|---|
| `raw_ext` | 0 | 0 |
| `"extension slots"` | 0 | 0 |
| `cNvPr` | 0 | 1, unrelated (#1058, craft-xlsx drawings) |
| `extLst` | 2, unrelated (#2628 DOCX comment reactions, #2019 xlsx) | 11; the relevant one is #2845 (below) |
| `tblPr` | 1, unrelated (#3939 DOCX) | 7, all craft-docx |
| `author:Offset54` | 0 | 0 |
| `pptx extension`, `extension paragraph run`, `pptx "round trip" paragraph`, `drawingml ppr` | only #778, #115, #91, #94, #792, #2481 (none ask for this) | — |

No issue exists, so there are no URLs, author, date, labels or maintainer replies to report, and
nobody has claimed it.

One loose end: the query `SlideCraft` matches
[#778](https://github.com/storytold/craft-libs/issues/778). The issue body and the comments a
logged-out page shows don't contain the word. #778 has 286 comments, most of them collapsed, so
the match is probably in a collapsed comment. It couldn't be read here without API access to
that repository. The `raw_ext`, `extLst` and `cNvPr` searches cover the same comments and find
nothing in #778, so the mention isn't this request. **Owner:** open #778 logged in, expand the
comments and search for "SlideCraft" to see who mentioned it and why.

### Related upstream items

- [#778](https://github.com/storytold/craft-libs/issues/778): "Tracking: move file format
  handling from the apps into craft-libs". Open, by dylanmtaylor, 2026-11-10, last updated
  2026-11-25, no labels. Its DeckCraft section records the PPTX cutover (Deck #2276, #2278,
  #2283, #2284) and keeps "complete PPTX-family parity" open. It doesn't mention extension lists.
- [#792](https://github.com/storytold/craft-libs/issues/792): "formats: shared PPTX / DrawingML".
  **Closed**, by dylanmtaylor, 2026-11-10, last updated 2026-11-21. Nothing in it asks for the
  slots.
- Two open pull requests change the same functions the patch touches. Their diffs were fetched
  through `refs/pull/N/head`:
  - [#2845](https://github.com/storytold/craft-libs/pull/2845): "pptx/drawingml: write and keep
    SVG pictures". By AlexanderWillner, 2026-11-21, head `9236ad4`. It changes
    `crates/drawingml/src/{read,write,part}.rs` and `crates/pptx/src/{lib,write}.rs`, and adds a
    test binary `crates/pptx/tests/svg_picture.rs`.
  - [#3327](https://github.com/storytold/craft-libs/pull/3327): "craft-drawingml: a run's own
    effect list replaces the inherited one". By ljkx, 2026-11-24, head `7a23b05`. It changes
    `crates/drawingml/src/{text,read,write}.rs`, that is, `RunProps`, `rpr` and its writer.

  Neither one is a duplicate under craft-contrib's `standards/claims.md`, because they change
  different behaviour. Both will probably conflict textually with the slots patch. Whichever
  lands second gets rebased.

## 2. Has upstream changed?

**No.** This compares the pin in decision 004, `8048f8e` (2026-11-20), with craft-libs `main`
`6a4729d` (2026-11-30, 8,795 commits later):

| Check | `8048f8e` | `main` `6a4729d` |
|---|---|---|
| `raw_ext` on `ParaProps`, `RunProps` (`crates/drawingml/src/text.rs`) | none | none |
| `raw_ext` on `Table` (`crates/drawingml/src/table.rs`) | none | none |
| `ppr`/`rpr` in `crates/drawingml/src/{read,write}.rs` keep `a:extLst` | no | no |
| `Shape::raw_ext` (`crates/pptx/src/lib.rs:490`) read in `base` (`crates/pptx/src/read/shapes.rs:139`) | no: only `decorative` is read (line 149) | no |
| `Shape::raw_ext` written by `crates/pptx/src/write/shapes.rs` | no: `p:cNvPr` gets only the decorative extension (lines 142–159) | no |
| `a:tblPr` extensions (read `read/shapes.rs:772`, write `write/shapes.rs:732`) | dropped | dropped |

`git diff 8048f8e 6a4729d` over `crates/pptx/src`, `crates/drawingml/src/text.rs`, `read.rs` and
`write.rs` is empty. Over the two crates as a whole, the changes are chart number formats, a
refactor of `table.rs`'s cell cap (`normalize_within`, with no new fields), `xmlx.rs`, and the move
of `crates/pptx/tests/*.rs` into one binary, `crates/pptx/tests/it/`. The fork plan's trigger,
`git grep -n raw_ext origin/main -- crates/drawingml/src/text.rs crates/drawingml/src/table.rs`,
prints nothing.

The pin upstream DeckCraft uses now, `8fa4db6`, is the same in all of these respects.

## 3. Contribution rules

What `storytold/craft-libs` has, checked at `6a4729d`:

- **No** `CONTRIBUTING`, `CODE_OF_CONDUCT`, issue templates, CLA or DCO, in the repository or in
  the org defaults (`storytold/.github` at `1b4704f`). Nothing anywhere asks for
  `Signed-off-by`.
- **Licence:** `MIT OR Apache-2.0` (workspace `Cargo.toml`, inherited by `craft-pptx` and
  `craft-drawingml`).
- **Pull request template:** `storytold/.github/.github/pull_request_template.md`. Its sections
  are a first line saying what the user gains, then `Fixes #N` or `Part of #N`, **What the user
  saw**, **Cause**, **What changed** (and why this wide), **Test** (name and what it checks),
  and **Verification** (what ran and what did not). It follows craft-contrib
  `standards/pull-requests.md` (craft-contrib `0f2dcc3`).
- **Rules:** `AGENTS.md`, a managed copy of craft-contrib `standards/app-agents.md`. It isn't
  the house-rules text this repository's `AGENTS.md` carries. The rules that apply here:
  - **5–6, claims.** Search first. You "SHOULD claim it in a comment before writing code", per
    `standards/claims.md`. A claim is a comment such as `Working on this.`, or an open pull
    request saying `Fixes #N` or `Part of #N`. A comment-only claim lapses after **24 hours**
    with no sign of progress (a draft pull request, a pushed commit or an update comment). On an
    umbrella issue such as #778 you claim only your part (claims §7).
  - **8.** One issue per pull request, nothing extra.
  - **10.** Apps take craft-libs crates only from storytold, all at **one** `rev` merged on
    craft-libs `main`.
  - **17.** No `.github/workflows/` changes in a feature pull request.
  - **27–30.** Tests guard behaviour and assert relations, not exact values we chose. There is
    one integration binary per crate, `tests/it/main.rs`. Parsers get hostile-input coverage.
  - **33.** Run `cargo fmt --check`, `cargo clippy -p <crate> --all-targets -- -D warnings` and
    `cargo test -p <crate>` for each crate changed, and report only what ran.
  - **Rule 1 of `house-rules-core.md`.** A person is accountable for what an agent opens. In the
    current `house-rules-core.md`, rule 15 says a pull request doesn't say an agent wrote it.

**"Craft rule 2" in the draft.** The content is right but the citation is off. It is rule 2,
"Check, then claim", of craft-contrib's `standards/house-rules-core.md`, as copied into this
repository's `AGENTS.md`. In craft-libs the same thing is `AGENTS.md` rules 5–6 plus
`standards/claims.md`. Two details the draft leaves out:

- The claim goes on **the issue you're fixing**: the new issue once it's posted, not #778.
- A comment-only claim lapses after 24 hours without progress.

So post the issue, and claim it only when a draft pull request can follow within a day.

**What the draft or the patch would break, as written:**

- **Fork plan §3.2 and craft-libs rule 10.** Pointing some craft-libs crates at
  `Offset54/craft-libs` while the rest stay on storytold departs from a SHOULD in both
  repositories' rules. That's allowed in a fork, but the `docs/fork-patches.md` entry has to say
  so and why.
- **Test item 6, "write byte-identically to today".** Rule 28 says assert relations. Write it as
  "a document without extensions writes no new `a:extLst`, and its output doesn't change".
- **Fork plan §2, "one commit plus tests".** That's fine. Upstream, the tests go in
  `crates/pptx/tests/it/<area>.rs`. Don't add a new test binary, which #2845 does.
- **Scope.** Paragraph, run, table and `p:cNvPr` slots are one mechanism in one issue, and rule 8
  allows that. Don't add the corpus branch's writer fixes (decision 004 step 5) to the same pull
  request. They're separate issues and separate pull requests.

## 4. Draft fitness

**Still accurate:** the code facts, the list of ECMA-376 elements that allow `a:extLst`, and the
file and function names. `ppr` is at `drawingml/src/read.rs:447`, `rpr` at `:570`, and their
writers at `write.rs:579` and `:680`. `base` is at `pptx/src/read/shapes.rs:139` and `tblPr` at
`:772`.

There's no issue template, so the free format is fine. These edits were needed before posting.
**All seven have been applied** to [`craft-pptx-extension-slots.md`](craft-pptx-extension-slots.md)
(2026-11-30):

1. **Owner note:** replace "Craft rule 2 asks…" with "craft-libs `AGENTS.md` rules 5–6 and
   craft-contrib `standards/claims.md`: claim the new issue with a comment before writing code.
   A comment-only claim lapses after 24 hours without a draft PR or an update." Update "Searched
   2026-11-23" to "Searched 2026-11-23 and 2026-11-30".
2. **Body, first paragraph:** "`Shape::raw_ext` exists but is never filled from a file" →
   "`Shape::raw_ext` exists but is neither filled from a file nor written". The writer ignores it
   too (`write/shapes.rs:142–159`).
3. **Proposal item 3:** "bounded as the shape-level slot is" is wrong, because the shape-level
   slot is never filled. Write "kept with `Source::keep` / `Part::keep`, as the slide, layout,
   master and presentation slots are (`pptx/src/read.rs:681–702`, `1147`, `1171`, `1212`), so
   the part's namespace budget bounds them". Say whether relationship references drop the one
   `a:ext` (as the presentation slot does) or the whole list (as slides, layouts and masters
   do). Per `a:ext` is the better choice.
4. **Proposal item 5:** add "`p:cNvPr` is written as an empty element when it has no children
   (`write/shapes.rs:142`); with kept extensions it is written open".
5. **Proposal item 6 (tests):** say "in `crates/pptx/tests/it/` and `craft-drawingml`'s unit
   tests", and make the last check relational (see §3). Optionally add the oversized-extension
   case to the crate's hostile-input coverage.
6. **Context paragraph:** add "Related: #792 (closed). Open PRs #2845 and #3327 change the same
   `ppr`/`rpr` code; this doesn't depend on either." Keep #778 as the tracking link, and don't
   claim on #778.
7. **Last paragraph:** the quotation "keep app-specific policy and model mapping in the app" is
   from the app-side house rules. craft-libs' own wording is rule 9: "app-specific policy stays
   in the app". Quote that instead, or drop the quotation.

If a pull request follows, use the org template's headings: what the user gains; `Fixes #N`;
What the user saw (settings an app keeps on a paragraph, run, table or shape vanish after open
and save); Cause; What changed; Test; Verification.

## 5. Fork state (`Offset54/craft-libs`)

All of this was read anonymously over git on 2026-11-30.

- `main` = `249a41b` ("craft-develop: make the sensor clip mask public…", #3178,
  2026-11-23 15:21 UTC). It's an upstream commit: 0 ahead of upstream `main` and 8,596 behind.
  It contains `8048f8e` and is older than `8fa4db6`.
- The fork has 810 branches, all copied from upstream when it was forked. Only three commits on
  them aren't on an upstream branch of the same name, and none of them are SlideCraft's:
  - `c47d95d` and `1980a5f`: dependabot updates on `dependabot/*` branches (2026-11-23).
    Upstream has since replaced them with newer heads (`8d0d29e`, `34e6b34`).
  - `a994987`: a stray upstream branch literally named `HEAD`, which upstream also has.
- There is no `slidecraft/ext-slots` branch, no tags, and no change to `crates/drawingml` or
  `crates/pptx`.

Fork plan §1 is half done: the repository exists. The rest of §1 isn't: the fork isn't in this
environment's GitHub access with push rights (`add_repo` gave read-only anonymous access), and
there's no `slidecraft/ext-slots` branch.

## Fork plan: what changed since 2026-11-23

Upstream DeckCraft `main` `03365c2` now pins these 20 crates at the same craft-libs
`rev` `8fa4db64a9bb943520259ea95331a303ba788f21`: craft-audio, cfb, deckcraft-format,
drawingml, host, keymap, mcp-server, media, metafile, mime, opc, pdf, pptx, rtf, theme, ui,
update, video, window and xml. `craft-nightly` is on `1f6c3a2`. This affects the plan in two
places:

- **§1:** branch `slidecraft/ext-slots` from `8fa4db6`, not `8048f8e`. The PPTX and DrawingML
  sources are the same at both, so the patch itself doesn't change.
- **§3.2:** the "five lines" choice still compiles in principle. `craft-pptx` uses only
  `craft-drawingml`, `craft-opc` and `craft-xml`, and `craft-opc` brings `craft-zip`. But the fork
  would leave 15 storytold crates on `8fa4db6` next to five fork crates. That gives two copies of
  `craft-zip` (one through the fork's `craft-opc`, one through storytold's
  `craft-deckcraft-format`), and probably of `craft-testkit` for tests. That's harmless unless a
  type crosses between them. Check with `cargo tree -d` during the merge.

  The simpler alternative: point all 20 at the fork's branch, which is upstream `8fa4db6` plus
  one commit. That keeps "one rev" (rule 10) and makes the next rebase a single move. The
  trade-off is that 20 lines change instead of 5. **Recommended: all 20.**

## Recommendation for 2026-12-14

The slots can't land upstream in 14 days unless the issue goes up this week. A pull request needs
a claim, review and a merge, and then upstream DeckCraft would still have to move its pin. So:

1. **Post the corrected issue now** (by 2026-12-02), and claim it only when a draft pull request
   can follow within 24 hours.
2. **Plan on the fork for 2026-12-14.** Prepare `slidecraft/ext-slots` from `8fa4db6` with the
   patch in fork plan §2. Then open the same commit, rebased onto craft-libs `main`, as the
   upstream pull request. One patch serves both, which is what §4 of the fork plan already
   intends.
3. On 2026-12-14, use §0's rule:
   - **Slots merged upstream:** merge upstream DeckCraft against storytold.
   - **Pull request open and under review:** the owner chooses between waiting and forking.
   - **Otherwise:** fork.

   With the pull request open by then, the fork becomes a short bridge rather than a long-lived
   divergence.

## Next actions for the owner

1. **Decide whether to post the issue.** Posting is outward-facing, so it's yours to do or to
   approve. If yes, apply the seven edits in §4, post it on `storytold/craft-libs` under your
   account, and add a one-line cross-reference on #778 if you like (not a claim).
2. **Decide who writes the patch and when**, so the 24-hour claim window can be met. A session can
   write it in the fork once step 3 is done.
3. **Give sessions push access to `Offset54/craft-libs`.** Add it to this environment's GitHub
   access for the Claude GitHub App. Then a session can create `slidecraft/ext-slots` from
   `8fa4db6` and commit the patch there. That's a write to a remote you own, but it still needs
   your yes.
4. **Choose 5 or 20 crates on the fork** for fork plan §3.2. The recommendation is 20, and
   either choice gets noted in `docs/fork-patches.md` as a departure from craft-libs rule 10.
5. **Expand #778's collapsed comments** and check the one "SlideCraft" mention (§1).
6. **Re-run this check on 2026-12-14** with the same searches, the §0 `git grep`, and a fetch of
   `refs/pull/*` for any slots pull request.

## How this was checked

- Clones: `storytold/craft-libs` (blobless, `main` `6a4729d`), with `Offset54/craft-libs`
  fetched as a second remote. Shallow clones of `storytold/craft-contrib` (`0f2dcc3`) and
  `storytold/.github` (`1b4704f`). A single-commit fetch of `storytold/deckcraft` `main`
  (`03365c2`).
- Searches: `gh api search/issues`, with the queries listed in §1.
- Open pull request diffs: `git fetch origin refs/pull/{2845,3327}/head`.
- #778's page: a logged-out page fetch. Collapsed comments weren't loaded.
- Not done: reading issue or pull request comments through the API (no API access to that
  repository here), and building or testing anything. Nothing was written to either craft-libs
  repository.

## Update, later on 2026-11-30: owner's go-ahead and what was done

The owner authorized posting, claiming, the patch, the upstream draft pull request, all fork
crates (§3.2 now says every craft-libs crate on upstream's pin), and acting on the 2026-12-14
check without asking. What happened:

- **The "SlideCraft" mention in #778** is in a comment's inventory of DeckCraft:
  "native .deckcraft/.slidecraft schema". It isn't about this fork. **DeckCraft itself was
  called SlideCraft until 2026-10-06** (upstream `ROADMAP.md`: "Renamed SlideCraft to DeckCraft").
  Upstream still opens `.slidecraft` files as legacy DeckCraft packages
  (`crates/ui-egui/src/app/files.rs`, `docs/architecture.md`), and craft-libs'
  `craft-deckcraft-format` recognises them (`legacy_slidecraft_packages_are_recognised`). This
  collides with decision 001 (name SlideCraft, extension `.slidecraft`): upstream DeckCraft
  would take a SlideCraft file for one of its own old files. That is an owner decision; nothing
  was changed. (The link the owner gave, `Offset54/deckcraft#778`, doesn't exist; the issue is
  `storytold/craft-libs#778`.)
- **Posting the issue, claiming it and opening the pull request are blocked here.** This
  session can't write to `storytold/craft-libs`: attaching it for writing was refused ("you need
  push access to storytold/craft-libs"), and its GitHub tools reach only `Offset54/deckcraft` and
  `Offset54/craft-libs`. Those three steps are the owner's, from their own account; the texts are
  ready ([issue](craft-pptx-extension-slots.md), [pull request](craft-pptx-extension-slots-pr.md)).
- **The patch** is on `Offset54/craft-libs`:
  - `slidecraft/ext-slots` (`55c0395`): upstream `8fa4db6` plus one commit, for SlideCraft.
  - `pptx-ext-slots` (`6c55c6f`): the same commit on craft-libs `main` `5190e08`, the head for
    the upstream draft pull request.
  - Checks on both: fmt, clippy `-D warnings`, and the tests of craft-drawingml, craft-pptx,
    craft-docx, craft-xlsx and craft-ppt-binary passed (1,275 on the `main` base, 0 failed). Three
    of the new tests fail with the fix reverted. Commits are authored as `Offset54` with its
    GitHub no-reply address and carry no agent trailer (craft rule 15).
  - Beyond the draft: the creation id extension on `p:cNvPr` (`{FF2B5EF4-…}`) is not kept,
    because copies of a shape would duplicate it; today's behaviour for it is unchanged.
- **The 2026-12-14 check** is scheduled into this session (2026-12-14 19:23 UTC) to run §0 and
  act on it.
