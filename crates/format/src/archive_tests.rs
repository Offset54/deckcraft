use super::*;

use std::path::PathBuf;

fn samples() -> Vec<(String, Vec<u8>)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut out: Vec<(String, Vec<u8>)> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "deckcraft" || e == "slidecraft"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read(&p).unwrap()))
        .collect();
    out.sort();
    assert!(out.len() >= 6, "the Phase 1–6 sample decks: {out:?}", out = out.iter().map(|s| &s.0).collect::<Vec<_>>());
    out
}

/// A ZIP of `members` in order, the first stored (as a `mimetype` must be).
fn zip_of(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = craft_zip::Writer::new();
    for (i, (name, bytes)) in members.iter().enumerate() {
        let c = if i == 0 { craft_zip::Compression::Stored } else { craft_zip::Compression::Deflated };
        z.add(name, bytes, c).unwrap();
    }
    z.finish().unwrap()
}

fn members(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            use std::io::Read;
            let mut f = z.by_index(i).unwrap();
            let mut out = vec![];
            f.read_to_end(&mut out).unwrap();
            (f.name().to_string(), out)
        })
        .collect()
}

fn rebuilt(bytes: &[u8], edit: impl Fn(&str, Vec<u8>) -> Option<Vec<u8>>) -> Vec<u8> {
    let m: Vec<(String, Vec<u8>)> = members(bytes).into_iter().filter_map(|(n, b)| edit(&n, b).map(|b| (n, b))).collect();
    let refs: Vec<(&str, &[u8])> = m.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    zip_of(&refs)
}

#[test]
fn every_sample_deck_round_trips_losslessly() {
    for (name, bytes) in samples() {
        let original = open(&bytes).unwrap().presentation;
        let archive = save_as(&original, "test").unwrap();
        let opened = open(&archive).unwrap();
        assert!(opened.damaged.is_empty(), "{name}: {:?}", opened.damaged);
        assert_eq!(opened.origin, Origin { kind: Kind::Archive, version: FORMAT_VERSION }, "{name}");
        assert!(opened.presentation == original, "{name}: the archive changed the presentation");
        // Saving what was read writes the same bytes: nothing drifts across saves.
        assert_eq!(save_as(&opened.presentation, "test").unwrap(), archive, "{name}: a second save differs");
        // And it is the same deck the DeckCraft package holds.
        assert_eq!(crate::save_as(&opened.presentation, "test").unwrap(), crate::save_as(&original, "test").unwrap(), "{name}");
    }
}

#[test]
fn every_sample_deck_opens_from_the_old_package_through_the_migration() {
    for (name, bytes) in samples().into_iter().filter(|s| s.0.ends_with(".deckcraft")) {
        let opened = open(&bytes).unwrap();
        assert_eq!(opened.origin, Origin { kind: Kind::DeckCraftPackage, version: 0 }, "{name}");
        assert!(opened.origin.migrated());
        assert!(opened.presentation == crate::load(&bytes).unwrap(), "{name}: the migration changed the deck");
        // Migrated, then saved: an archive that opens as the same deck.
        let again = open(&save(&opened.presentation).unwrap()).unwrap();
        assert!(again.presentation == opened.presentation, "{name}");
    }
}

#[test]
fn the_archive_layout_is_the_documented_one() {
    let p = crate::load(&samples()[0].1).unwrap();
    let bytes = save_as(&p, "test").unwrap();
    // The mimetype is the first member, stored, at byte 38.
    assert_eq!(bytes.get(30..38), Some(&b"mimetype"[..]));
    assert_eq!(bytes.get(38..38 + MIMETYPE.len()), Some(MIMETYPE.as_bytes()));
    let names: Vec<String> = members(&bytes).into_iter().map(|m| m.0).collect();
    assert_eq!(&names[..3], ["mimetype", MANIFEST_ENTRY, DOCUMENT_ENTRY]);
    assert!(names[3..].iter().all(|n| n.starts_with("media/") || n.starts_with("chart-parts/")), "{names:?}");
    let m = read_manifest(&bytes).unwrap();
    assert_eq!((m.magic.as_str(), m.format_version, m.min_reader_version), (MAGIC, FORMAT_VERSION, MIN_READER_VERSION));
    assert_eq!(m.extension, deckcraft_model::brand::NATIVE_EXT);
    assert_eq!(m.contents.slides, p.slides.len());
    assert_eq!(m.contents.media, p.media.len());
}

#[test]
fn an_archive_is_never_taken_for_a_deckcraft_package_and_back() {
    let p = crate::load(&samples()[0].1).unwrap();
    let archive = save(&p).unwrap();
    // What a DeckCraft reader does: sniff, then look for its manifest. Both refuse.
    assert!(!craft_deckcraft_format::sniff(&archive));
    assert!(matches!(Package::open_manifest::<Value>(&archive, 1 << 30), Err(FormatError::NotOurs(_))));
    assert!(crate::load(&archive).is_err());
    // A DeckCraft package, of either mimetype, is no archive.
    let package = crate::save(&p).unwrap();
    assert_eq!(kind(&package), Some(Kind::DeckCraftPackage));
    assert!(read_manifest(&package).is_err());
    let legacy = rebuilt(&package, |n, b| Some(if n == "mimetype" { craft_deckcraft_format::LEGACY_MIMETYPE.as_bytes().to_vec() } else { b }));
    assert_eq!(kind(&legacy), Some(Kind::DeckCraftPackage));
    assert_eq!(open(&legacy).unwrap().origin.version, 0);
    assert_eq!(kind(&archive), Some(Kind::Archive));
    assert_eq!(kind(b"PK\x03\x04 not really"), None);
}

#[test]
fn the_manifest_lists_the_features_a_deck_uses() {
    let all = samples();
    let phase5 = &all.iter().find(|s| s.0 == "phase-5.deckcraft").unwrap().1;
    let f = read_manifest(&save(&crate::load(phase5).unwrap()).unwrap()).unwrap().features;
    for want in ["variables", "components", "frames", "autoLayout", "stableNodes", "smartAnimate", "interactive", "prototypeLinks", "talkLength"] {
        assert!(f.iter().any(|x| x == want), "{want} missing from {f:?}");
    }
    // Only names from the documented list, in its order.
    let order: Vec<&str> = FEATURES.iter().map(|f| f.0).filter(|n| f.iter().any(|x| x == n)).collect();
    assert_eq!(f, order);
    // A plain deck lists none.
    assert!(features(&Presentation::default()).is_empty());
}

/// Phase 7: a comment pinned to a layer keeps its layer and anchor through the archive, and the
/// manifest says the deck uses pinned comments. A deck without one stays as it was (no new keys).
#[test]
fn pinned_comments_survive_the_archive() {
    use deckcraft_model::{Comment, ShapeId};
    let mut p = crate::load(&samples()[0].1).unwrap();
    let plain = save(&p).unwrap();
    assert!(!read_manifest(&plain).unwrap().features.iter().any(|f| f == "pinnedComments"));
    let slide = std::sync::Arc::make_mut(&mut p.slides[0]);
    let id = slide.shapes.first().map(|s| s.id).unwrap_or(ShapeId(2));
    slide.comments.push(Comment { text: "Pinned".into(), shape: Some(id), anchor: Some([0.5, 1.0]), x: 1.0, y: 2.0, ..Default::default() });
    slide.comments.push(Comment { text: "Loose".into(), x: 3.0, y: 4.0, ..Default::default() });
    let bytes = save(&p).unwrap();
    assert!(read_manifest(&bytes).unwrap().features.iter().any(|f| f == "pinnedComments"));
    let back = open(&bytes).unwrap().presentation;
    assert_eq!(back.slides[0].comments, p.slides[0].comments);
    assert_eq!(save(&back).unwrap(), bytes, "the same bytes when saved again");
}

#[test]
fn a_newer_archive_opens_when_it_says_this_reader_can_and_is_refused_otherwise() {
    let p = crate::load(&samples()[0].1).unwrap();
    let bytes = save(&p).unwrap();
    let bump = |min: u32| {
        rebuilt(&bytes, |n, b| {
            if n == MANIFEST_ENTRY {
                let mut m: Value = serde_json::from_slice(&b).unwrap();
                m["formatVersion"] = 2.into();
                m["minReaderVersion"] = min.into();
                m["somethingNew"] = serde_json::json!({"x": 1});
                Some(serde_json::to_vec(&m).unwrap())
            } else if n == DOCUMENT_ENTRY {
                let mut d: Value = serde_json::from_slice(&b).unwrap();
                d["presentation"]["aFieldFromTheFuture"] = 7.into();
                Some(serde_json::to_vec(&d).unwrap())
            } else {
                Some(b)
            }
        })
    };
    let readable = open(&bump(1)).unwrap();
    assert!(readable.presentation == p);
    assert_eq!(readable.origin.version, 2);
    let e = open(&bump(2)).unwrap_err().to_string();
    assert!(e.contains("newer"), "{e}");
}

#[test]
fn migrate_refuses_what_it_cannot_bring_up() {
    let mut v = serde_json::json!({"format": "deckcraft", "version": 1, "generator": "x", "presentation": {}});
    migrate(&mut v, 0).unwrap();
    assert_eq!(v["format"], DOCUMENT_FORMAT);
    assert_eq!(v["migratedFrom"]["packageVersion"], 1);
    let mut no_deck = serde_json::json!({"format": "deckcraft", "version": 1});
    assert!(migrate(&mut no_deck, 0).is_err());
    assert!(migrate(&mut serde_json::json!([1, 2]), 0).is_err());
    // Already current: nothing to do.
    let mut cur = serde_json::json!({"format": DOCUMENT_FORMAT});
    migrate(&mut cur, FORMAT_VERSION).unwrap();
    assert_eq!(cur, serde_json::json!({"format": DOCUMENT_FORMAT}));
}

#[test]
fn damaged_archives_are_refused_not_misread() {
    let p = crate::load(&samples()[0].1).unwrap();
    let bytes = save(&p).unwrap();
    let mime = MIMETYPE.as_bytes();
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("no manifest", rebuilt(&bytes, |n, b| (n != MANIFEST_ENTRY).then_some(b))),
        ("no document", rebuilt(&bytes, |n, b| (n != DOCUMENT_ENTRY).then_some(b))),
        ("manifest not json", rebuilt(&bytes, |n, b| Some(if n == MANIFEST_ENTRY { b"{".to_vec() } else { b }))),
        ("document not json", rebuilt(&bytes, |n, b| Some(if n == DOCUMENT_ENTRY { b"[[[".to_vec() } else { b }))),
        (
            "wrong magic",
            rebuilt(&bytes, |n, b| {
                Some(if n == MANIFEST_ENTRY { String::from_utf8(b).unwrap().replace(MAGIC, "DeckCraft").into_bytes() } else { b })
            }),
        ),
        (
            "document elsewhere",
            rebuilt(&bytes, |n, b| {
                Some(if n == MANIFEST_ENTRY { String::from_utf8(b).unwrap().replace(DOCUMENT_ENTRY, "../../etc/passwd").into_bytes() } else { b })
            }),
        ),
        (
            "document of another format",
            rebuilt(&bytes, |n, b| {
                Some(if n == DOCUMENT_ENTRY { String::from_utf8(b).unwrap().replacen(DOCUMENT_FORMAT, "deckcraft", 1).into_bytes() } else { b })
            }),
        ),
        ("huge manifest", rebuilt(&bytes, |n, b| Some(if n == MANIFEST_ENTRY { vec![b' '; (MAX_MANIFEST + 1) as usize] } else { b }))),
        ("only a mimetype", zip_of(&[("mimetype", mime)])),
        ("truncated", bytes[..bytes.len() / 2].to_vec()),
        ("empty", vec![]),
    ];
    for (what, b) in cases {
        assert!(open(&b).is_err(), "{what} opened");
    }
}

#[test]
fn nan_in_a_document_opens_as_the_package_reader_would() {
    // serde_json writes NaN as `null`; the reader takes it as 0 and `repair` brings it in range.
    let p = crate::load(&samples()[0].1).unwrap();
    let bytes = rebuilt(&save(&p).unwrap(), |n, b| {
        Some(if n == DOCUMENT_ENTRY {
            let mut d: Value = serde_json::from_slice(&b).unwrap();
            d["presentation"]["slideSize"]["width"] = Value::Null;
            serde_json::to_vec(&d).unwrap()
        } else {
            b
        })
    });
    let opened = open(&bytes).unwrap();
    assert!(opened.presentation.slide_size.width > 0.0);
}
