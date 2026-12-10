# The SlideCraft archive (`.slidecraft`), format version 1

> **Status:** version 1, introduced in Phase 6 (2026-11-30); unchanged through Phase 8, so the
> first public release writes version 1. Extension `.slidecraft` ([decision 010](decisions/010-native-extension-stays-slidecraft.md)),
> mimetype in the `vnd.offset54` tree ([decision 015](decisions/015-mimetype-vendor-tree.md)). Code:
> [`crates/format/src/archive.rs`](../crates/format/src/archive.rs). Tests:
> [`crates/format/src/archive_tests.rs`](../crates/format/src/archive_tests.rs).

The SlideCraft archive is SlideCraft's native document format. It stores everything a deck holds:
- slides, layouts, masters, themes and media;
- Phase 2's typography: paragraph and character styles, threads and wrap;
- Phase 3's frames, auto layout, constraints, vector networks and booleans;
- Phase 4's variables with modes, styles, components, instances and overrides;
- Phase 5's stable layer ids, Smart Animate, polls, scales, prototype links and the talk length;
- Phase 7's comments pinned to layers, with their threads and resolved state.

Plugins and the image-generation hook are app settings, not part of a deck: what a plugin or the
hook made is stored like any other shape or picture.

A headless program can read it without the app: `deckcraft-cli inspect FILE` prints its manifest,
and `deckcraft-cli render FILE --all out/` draws its slides.

## 1. Container

The archive is a ZIP file (APPNOTE 6.3, deflate or stored members, no encryption). Members appear
in this order:

| # | Member | Compression | Content |
|---|---|---|---|
| 1 | `mimetype` | **stored** | The ASCII bytes `application/vnd.offset54.slidecraft-archive+zip`, no newline |
| 2 | `slidecraft/manifest.json` | deflate | The manifest (§2), UTF-8 JSON |
| 3 | `slidecraft/document.json` | deflate | The document (§3), UTF-8 JSON |
| 4… | `media/<id>` | stored if already compressed (JPEG, PNG, video, MP3/MP4 audio, zips), else deflate | The bytes of media item `<id>` (a decimal number) |
| … | `chart-parts/<n>` | as above | Opaque chart payloads (embedded workbooks, chart style and colour parts), numbered from 0 |

**Identifying an archive.** As in OpenDocument and EPUB, the first member is a stored file named
`mimetype`. Its content therefore starts at **byte 38** of the file. A reader checks the ZIP
local header signature (`PK\x03\x04`), compression method 0, the name `mimetype`, and that
content. A tool can do this without unzipping (`craft_zip::stored_mimetype`).

Readers must:
- bound every member they inflate. SlideCraft reads at most 1 MiB of manifest, 256 MiB of
  document, and 4 GiB of media and chart parts together;
- refuse a member that inflates past its declared size;
- ignore members they don't know.

Writers write the members above and nothing else in version 1.

## 2. Manifest

```json
{
  "magic": "SlideCraft archive",
  "formatVersion": 1,
  "minReaderVersion": 1,
  "generator": "SlideCraft 0.19.0",
  "extension": "slidecraft",
  "document": "slidecraft/document.json",
  "contents": { "slides": 8, "masters": 1, "layouts": 11, "media": 0, "chartParts": 0 },
  "features": ["variables", "components", "frames", "autoLayout", "stableNodes", "smartAnimate"]
}
```

| Field | Meaning |
|---|---|
| `magic` | Always `SlideCraft archive`. A second identity check for tools that read only the manifest |
| `formatVersion` | The version the file was written in |
| `minReaderVersion` | The oldest reader version that can open the file. A reader whose version is lower refuses it, saying that a newer SlideCraft made it. A reader whose version is at least this opens it, ignoring fields it doesn't know |
| `generator` | The app and version that wrote the file (information only) |
| `extension` | The extension the writer used (information only; the format doesn't depend on it) |
| `document` | Always `slidecraft/document.json` in version 1. Readers don't follow other values: a manifest can't point a reader at another member |
| `contents` | Counts: slides, masters, layouts (all masters), media items, chart parts |
| `features` | Which of the features below the document uses, in this order. A summary for tools; the document is the truth |

Feature names:

| Name | The document has |
|---|---|
| `variables` | Variable collections with modes, a slide's own modes, or a shape bound to a variable |
| `styles` | Paint, effect or grid styles |
| `components` | Components, instances or a component's main on a slide |
| `frames` | Frames |
| `autoLayout` | Auto layout, constraints or child layout settings |
| `vectorNetworks` | Editable vector networks |
| `booleans` | Editable boolean operations |
| `displayP3` | Display P3 colours |
| `textStyles` | Paragraph and character styles defined or changed by the deck |
| `threadedText` | Text threaded from one box into another |
| `textWrap` | Text wrapping around shapes |
| `stableNodes` | Stable layer ids (Smart Animate matches layers by them) |
| `smartAnimate` | A slide that comes in with Smart Animate |
| `interactive` | Polls and alignment scales, with their votes |
| `prototypeLinks` | Prototype links (a slide link plus the animation that plays) |
| `talkLength` | A talk length for the presenter view's pace |
| `pinnedComments` | Comment pins that follow the layer they are pinned to (Phase 7: `Comment.anchor`, fractions of the layer's box) |

## 3. Document

```json
{ "format": "slidecraft-document", "version": 1, "generator": "SlideCraft 0.20.0", "presentation": { … } }
```

`presentation` is the presentation model, `deckcraft_model::Presentation`, serialized with serde
(camelCase field names). Fields that hold nothing are left out. Each field is documented on its
Rust type. Three rules apply:

- **Media bytes are not in the JSON.** A media item's bytes are member `media/<id>`. A linked item
  saved without its bytes has no member.
- **Chart payloads are not in the JSON.** Each chart part names its member in `nativeEntry`
  (`chart-parts/<n>`).
- **Numbers are finite.** Writers write NaN and infinities as 0. Readers read a `null` where a
  number belongs as 0, and then bring values into range, as for the DeckCraft package.

Readers ignore fields they don't know, so a newer file whose `minReaderVersion` allows it opens
with everything the reader understands.

After reading, SlideCraft repairs what a hand-edited or damaged file could get wrong:
- missing masters or layouts;
- duplicate ids;
- slide and notes sizes out of range;
- numbers out of range.

## 4. Versions and migration

| Version | What | Read by |
|---|---|---|
| 0 | The **DeckCraft package**: `mimetype` `application/vnd.storyteller.deckcraft+zip` (or the legacy `…slidecraft+zip`), `presentation.json` = `{format: "deckcraft", version, generator, presentation}`, `media/<id>`, `chart-parts/<n>`. This is what SlideCraft saved as `.slidecraft` before Phase 6, and what `.deckcraft` files are | Migration |
| 1 | This archive | Directly |

A reader opens version 0 and any older archive through **migration**. The document envelope's
JSON is brought up one version at a time, by steps that depend on the JSON alone, before it is
typed (`archive::migrate`):

- **0 → 1:**
  - The envelope's `format` becomes `slidecraft-document` and its `version` becomes 1.
  - The package's version is kept as `migratedFrom: {format: "deckcraft", packageVersion}`.
  - The presentation model is the same in both versions, so the step changes nothing else.

Saving a migrated deck writes the current version. Opening a version-0 file therefore keeps
everything, and Save upgrades it. (A `.deckcraft` path keeps its format: Save writes the package
again, for DeckCraft.)

A future version *n* adds a step *n−1 → n* and raises `formatVersion`. It raises
`minReaderVersion` only when an older reader would misread the file, rather than merely miss
something.

## 5. Not to be confused with DeckCraft's `.slidecraft`

Upstream DeckCraft was called SlideCraft until 2026-10-06. DeckCraft and `craft-libs`'
`craft-deckcraft-format` still open `.slidecraft` files as DeckCraft's own legacy package
(version 0 above). An archive can't be mistaken for one:

- **Mimetype.** Its `mimetype` is not either DeckCraft package type. DeckCraft's check (`sniff`)
  looks for those strings and says no.
- **No `presentation.json`.** DeckCraft's reader looks for it first and refuses the file as "not
  a DeckCraft file".
- **Order of checks.** SlideCraft checks the mimetype before anything else. A DeckCraft package
  of either mimetype is read as version 0, and an archive is read as an archive.

The test `an_archive_is_never_taken_for_a_deckcraft_package_and_back` checks all three. The owner
kept `.slidecraft` for the archive ([decision 010](decisions/010-native-extension-stays-slidecraft.md)):
DeckCraft never registers `.slidecraft` with the operating system, so double-clicking one opens
SlideCraft once the installers register it. The extension is defined in one place,
`deckcraft_model::brand::NATIVE_EXT`, and the format doesn't depend on it.

**Desktop registration.** The installer identity patch ([decision 007](decisions/007-installer-identity.md),
held until the owner's checks on real machines, [decision 019](decisions/019-installer-patch-timing.md))
registers `.slidecraft` as `application/vnd.offset54.slidecraft-archive+zip`, the archive's own
`mimetype`, on Linux (shared MIME info), Windows (`ContentType`) and macOS (the exported UTI
`io.github.offset54.slidecraft.presentation`, which names that MIME type and both extensions).
Until it is applied, the operating systems don't know the type.

## 6. Writing a reader

Steps for a reader in another language:

1. Check the mimetype at byte 38, or read the `mimetype` member. If it's a DeckCraft package
   type, read `presentation.json` as version 0.
2. Read `slidecraft/manifest.json`. Check `magic`, and that `minReaderVersion` is at most the
   version you implement.
3. Read `slidecraft/document.json`. Apply the migration steps from `formatVersion` up to your
   version, then read `presentation`.
4. Read `media/<id>` for each `presentation.media[].id`, and `chart-parts/<n>` for each chart
   part's `nativeEntry`.

## Revision history

| Date | Change |
|---|---|
| 2026-11-30 | Version 1 (Phase 6) |
| 2026-12-02 | `pinnedComments` in the manifest (Phase 7); the document already held comments |
| 2026-12-09 | Phase 8: no format change; the extension and mimetype decisions recorded (010, 015) |
