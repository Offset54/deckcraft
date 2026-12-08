//! Slide Size › Number slides from.

use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{new_app, request};

fn first(h: &egui_kittest::Harness<'_, crate::SlideApp>) -> u32 {
    h.state().session.active().unwrap().doc.first_slide_number
}

fn open_slide_size(h: &mut egui_kittest::Harness<'_, crate::SlideApp>) {
    h.state_mut().open_dialog("slideSize", json!({}));
    h.run_steps(3);
}

#[test]
fn the_slide_size_dialog_sets_the_first_slide_number() {
    let mut h = new_app();
    open_slide_size(&mut h);
    assert!(h.query_all_by_label("Number slides from:").next().is_some());
    let answer = request(&mut h, "ui.dialog.set", json!({"dialog": "top", "field": "first", "value": 0}));
    assert_eq!(answer["ok"], true, "{answer}");
    let answer = request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert_eq!(answer["ok"], true, "{answer}");
    assert!(!crate::dialogs::open_keys(&h.ctx).iter().any(|key| key == "slideSize"), "the dialog closes");
    assert_eq!(first(&h), 0);
    // The size was left alone.
    let size = h.state().session.active().unwrap().doc.slide_size;
    assert_eq!((size.width, size.height), (960.0, 540.0));
}

#[test]
fn a_bad_first_slide_number_changes_nothing() {
    let mut h = new_app();
    open_slide_size(&mut h);
    // Out of range: the field refuses it, and OK keeps the number the slides had.
    let _ = request(&mut h, "ui.dialog.set", json!({"dialog": "top", "field": "first", "value": 10000}));
    let _ = request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert_eq!(first(&h), 1);
}
