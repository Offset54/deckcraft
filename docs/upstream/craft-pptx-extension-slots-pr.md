# Pull request for storytold/craft-libs: extension slots

> **For the owner, not part of the pull request.** Open it as a **draft** from
> `Offset54/craft-libs` branch `pptx-ext-slots` (the patch rebased onto craft-libs `main`) into
> `storytold/craft-libs` `main`, after posting the issue in
> [`craft-pptx-extension-slots.md`](craft-pptx-extension-slots.md) and claiming it. Replace `#N`
> with the issue's number. Fill in the Verification line from the CI run once it has one.
> Head: `Offset54:pptx-ext-slots` (`6c55c6f`). The fork's `slidecraft/ext-slots` (`55c0395`) is
> the same change on `8fa4db6`, for SlideCraft.
> Open it at https://github.com/storytold/craft-libs/compare/main...Offset54:craft-libs:pptx-ext-slots?expand=1 (tick "Create draft pull request").
> Headings follow the org template (`storytold/.github`).

---

**Title:** craft-drawingml, craft-pptx: keep unknown `a:extLst` children on paragraph, run, table and shape properties

**Body:**

An app's own settings on a paragraph, run, table or shape survive saving to `.pptx` and opening it again.

Fixes #N.

**What the user saw:** settings an app keeps on a paragraph, run, table, shape or group as an `a:ext` (typography settings, named styles, a table's column formats, linked text boxes) were gone after a `.pptx` open and save. The same settings on slides, layouts, masters and the presentation survived.

**Cause:** `ParaProps`, `RunProps` and `Table` had nowhere to keep extensions. `ppr`, `rpr` and the `a:tblPr` reader ignored `a:extLst`. `Shape::raw_ext` existed but was neither read nor written: `p:cNvPr`'s `a:extLst` was read only for the decorative flag.

**What changed:**
- `raw_ext: Option<String>` on `ParaProps`, `RunProps` (not inherited through list styles) and `Table`.
- `craft_drawingml::read::kept_exts` keeps an element's `a:ext` children with `Source::keep`, as the slide, layout, master and presentation slots already do, so the part's namespace budget applies. It skips an extension without a URI, one holding a relationship id (as the presentation slot does), and the URIs the reader models. It keeps at most 64 extensions and 1 MiB per element (`xmlx::MAX_KEPT_EXTS`, `MAX_KEPT_EXT_BYTES`).
- `ppr` (`a:pPr`, `a:lvlNpPr`, `a:defPPr`), `rpr` (`a:rPr`, `a:defRPr`, `a:endParaRPr`), `a:tblPr` and `p:cNvPr` (`base`, for every shape kind, groups included) use it.
  - `p:cNvPr` skips the decorative extension, which stays in `Shape::decorative`.
  - It also skips the shape creation id (`{FF2B5EF4-FFF2-40B4-BE49-F238E27FC236}`). That id names one object and would be duplicated by every copy of the shape, so it is dropped as it is today.
- The writers re-check the kept text (`write::kept_ext_elements`: well-formed `a:ext` with a URI only) and write it as the element's last child, after the decorative extension on `p:cNvPr`. An element whose only children are kept extensions is written open rather than empty.

This is no wider than the four places the issue names. Documents without such extensions write exactly what they wrote before.

**Test:**
- `crates/pptx/tests/it/extensions.rs`:
  - `each_element_writes_its_kept_extension_inside_itself_as_its_last_child`: paragraph, run, end-of-paragraph run, table, shape and group.
  - `kept_extensions_survive_two_saves`: the slide part is unchanged by a second save, and the model holds each extension.
  - `a_decorative_shape_keeps_its_other_extensions_beside_the_flag`
  - `a_shapes_extension_holding_a_relationship_id_is_dropped_on_read`
  - `a_deck_without_kept_extensions_writes_no_extension_list_in_its_text_or_tables`
- `craft-drawingml` unit tests in `read.rs`:
  - `paragraph_and_run_properties_keep_extensions_they_do_not_model`
  - `an_extension_with_a_relationship_id_or_no_uri_is_not_kept`
  - `kept_extensions_stop_at_the_byte_cap_and_skip_the_uris_the_reader_models`

**Verification:** ran locally on this branch (craft-libs `main` `5190e08` plus this commit), Rust 1.97:
- `cargo fmt --check` and `cargo clippy -p craft-drawingml -p craft-pptx --all-targets -- -D warnings` passed.
- `cargo test -p craft-drawingml -p craft-pptx -p craft-docx -p craft-xlsx -p craft-ppt-binary` passed: 1,275 tests, 0 failed. The last three are the other users of `craft-drawingml`.
- With the reader and writer changes reverted, `each_element_writes_its_kept_extension_inside_itself_as_its_last_child`, `kept_extensions_survive_two_saves` and `a_decorative_shape_keeps_its_other_extensions_beside_the_flag` fail. The relationship-id and no-extension tests guard the filters and pass either way.
- The rest of the workspace and CI have not run yet.

Related: #778 (tracking). Open PRs #2845 and #3327 change the same `ppr`/`rpr` code; this doesn't depend on either.
