//! Font dialog › Kerning for fonts.

use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{dialog_fields, harness, request};
use crate::{Services, SlideApp};
use deckcraft_engine::Session;

fn font_dialog() -> egui_kittest::Harness<'static, SlideApp> {
    let mut s = Session::with_new();
    s.execute("shape.insert", &json!({"preset": "rect", "rect": [80.0, 80.0, 320.0, 80.0], "text": "AVATAR"})).unwrap();
    let _ = s.execute("text.exit", &json!({}));
    let mut h = harness(s, Services::default());
    h.run_steps(3);
    h.state_mut().run("format.fontDialog", json!({})).unwrap();
    h.run_steps(3);
    assert!(dialog_fields(&h, "font").is_some(), "the Font dialog is open");
    h
}

fn kern(h: &egui_kittest::Harness<'_, SlideApp>) -> Option<f64> {
    let st = h.state().session.active().unwrap();
    st.selected_shapes()
        .first()
        .and_then(|sh| sh.text.as_ref())
        .and_then(|t| t.paragraphs.first())
        .and_then(|p| p.runs.first())
        .and_then(|r| r.props.kern)
}

#[test]
fn the_font_dialog_turns_kerning_on_from_a_size() {
    let mut h = font_dialog();
    assert!(h.query_by_label("Kerning for fonts").is_some());
    let set =
        request(&mut h, "ui.dialog.set", json!({"dialog": "top", "fields": [{"field": "kernOn", "value": true}, {"field": "kern", "value": 14}]}));
    assert_eq!(set["ok"], true, "{set}");
    request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert!(dialog_fields(&h, "font").is_none(), "status {:?}", h.state().status);
    assert_eq!(kern(&h), Some(14.0));

    // Reopened, it shows what the text has; unticking turns kerning off.
    h.state_mut().run("format.fontDialog", json!({})).unwrap();
    h.run_steps(3);
    let fields = dialog_fields(&h, "font").expect("the Font dialog is open");
    assert_eq!((fields["kernOn"].clone(), fields["kern"].as_f64()), (json!(true), Some(14.0)), "{fields}");
    request(&mut h, "ui.dialog.set", json!({"dialog": "top", "field": "kernOn", "value": false}));
    request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert_eq!(kern(&h), Some(0.0));
}

#[test]
fn ok_without_touching_kerning_leaves_it_alone() {
    let mut h = font_dialog();
    request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert!(dialog_fields(&h, "font").is_none(), "status {:?}", h.state().status);
    assert_eq!(kern(&h), None);
}

#[test]
fn a_kerning_size_below_zero_changes_nothing() {
    let mut h = font_dialog();
    request(&mut h, "ui.dialog.set", json!({"dialog": "top", "fields": [{"field": "kernOn", "value": true}, {"field": "kern", "value": -3}]}));
    request(&mut h, "ui.dialog.confirm", json!({"dialog": "top"}));
    assert_eq!(kern(&h), None);
}
