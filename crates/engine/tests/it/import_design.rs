//! Phase 6 import through the engine: a Figma `.fig` file and an IDML package open as new
//! presentations (frames or pages as slides), by `file.open`, `file.openBytes` and
//! `file.importDesign`; the copy is untitled, so Save can't write over the design file.

use deckcraft_engine::Session;
use deckcraft_engine::cmd::base64_encode;
use deckcraft_import::fixtures::{sample_fig, sample_idml};
use serde_json::json;

#[test]
fn designs_open_as_untitled_presentations() {
    let dir = std::env::temp_dir().join(format!("slidecraft-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes, slides) in [("deck.fig", sample_fig(), 2), ("deck.idml", sample_idml(), 2)] {
        let path = dir.join(name);
        std::fs::write(&path, &bytes).unwrap();
        let mut s = Session::new();
        let r = s.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        assert_eq!(r["slides"], slides, "{name}");
        assert!(r["importWarnings"].is_array());
        // Not the design file's path: Save asks for a name.
        assert_eq!(s.doc().unwrap().path, None, "{name}");
        assert_eq!(s.execute("file.save", &json!({})).unwrap()["needsPath"], true);
        // It draws.
        let png = s.execute("file.render", &json!({"slide": 0, "scale": 0.25})).unwrap();
        assert!(png["png"].as_str().is_some_and(|p| p.len() > 100));
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn import_design_reports_the_format_and_what_was_approximated() {
    let mut s = Session::new();
    let r = s.execute("file.importDesign", &json!({"data": base64_encode(&sample_fig()), "name": "cards.fig"})).unwrap();
    assert_eq!((r["format"].as_str(), r["slides"].as_u64()), (Some("fig"), Some(2)));
    assert!(r["warnings"].as_array().unwrap().iter().any(|w| w.as_str().is_some_and(|w| w.contains("gradient"))), "{r}");
    let r = s.execute("file.importDesign", &json!({"data": base64_encode(&sample_idml())})).unwrap();
    assert_eq!(r["format"], "idml");
    assert_eq!(s.documents().len(), 2, "each import is a new presentation");
    // Anything else is refused and opens nothing.
    for bad in [json!({}), json!({"data": "%%"}), json!({"data": base64_encode(b"PK\x03\x04 not a design")})] {
        assert!(s.execute("file.importDesign", &bad).is_err(), "{bad}");
    }
    assert_eq!(s.documents().len(), 2);
    // openBytes takes them too.
    let r = s.execute("file.openBytes", &json!({"name": "x.idml", "data": base64_encode(&sample_idml())})).unwrap();
    assert!(r["importWarnings"].is_array());
}

#[test]
fn an_imported_deck_saves_as_an_archive_and_reopens_the_same() {
    let mut s = Session::new();
    s.execute("file.importDesign", &json!({"data": base64_encode(&sample_fig())})).unwrap();
    let doc = s.doc().unwrap().doc.clone();
    let bytes = deckcraft_format::archive::save(&doc).unwrap();
    let back = deckcraft_engine::cmd::file::open_presentation("x.slidecraft", &bytes).unwrap();
    assert_eq!(deckcraft_format::save(&back).unwrap(), deckcraft_format::save(&doc).unwrap());
}
