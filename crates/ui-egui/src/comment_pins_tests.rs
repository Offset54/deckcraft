//! SlideCraft Phase 7 in the GUI: comment pins on the canvas follow their layer, a click on a pin
//! opens its thread, and the Comments pane's filter hides resolved threads (and their pins).
//! `SLIDECRAFT_UI_SHOTS=<dir>` saves pictures to look at.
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
fn pins_follow_their_layer_open_their_thread_and_follow_the_filter() {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut s = Session::with_new();
    s.prefs.author = "Ada Lovelace".into();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let card =
        s.execute("shape.insert", &json!({"preset": "roundRect", "rect": [120, 140, 320, 180], "text": "Revenue +12%"})).unwrap()["id"].clone();
    s.execute("text.exit", &json!({})).unwrap();
    s.execute("edit.deselect", &json!({})).unwrap();
    s.execute("comment.add", &json!({"text": "Is this year on year?", "id": card})).unwrap();
    s.execute("comment.add", &json!({"text": "Fixed the source note", "x": 600, "y": 380})).unwrap();
    s.execute("comment.resolve", &json!({"index": 1})).unwrap();
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut SlideApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        SlideApp::new(s, Services::default()),
    );
    h.run_steps(5);
    shot(&mut h, "comment-pins.png");
    // The layer moves; its pin goes with it.
    h.state_mut().run("shape.move", json!({"ids": [card], "dx": 300, "dy": 120})).unwrap();
    h.run_steps(3);
    shot(&mut h, "comment-pins-moved.png");
    let c = h.state().session.active().unwrap().doc.slides[1].comments[0].clone();
    assert!((c.x - 740.0).abs() < 1e-6 && (c.y - 260.0).abs() < 1e-6, "the pin sits on the card's top right corner: {c:?}");
    // Clicking the pin opens the Comments pane on its thread.
    let (xf_origin, scale) = (h.state().slide_rect.unwrap().min, h.state().canvas_scale);
    let pin = egui::pos2(xf_origin.x + c.x as f32 * scale + 11.0, xf_origin.y + c.y as f32 * scale - 11.0);
    h.event(egui::Event::PointerMoved(pin));
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: pin, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: pin, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE });
    h.run_steps(4);
    assert_eq!(h.state().ui.pane.as_deref(), Some("comments"));
    assert_eq!(h.state().ui.comment_focus, Some((1, 0)));
    assert!(h.query_by_label("Is this year on year?").is_some());
    assert!(h.query_by_label("Fixed the source note").is_some());
    shot(&mut h, "comment-pane-all.png");
    // Open threads only: the resolved one leaves the pane.
    h.get_by_label("Open").click();
    h.run_steps(4);
    assert_eq!(h.state().ui.comment_filter, "open");
    assert!(h.query_by_label("Fixed the source note").is_none());
    shot(&mut h, "comment-pane-open.png");
    // The click on the pin selected nothing on the slide.
    assert!(h.state().session.active().unwrap().selection.shapes.is_empty());
}
