//! Phase 6 through the engine's commands: Save writes the SlideCraft archive under `.slidecraft`
//! and the DeckCraft package under `.deckcraft`; an old package opens through the migration and
//! Save upgrades it; `file.inspectNative` reads a manifest; `file.export` writes print-grade PDF.

use std::path::PathBuf;

use deckcraft_engine::Session;
use deckcraft_format::archive::{self, Kind};
use serde_json::{Value, json};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("slidecraft-native-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sample(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples").join(name)
}

fn opened(path: &std::path::Path) -> Session {
    let mut s = Session::new();
    s.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    s
}

#[test]
fn save_picks_the_container_by_extension_and_upgrades_an_old_slidecraft_file() {
    let d = dir("save");
    // A `.slidecraft` saved before Phase 6 is a DeckCraft package.
    let old = d.join("old.slidecraft");
    std::fs::copy(sample("phase-5.deckcraft"), &old).unwrap();
    assert_eq!(archive::kind(&std::fs::read(&old).unwrap()), Some(Kind::DeckCraftPackage));
    let mut s = opened(&old);
    let before = deckcraft_format::save(&s.doc().unwrap().doc).unwrap();
    // It opened as itself (so Save keeps its path), and Save writes the archive over it.
    assert_eq!(s.doc().unwrap().path.as_deref(), old.to_str());
    s.execute("file.save", &json!({})).unwrap();
    let saved = std::fs::read(&old).unwrap();
    assert_eq!(archive::kind(&saved), Some(Kind::Archive));
    let back = opened(&old);
    assert_eq!(deckcraft_format::save(&back.doc().unwrap().doc).unwrap(), before, "the upgrade kept everything");
    // `.deckcraft` stays the DeckCraft package, for DeckCraft.
    let pkg = d.join("for-deckcraft.deckcraft");
    s.execute("file.saveAs", &json!({"path": pkg.to_str().unwrap()})).unwrap();
    assert_eq!(archive::kind(&std::fs::read(&pkg).unwrap()), Some(Kind::DeckCraftPackage));
    assert!(deckcraft_format::load(&std::fs::read(&pkg).unwrap()).is_ok());
    // Save to Data defaults to the archive; the package on request.
    let data =
        |s: &mut Session, p: Value| deckcraft_engine::cmd::base64_decode(s.execute("file.saveBytes", &p).unwrap()["data"].as_str().unwrap()).unwrap();
    assert!(archive::sniff(&data(&mut s, json!({}))));
    assert!(deckcraft_format::sniff(&data(&mut s, json!({"format": "deckcraft"}))));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn inspect_native_reads_the_manifest_without_opening() {
    let d = dir("inspect");
    let mut s = opened(&sample("phase-5.deckcraft"));
    let path = d.join("deck.slidecraft");
    s.execute("file.saveAs", &json!({"path": path.to_str().unwrap()})).unwrap();
    let v = Session::new().execute("file.inspectNative", &json!({"path": path.to_str().unwrap()})).unwrap();
    assert_eq!(v["kind"], "archive");
    assert_eq!(v["formatVersion"], archive::FORMAT_VERSION);
    assert_eq!(v["needsMigration"], false);
    assert_eq!(v["manifest"]["magic"], archive::MAGIC);
    assert_eq!(v["manifest"]["contents"]["slides"], s.doc().unwrap().doc.slides.len());
    assert!(v["manifest"]["features"].as_array().unwrap().iter().any(|f| f == "smartAnimate"));
    let old = Session::new().execute("file.inspectNative", &json!({"path": sample("phase-1.deckcraft").to_str().unwrap()})).unwrap();
    assert_eq!(
        (old["kind"].as_str(), old["formatVersion"].as_u64(), old["needsMigration"].as_bool()),
        (Some("deckcraftPackage"), Some(0), Some(true))
    );
    // Data instead of a path; and refusals for what isn't native.
    let b64 = deckcraft_engine::cmd::base64_encode(&std::fs::read(&path).unwrap());
    assert_eq!(Session::new().execute("file.inspectNative", &json!({"data": b64})).unwrap()["kind"], "archive");
    for bad in [json!({}), json!({"data": "%%%"}), json!({"data": deckcraft_engine::cmd::base64_encode(b"PK\x03\x04nope")})] {
        assert!(Session::new().execute("file.inspectNative", &bad).is_err(), "{bad}");
    }
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn file_export_writes_print_grade_pdf() {
    let d = dir("pdf");
    let mut s = opened(&sample("phase-2.deckcraft"));
    for (standard, marker) in [("pdfx4", "GTS_PDFXVersion"), ("PDF/A-2b", "pdfaid:part")] {
        let out = d.join(format!("{}.pdf", standard.replace('/', "")));
        s.execute("file.export", &json!({"path": out.to_str().unwrap(), "standard": standard, "dpi": 72, "created": 1_796_000_000})).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert!(String::from_utf8_lossy(&bytes).contains(marker), "{standard}");
    }
    let out = d.join("bad.pdf");
    assert!(s.execute("file.export", &json!({"path": out.to_str().unwrap(), "standard": "pdfx1a"})).is_err());
    assert!(s.execute("file.export", &json!({"path": out.to_str().unwrap(), "standard": "pdfx4", "created": "yesterday"})).is_err());
    assert!(!out.exists());
    let _ = std::fs::remove_dir_all(d);
}
