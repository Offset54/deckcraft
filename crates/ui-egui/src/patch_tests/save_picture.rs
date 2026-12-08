//! Save as Picture… on an object's right-click menu.

use std::path::PathBuf;
use std::sync::Arc;

use craft::host::{Picked, ScriptedFiles};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::{Services, SlideApp};
use deckcraft_engine::Session;

/// A named red rectangle covering the middle of a blank slide, selected, with `files` answering
/// the window's file picks.
fn harness(files: Arc<ScriptedFiles>) -> Harness<'static, SlideApp> {
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let id = s.execute("shape.insert", &json!({"preset": "rect", "rect": [80.0, 60.0, 800.0, 420.0]})).unwrap()["id"].as_u64().unwrap();
    s.execute("shape.rename", &json!({"id": id, "name": "Sales / Q3: chart?"})).unwrap();
    s.execute("selection.select", &json!({"ids": [id]})).unwrap();
    let builder = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).with_step_dt(1.0 / 60.0);
    let mut h = crate::test_harness::harness_with(s, Services::default(), builder, |platform| platform.host = platform.host.with_files(files));
    h.run_steps(3);
    h
}

/// Right-click the middle of the slide and choose Save as Picture….
fn choose_save_as_picture(h: &mut Harness<'static, SlideApp>) {
    let pos = h.state().slide_rect().unwrap().center();
    h.hover_at(pos);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE });
    }
    h.run_steps(3);
    h.get_by_label("Save as Picture…").click();
    h.run_steps(3);
}

#[test]
fn the_menu_saves_the_object_where_the_dialog_says() {
    let dir = std::env::temp_dir().join(format!("deckcraft-ui-savepic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("out.bmp");
    let files = Arc::new(ScriptedFiles::answering([Picked::Saved { path: path.clone(), file_type: None }]));
    let mut h = harness(files.clone());
    let undo = h.state().session.active().unwrap().history.undo.len();
    choose_save_as_picture(&mut h);
    // The dialog was offered the object's name, made safe for a file system, as a PNG.
    let asked: Vec<_> = files.requests().into_iter().filter_map(|request| request.file_name).collect();
    assert_eq!(asked, ["Sales _ Q3_ chart_.png"]);
    // The name chosen ended in .bmp, so a BMP was written; nothing was added to Undo.
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[..2], b"BM");
    assert_eq!(h.state().session.active().unwrap().history.undo.len(), undo);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cancelling_the_dialog_saves_nothing() {
    let mut h = harness(Arc::new(ScriptedFiles::answering([Picked::Cancelled])));
    let undo = h.state().session.active().unwrap().history.undo.len();
    choose_save_as_picture(&mut h);
    assert!(h.state().session.active().is_some());
    assert_eq!(h.state().session.active().unwrap().history.undo.len(), undo);
}

#[test]
fn in_the_browser_the_picture_is_a_png_saved_under_its_name() {
    let name = PathBuf::from("Sales _ Q3_ chart_.png");
    let files = Arc::new(ScriptedFiles::answering([Picked::Saved { path: name.clone(), file_type: None }]).in_browser().hosted());
    let mut h = harness(files.clone());
    choose_save_as_picture(&mut h);
    let asked: Vec<_> = files.requests().into_iter().filter_map(|request| request.file_name).collect();
    assert_eq!(asked, ["Sales _ Q3_ chart_.png"]);
    let bytes = files.file(&name).expect("the picture was handed to the page");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    // The answer names where the page put it; nothing is written to the disk as well.
    assert!(!name.exists(), "the browser's save wrote a local file too");
}
