//! The SlideCraft archive: the native document format SlideCraft saves (`.slidecraft`).
//!
//! The full specification is `docs/slidecraft-format.md`. In short, an archive is a ZIP whose
//! members are, in this order:
//!
//! | Member | What |
//! |---|---|
//! | `mimetype` | Stored (not compressed), first: [`MIMETYPE`]. It sits at byte 38 of the file, so the type is readable without unzipping |
//! | `slidecraft/manifest.json` | [`Manifest`]: the magic, the format version, the oldest reader version that can open the file, the generator, what the deck holds and which features it uses |
//! | `slidecraft/document.json` | The presentation model as JSON, in an envelope naming [`DOCUMENT_FORMAT`] and its version |
//! | `media/<id>` | Each embedded picture, video, sound and font, as its bytes |
//! | `chart-parts/<n>` | Opaque chart payloads, as in the DeckCraft package |
//!
//! **Not a DeckCraft package.** Upstream DeckCraft was called SlideCraft until 2026-10-06 and still
//! opens `.slidecraft` files as its own old package (`presentation.json`, mimetype
//! `application/vnd.storyteller.slidecraft+zip`). An archive has neither: its mimetype is
//! different, and it has no `presentation.json`, so a DeckCraft reader refuses it as "not a
//! DeckCraft file" instead of misreading it, and this reader tells the two apart by the
//! mimetype before reading anything else ([`kind`]).
//!
//! **Versions and migration.** [`FORMAT_VERSION`] is the version this build writes. Version 0 is
//! the DeckCraft package: what `.slidecraft` (and `.deckcraft`) files were before the archive.
//! [`open`] reads an archive of any version up to [`FORMAT_VERSION`], and a version-0 package,
//! and brings the document up to date through [`migrate`], one step per version, on the
//! document's JSON before it is typed. A newer archive opens when its `minReaderVersion` is at
//! most [`FORMAT_VERSION`]: unknown fields are ignored. Otherwise it is refused, named as newer.
//!
//! The extension is not part of the format: it is [`deckcraft_model::brand::NATIVE_EXT`], in one
//! place, recorded in the manifest for information only.

use std::collections::BTreeSet;

use craft_deckcraft_format::{Budget, Finite, FormatError, Member, Package, Result, is_compressed, parse_manifest};
use deckcraft_model::Presentation;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The `mimetype` member: the archive's identity. Different from both DeckCraft package types
/// (`…storyteller.deckcraft+zip` and the legacy `…storyteller.slidecraft+zip`).
pub const MIMETYPE: &str = "application/vnd.offset54.slidecraft-archive+zip";
/// The manifest's `magic`: a second check, for tools that read the manifest without the mimetype.
pub const MAGIC: &str = "SlideCraft archive";
/// The archive format version this build writes.
pub const FORMAT_VERSION: u32 = 1;
/// The oldest reader version that can open what this build writes.
pub const MIN_READER_VERSION: u32 = 1;
/// The manifest member.
pub const MANIFEST_ENTRY: &str = "slidecraft/manifest.json";
/// The document member.
pub const DOCUMENT_ENTRY: &str = "slidecraft/document.json";
/// The document envelope's `format`.
pub const DOCUMENT_FORMAT: &str = "slidecraft-document";
/// Largest manifest read (it lists no slides, so it is small).
const MAX_MANIFEST: u64 = 1 << 20;

/// The extension archives are saved with: [`deckcraft_model::brand::NATIVE_EXT`]. Change it there.
pub fn extension() -> &'static str {
    deckcraft_model::brand::NATIVE_EXT
}

/// `slidecraft/manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// Always [`MAGIC`].
    pub magic: String,
    /// The version the file was written in.
    pub format_version: u32,
    /// The oldest reader version that can open it.
    pub min_reader_version: u32,
    /// The app and version that wrote it.
    pub generator: String,
    /// The extension the writer used (information only; see [`extension`]).
    #[serde(default)]
    pub extension: String,
    /// The document member.
    pub document: String,
    /// What the document holds.
    #[serde(default)]
    pub contents: Contents,
    /// Which SlideCraft features the document uses ([`FEATURES`]), so a tool can tell without
    /// reading the document.
    #[serde(default)]
    pub features: Vec<String>,
}

/// Counts of what a document holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Contents {
    pub slides: usize,
    pub masters: usize,
    pub layouts: usize,
    pub media: usize,
    pub chart_parts: usize,
}

/// The feature names a manifest may list, in order, with what each means.
pub const FEATURES: &[(&str, &str)] = &[
    ("variables", "variable collections with modes, and bindings to them"),
    ("styles", "paint, effect and grid styles"),
    ("components", "components with variants, instances and overrides"),
    ("frames", "frames"),
    ("autoLayout", "auto layout and constraints"),
    ("vectorNetworks", "editable vector networks"),
    ("booleans", "editable boolean operations"),
    ("displayP3", "Display P3 colours"),
    ("textStyles", "paragraph and character styles"),
    ("threadedText", "text threaded between boxes"),
    ("textWrap", "text wrap around shapes"),
    ("stableNodes", "stable layer ids that Smart Animate matches by"),
    ("smartAnimate", "Smart Animate transitions"),
    ("interactive", "polls and alignment scales with their votes"),
    ("prototypeLinks", "prototype links between slides"),
    ("talkLength", "a talk length for the presenter view"),
    ("pinnedComments", "comment pins that follow the layer they are pinned to"),
];

/// The [`FEATURES`] `p` uses, in that order.
pub fn features(p: &Presentation) -> Vec<String> {
    let mut on = BTreeSet::new();
    if let Some(d) = &p.design {
        if !d.collections.is_empty() || !d.variables.is_empty() {
            on.insert("variables");
        }
        if !d.styles.is_empty() {
            on.insert("styles");
        }
        if !d.components.is_empty() {
            on.insert("components");
        }
    }
    if !p.text_styles.is_empty() {
        on.insert("textStyles");
    }
    if p.show.target_secs.is_some() {
        on.insert("talkLength");
    }
    let mut shapes = |list: &[deckcraft_model::Shape]| {
        deckcraft_model::walk(list, &mut |sh, _| {
            let checks = [
                (!sh.bindings.is_empty(), "variables"),
                (sh.styles.is_some(), "styles"),
                (sh.instance.is_some() || sh.main_of.is_some(), "components"),
                (sh.frame.is_some(), "frames"),
                (sh.auto_layout.is_some() || sh.constraints.is_some() || sh.layout_child.is_some(), "autoLayout"),
                (sh.vector.is_some(), "vectorNetworks"),
                (sh.boolean.is_some(), "booleans"),
                (sh.p3.is_some(), "displayP3"),
                (sh.thread_next.is_some(), "threadedText"),
                (sh.text_wrap.is_some(), "textWrap"),
                (sh.node.is_some(), "stableNodes"),
                (sh.interactive.is_some(), "interactive"),
                (sh.proto.is_some(), "prototypeLinks"),
            ];
            on.extend(checks.iter().filter(|(yes, _)| *yes).map(|(_, name)| *name));
        });
    };
    for s in &p.slides {
        shapes(&s.shapes);
    }
    for m in &p.masters {
        shapes(&m.shapes);
        for l in &m.layouts {
            shapes(&l.shapes);
        }
    }
    for s in &p.slides {
        if !s.modes.is_empty() {
            on.insert("variables");
        }
        if s.transition.as_ref().is_some_and(|t| t.kind == "smartAnimate") {
            on.insert("smartAnimate");
        }
        if s.comments.iter().any(|c| c.shape.is_some() && c.anchor.is_some()) {
            on.insert("pinnedComments");
        }
    }
    FEATURES.iter().filter(|(name, _)| on.contains(name)).map(|(name, _)| (*name).to_string()).collect()
}

fn contents(p: &Presentation, chart_parts: usize) -> Contents {
    Contents {
        slides: p.slides.len(),
        masters: p.masters.len(),
        layouts: p.masters.iter().map(|m| m.layouts.len()).sum(),
        media: p.media.len(),
        chart_parts,
    }
}

/// The document envelope: `{format, version, generator, presentation}`, the same shape as the
/// DeckCraft package's manifest so the NaN-tolerant reader ([`parse_manifest`]) reads both.
#[derive(Serialize)]
struct Envelope<'a> {
    format: &'a str,
    version: u32,
    generator: &'a str,
    presentation: &'a Presentation,
}

/// Write `p` as an archive.
pub fn save(p: &Presentation) -> Result<Vec<u8>> {
    save_as(p, &format!("{} {}", deckcraft_model::brand::NAME, env!("CARGO_PKG_VERSION")))
}

/// [`save`] naming `generator` in the manifest and the document.
pub fn save_as(p: &Presentation, generator: &str) -> Result<Vec<u8>> {
    use craft_zip::Compression::{Deflated, Stored};
    let w = |e: craft_zip::Error| FormatError::Write(e.to_string());
    let j = |e: serde_json::Error| FormatError::Write(e.to_string());
    crate::with_members(p, |stored, members| {
        let chart_parts = members.iter().filter(|m| craft_deckcraft_format::is_chart_part_entry(m.name)).count();
        let manifest = Manifest {
            magic: MAGIC.into(),
            format_version: FORMAT_VERSION,
            min_reader_version: MIN_READER_VERSION,
            generator: generator.into(),
            extension: extension().into(),
            document: DOCUMENT_ENTRY.into(),
            contents: contents(p, chart_parts),
            features: features(p),
        };
        let envelope = Envelope { format: DOCUMENT_FORMAT, version: FORMAT_VERSION, generator, presentation: stored };
        let mut z = craft_zip::Writer::new();
        z.add("mimetype", MIMETYPE.as_bytes(), Stored).map_err(w)?;
        z.add(MANIFEST_ENTRY, &serde_json::to_vec_pretty(&manifest).map_err(j)?, Deflated).map_err(w)?;
        z.add(DOCUMENT_ENTRY, &serde_json::to_vec(&Finite(&envelope)).map_err(j)?, Deflated).map_err(w)?;
        for Member { name, content_type, bytes } in members {
            z.add(name, bytes, if is_compressed(content_type) { Stored } else { Deflated }).map_err(w)?;
        }
        z.finish().map_err(w)
    })
}

/// What a file is, by its first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A SlideCraft archive.
    Archive,
    /// A DeckCraft package (`.deckcraft`, or a `.slidecraft` file saved before the archive, or by
    /// DeckCraft before its rename): format version 0.
    DeckCraftPackage,
}

/// Which native container `bytes` are, if either.
pub fn kind(bytes: &[u8]) -> Option<Kind> {
    if sniff(bytes) {
        Some(Kind::Archive)
    } else if craft_deckcraft_format::sniff(bytes) {
        Some(Kind::DeckCraftPackage)
    } else {
        None
    }
}

/// Whether `bytes` are a SlideCraft archive: a ZIP whose first member is the stored [`MIMETYPE`].
pub fn sniff(bytes: &[u8]) -> bool {
    craft_zip::stored_mimetype(bytes).is_some_and(|m| m == MIMETYPE.as_bytes())
}

/// Where an opened document came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Origin {
    pub kind: Kind,
    /// The format version it was written in (0 for a DeckCraft package).
    pub version: u32,
}

impl Origin {
    /// Whether opening it brought the document up from an older version.
    pub fn migrated(&self) -> bool {
        self.version < FORMAT_VERSION
    }
}

/// An opened native file.
#[derive(Debug)]
pub struct Opened {
    pub presentation: Presentation,
    /// Members that couldn't be read (see [`crate::load_checked`]).
    pub damaged: Vec<String>,
    pub origin: Origin,
}

/// Read the manifest of an archive without its document: for tools and the CLI.
pub fn read_manifest(bytes: &[u8]) -> Result<Manifest> {
    if !sniff(bytes) {
        return Err(FormatError::NotOurs(format!("no `{MIMETYPE}` mimetype")));
    }
    let mut z = Package::open(bytes)?;
    manifest(&mut z)
}

fn manifest(z: &mut Package<'_>) -> Result<Manifest> {
    if !z.contains(MANIFEST_ENTRY) {
        return Err(FormatError::Damaged(format!("no {MANIFEST_ENTRY}")));
    }
    let json = z.read_max(MANIFEST_ENTRY, MAX_MANIFEST)?;
    let m: Manifest = serde_json::from_slice(&json).map_err(|e| FormatError::Damaged(format!("{MANIFEST_ENTRY}: {e}")))?;
    if m.magic != MAGIC {
        return Err(FormatError::NotOurs(format!("magic `{}`", m.magic.chars().take(64).collect::<String>())));
    }
    if m.min_reader_version > FORMAT_VERSION {
        return Err(FormatError::NotOurs(format!(
            "made by a newer {} (format version {}, needs a reader of version {}; this one reads up to {FORMAT_VERSION})",
            deckcraft_model::brand::NAME,
            m.format_version,
            m.min_reader_version
        )));
    }
    Ok(m)
}

/// Open a native file of any kind and version: an archive, or a DeckCraft package (version 0)
/// brought up to date through [`migrate`].
pub fn open(bytes: &[u8]) -> Result<Opened> {
    open_within(bytes, Budget::default())
}

fn open_within(bytes: &[u8], budget: Budget) -> Result<Opened> {
    match kind(bytes) {
        Some(Kind::Archive) => {
            let mut z = Package::open(bytes)?;
            let m = manifest(&mut z)?;
            // The document member is fixed; a manifest can't point the reader elsewhere.
            if m.document != DOCUMENT_ENTRY || !z.contains(DOCUMENT_ENTRY) {
                return Err(FormatError::Damaged(format!("no {DOCUMENT_ENTRY}")));
            }
            let json = z.read_max(DOCUMENT_ENTRY, budget.manifest)?;
            let version = m.format_version.min(FORMAT_VERSION);
            let presentation = document(&json, version, DOCUMENT_FORMAT)?;
            let (presentation, damaged) = crate::restore_members(presentation, &mut z, budget)?;
            Ok(Opened { presentation, damaged, origin: Origin { kind: Kind::Archive, version: m.format_version } })
        }
        Some(Kind::DeckCraftPackage) => {
            let mut z = Package::open(bytes)?;
            if !z.contains(craft_deckcraft_format::MANIFEST_ENTRY) {
                return Err(FormatError::NotOurs(format!("no {}", craft_deckcraft_format::MANIFEST_ENTRY)));
            }
            let json = z.read_max(craft_deckcraft_format::MANIFEST_ENTRY, budget.manifest)?;
            let presentation = document(&json, 0, craft_deckcraft_format::FORMAT)?;
            let (presentation, damaged) = crate::restore_members(presentation, &mut z, budget)?;
            Ok(Opened { presentation, damaged, origin: Origin { kind: Kind::DeckCraftPackage, version: 0 } })
        }
        None => Err(FormatError::NotOurs(format!("not a {} archive or a DeckCraft package", deckcraft_model::brand::NAME))),
    }
}

/// Type a document member written in `version`, whose envelope names `format`.
fn document(json: &[u8], version: u32, format: &str) -> Result<Presentation> {
    if version == FORMAT_VERSION {
        let m = parse_manifest::<Presentation>(json)?;
        if m.format != DOCUMENT_FORMAT {
            return Err(FormatError::Damaged(format!("{DOCUMENT_ENTRY} is `{}`", m.format.chars().take(64).collect::<String>())));
        }
        return Ok(m.presentation);
    }
    let mut v: Value = serde_json::from_slice(json).map_err(|e| FormatError::Damaged(e.to_string()))?;
    if v.get("format").and_then(Value::as_str) != Some(format) {
        return Err(FormatError::NotOurs(format!("not a `{format}` document")));
    }
    migrate(&mut v, version)?;
    // Typed through the same NaN-tolerant reader as a current document.
    let json = serde_json::to_vec(&v).map_err(|e| FormatError::Damaged(e.to_string()))?;
    Ok(parse_manifest::<Presentation>(&json)?.presentation)
}

/// Bring a document envelope written in format version `from` up to [`FORMAT_VERSION`], one
/// step at a time. Each step is a function of the JSON alone, so an old file never needs old
/// code. Refuses a version it has no step for.
pub fn migrate(doc: &mut Value, from: u32) -> Result<()> {
    for at in from..FORMAT_VERSION {
        match at {
            0 => v0_to_v1(doc)?,
            other => return Err(FormatError::NotOurs(format!("no migration from format version {other}"))),
        }
    }
    Ok(())
}

/// Version 0 (the DeckCraft package's `presentation.json`: `{format: "deckcraft", version,
/// generator, presentation}`) to version 1. The presentation model is the same one, so the step
/// renames the envelope; the package version it had is kept as `migratedFrom` for diagnostics.
fn v0_to_v1(doc: &mut Value) -> Result<()> {
    let Some(obj) = doc.as_object_mut() else { return Err(FormatError::Damaged("the document is not an object".into())) };
    let old = obj.get("version").cloned().unwrap_or(Value::Null);
    obj.insert("format".into(), Value::from(DOCUMENT_FORMAT));
    obj.insert("version".into(), Value::from(1));
    obj.insert("migratedFrom".into(), serde_json::json!({"format": craft_deckcraft_format::FORMAT, "packageVersion": old}));
    if !obj.get("presentation").is_some_and(Value::is_object) {
        return Err(FormatError::Damaged("the document has no presentation".into()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "archive_tests.rs"]
mod tests;
