//! SlideCraft Phase 7 in the GUI: Home ▸ Plugins lists the installed plugins' commands and runs
//! one as a single undo step. `SLIDECRAFT_UI_SHOTS=<dir>` saves pictures to look at.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::{Services, SlideApp};
use deckcraft_engine::Session;

fn shot(h: &mut egui_kittest::Harness<'static, SlideApp>, name: &str) {
    if let (Ok(dir), Ok(img)) = (std::env::var("SLIDECRAFT_UI_SHOTS"), h.render()) {
        let _ = img.save(std::path::Path::new(&dir).join(name));
    }
}

#[test]
fn the_plugins_menu_runs_a_plugin_in_one_undo_step() {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/examples/stamp");
    s.execute("plugin.import", &json!({"path": dir.to_string_lossy()})).unwrap();
    let mut h = crate::test_harness::harness_with(
        s,
        Services::default(),
        egui_kittest::Harness::builder().with_size(egui::vec2(2200.0, 900.0)).with_step_dt(1.0 / 60.0),
        |_| {},
    );
    h.run_steps(4);
    let undo = h.state().session.active().unwrap().history.undo.len();
    h.get_by_label("Insert").click();
    h.run_steps(2);
    let opener = h.get_by_role_and_label(egui::accesskit::Role::Button, "Plugins").rect().center();
    click_at(&mut h, opener);
    shot(&mut h, "plugins-menu.png");
    assert!(h.query_by_label("Stamp slides").is_some());
    let row = h.get_by_label("Stamp every slide…").rect().center();
    click_at(&mut h, row);
    shot(&mut h, "plugins-ran.png");
    let st = h.state().session.active().unwrap();
    assert!(st.doc.slides.iter().all(|sl| sl.shapes.iter().any(|x| x.name == "Stamp")), "every slide has a stamp");
    assert_eq!(st.history.undo.len(), undo + 1, "one undo step");
    assert_eq!(h.state().status.as_ref().map(|s| s.0.as_str()), Some("Stamped every slide"));
}

/// Preferences ▸ Image generation sets the hook's program (no command can), and empty turns it off.
#[test]
fn preferences_set_up_the_image_generator() {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut h = crate::test_harness::harness_with(
        Session::with_new(),
        Services::default(),
        egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 1000.0)).with_step_dt(1.0 / 60.0),
        |_| {},
    );
    h.run_steps(3);
    h.state_mut().run("app.preferences", json!({})).unwrap();
    h.run_steps(3);
    assert!(h.query_all_by_label("Image generation").next().is_some());
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Program:").click();
    h.run_steps(1);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Program:").type_text("/usr/local/bin/make-picture");
    h.run_steps(3);
    shot(&mut h, "preferences-image-generation.png");
    let g = h.state().session.prefs.image_generator.clone().expect("set up");
    assert_eq!(g.program, "/usr/local/bin/make-picture");
    assert_eq!(g.timeout_ms, 120_000);
    assert!(h.state_mut().session.execute("picture.generatorInfo", &json!({})).unwrap()["configured"] == true);
}

fn click_at(h: &mut egui_kittest::Harness<'static, crate::SlideApp>, pos: egui::Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE });
        h.run_steps(2);
    }
    h.run_steps(2);
}
