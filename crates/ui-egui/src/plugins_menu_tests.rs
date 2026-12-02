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
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut SlideApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        SlideApp::new(s, Services::default()),
    );
    h.run_steps(4);
    let undo = h.state().session.active().unwrap().history.undo.len();
    h.get_by_label("Insert").click();
    h.run_steps(2);
    h.get_by_label("Plugins").click();
    h.run_steps(3);
    shot(&mut h, "plugins-menu.png");
    assert!(h.query_by_label("Stamp slides").is_some());
    h.get_by_label("Stamp every slide…").click();
    h.run_steps(4);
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
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 1000.0)).build_ui_state(
        |ui, app: &mut SlideApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        SlideApp::new(Session::with_new(), Services::default()),
    );
    h.run_steps(3);
    h.state_mut().run("app.preferences", json!({})).unwrap();
    h.run_steps(3);
    assert!(h.query_by_label("Image generation").is_some());
    h.get_by_label("Program:").click();
    h.run_steps(1);
    h.get_by_label("Program:").type_text("/usr/local/bin/make-picture");
    h.run_steps(3);
    shot(&mut h, "preferences-image-generation.png");
    let g = h.state().session.prefs.image_generator.clone().expect("set up");
    assert_eq!(g.program, "/usr/local/bin/make-picture");
    assert_eq!(g.timeout_ms, 120_000);
    assert!(h.state_mut().session.execute("picture.generatorInfo", &json!({})).unwrap()["configured"] == true);
}
