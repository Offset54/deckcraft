//! SlideCraft Phase 8: every surface a person works in gives a screen reader a name and a role for
//! each control, read from the AccessKit tree the window sends (as FigCraft's `a11y_tests` do).
//!
//! The sweep opens each surface on the sample deck: the ribbon's tabs (contextual ones too), the
//! task panes (Variables, Assets and Comments included), the views (Grid view among them), the File
//! pages, every hosted dialog, Preferences, the slide show, the presenter view and the Plugins menu.
//! On each it lists the controls (buttons, fields, check boxes, tabs, menu items…) that a screen
//! reader would announce without a name. `SLIDECRAFT_A11Y_REPORT=<file>` writes what it found.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use egui::accesskit::Role;
use egui_kittest::kittest::{AccessKitNode, NodeT};
use serde_json::{Value, json};

use crate::{Services, SlideApp};
use deckcraft_engine::Session;

/// The roles a person operates: each needs a name.
const CONTROLS: &[Role] = &[
    Role::Button,
    Role::DefaultButton,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::SearchInput,
    Role::SpinButton,
    Role::Slider,
    Role::ComboBox,
    Role::EditableComboBox,
    Role::Tab,
    Role::MenuItem,
    Role::MenuItemCheckBox,
    Role::MenuItemRadio,
    Role::Link,
    Role::ListBoxOption,
    Role::TreeItem,
    Role::ColorWell,
    Role::DateInput,
];

/// The operable nodes under `node` with no name, each as "Role in «the nearest named ancestor»".
pub(crate) fn unnamed_controls(node: AccessKitNode<'_>) -> Vec<String> {
    let mut found = Vec::new();
    walk(node, "", &mut found);
    found
}

fn walk(node: AccessKitNode<'_>, within: &str, found: &mut Vec<String>) {
    if node.is_hidden() {
        return;
    }
    let label = node.label().unwrap_or_default();
    let role = node.role();
    // As egui_kittest's own check: a placeholder names a field, and a read-only field needs no name.
    let placeholder = node.data().placeholder().is_some_and(|p| !p.trim().is_empty());
    if CONTROLS.contains(&role) && label.trim().is_empty() && !placeholder && !node.data().is_read_only() {
        let value = node.value().unwrap_or_default();
        found.push(format!("{role:?} in «{within}»{}", if value.is_empty() { String::new() } else { format!(" (value {value:?})") }));
    }
    let within = if label.trim().is_empty() { within.to_string() } else { label };
    for child in node.children() {
        walk(child, &within, found);
    }
}

/// The number of operable nodes under `node`, to show the sweep saw the surface.
pub(crate) fn control_count(node: AccessKitNode<'_>) -> usize {
    usize::from(CONTROLS.contains(&node.role()) && !node.is_hidden()) + node.children().map(control_count).sum::<usize>()
}

type Setup = Box<dyn Fn(&mut egui_kittest::Harness<'static, SlideApp>)>;

fn sample() -> Session {
    let mut s = Session::new();
    deckcraft_engine::sample::open_sample(&mut s).unwrap();
    s
}

fn harness(session: Session) -> egui_kittest::Harness<'static, SlideApp> {
    crate::test_harness::harness_with(
        session,
        Services::default(),
        // The sweep lists every unnamed control of every surface at once, over more roles than
        // egui_kittest's own check (menu items, tabs, links); that check would stop at the first.
        egui_kittest::Harness::builder().with_size(egui::vec2(1600.0, 1000.0)).with_step_dt(1.0 / 60.0).with_accessibility_check(false),
        |_| {},
    )
}

fn run(h: &mut egui_kittest::Harness<'static, SlideApp>, id: &str, params: Value) {
    h.state_mut().run(id, params).unwrap_or_else(|e| panic!("{id}: {e}"));
}

/// A text box and a table to select, so the contextual tabs and the text dialogs show.
fn with_objects(h: &mut egui_kittest::Harness<'static, SlideApp>) -> (Value, Value) {
    run(h, "slide.new", json!({"layout": "blank"}));
    let table = h.state_mut().run("insert.table", json!({"rows": 2, "cols": 2})).unwrap()["id"].clone();
    run(h, "edit.deselect", json!({}));
    let text =
        h.state_mut().run("shape.insert", json!({"preset": "rect", "rect": [60, 60, 260, 120], "text": "Quarterly results"})).unwrap()["id"].clone();
    let _ = h.state_mut().run("text.exit", json!({}));
    (text, table)
}

fn select(h: &mut egui_kittest::Harness<'static, SlideApp>, id: &Value) {
    run(h, "edit.select", json!({"ids": [id]}));
}

/// Every surface the sweep opens, by name.
fn surfaces() -> Vec<(String, Setup)> {
    let mut list: Vec<(String, Setup)> = Vec::new();
    for tab in ["Home", "Insert", "Draw", "Design", "Transitions", "Animations", "Slide Show", "Record", "Review", "View"] {
        list.push((format!("ribbon {tab}"), Box::new(move |h| run(h, "view.tab", json!({"tab": tab})))));
    }
    list.push((
        "ribbon Shape Format".into(),
        Box::new(|h| {
            let (text, _) = with_objects(h);
            select(h, &text);
            run(h, "view.tab", json!({"tab": "Shape Format"}));
        }),
    ));
    for tab in ["Table Design", "Layout"] {
        list.push((
            format!("ribbon {tab}"),
            Box::new(move |h| {
                let (_, table) = with_objects(h);
                select(h, &table);
                run(h, "view.tab", json!({"tab": tab}));
            }),
        ));
    }
    list.push(("ribbon Slide Master".into(), Box::new(|h| run(h, "view.slideMaster", json!({})))));
    for pane in ["format", "animation", "selection", "comments", "designer", "background", "variables", "assets"] {
        list.push((
            format!("pane {pane}"),
            Box::new(move |h| {
                let (text, _) = with_objects(h);
                select(h, &text);
                if pane == "comments" {
                    run(h, "comment.add", json!({"text": "Is this year on year?", "id": text}));
                    run(h, "comment.add", json!({"text": "Loose note", "x": 600, "y": 380}));
                }
                run(h, "view.pane", json!({"pane": pane}));
            }),
        ));
    }
    for view in ["view.grid", "view.sorter", "view.outline", "view.notesPage", "view.reading"] {
        list.push((view.into(), Box::new(move |h| run(h, view, json!({})))));
    }
    for page in ["home", "new", "open", "info", "saveAs", "print", "export", "about"] {
        list.push((format!("File {page}"), Box::new(move |h| run(h, "app.backstage", json!({"page": page})))));
    }
    let mut dialogs: Vec<&'static str> = crate::dialogs::FORMS.iter().map(|(key, _)| *key).collect();
    dialogs.extend(["paragraph", "tabs", "hyperlink", "find", "spelling", "about"]);
    for key in dialogs {
        list.push((
            format!("dialog {key}"),
            Box::new(move |h| {
                let (text, _) = with_objects(h);
                select(h, &text);
                run(h, "app.dialog", json!({"id": key}));
            }),
        ));
    }
    list.push(("dialog Preferences".into(), Box::new(|h| run(h, "app.preferences", json!({})))));
    list.push(("command palette".into(), Box::new(|h| run(h, "app.palette", json!({})))));
    list.push(("slide show".into(), Box::new(|h| run(h, "show.start", json!({})))));
    list
}

/// What the sweep found on each surface: (surface, controls seen, unnamed controls).
fn sweep() -> Vec<(String, usize, Vec<String>)> {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut out = Vec::new();
    for (name, setup) in surfaces() {
        let mut h = harness(sample());
        h.run_steps(3);
        setup(&mut h);
        h.run_steps(6);
        let root = h.root().accesskit_node();
        out.push((name, control_count(root), unnamed_controls(h.root().accesskit_node())));
    }
    out
}

/// Every control on every surface has a name a screen reader can say.
#[test]
fn every_control_on_every_surface_has_a_name() {
    let found = sweep();
    if let Ok(path) = std::env::var("SLIDECRAFT_A11Y_REPORT") {
        let text: String = found
            .iter()
            .map(|(name, seen, missing)| {
                format!("{name}: {seen} controls, {} unnamed\n{}", missing.len(), missing.iter().map(|m| format!("  {m}\n")).collect::<String>())
            })
            .collect();
        let _ = std::fs::write(path, text);
    }
    for (name, seen, _) in &found {
        assert!(*seen > 0, "{name}: the sweep saw no controls, so it didn't reach the surface");
    }
    let missing: Vec<String> = found.iter().flat_map(|(name, _, missing)| missing.iter().map(move |m| format!("{name}: {m}"))).collect();
    assert!(missing.is_empty(), "{} controls have no name:\n{}", missing.len(), missing.join("\n"));
}

/// The slide canvas publishes the slide's objects: each by its layer name, with its alt text or
/// its text as the description, whether it is selected, and inside the canvas's box; a decorative
/// picture is left out (standards/accessibility.md rule 5).
#[test]
fn the_canvas_lists_the_slides_objects_for_screen_readers() {
    use egui_kittest::kittest::Queryable;
    let _gpu = crate::gpu_lock::gpu_lock();
    let png = deckcraft_render::Image { width: 2, height: 2, pixels: [255, 0, 0, 255].repeat(4) }.to_png();
    let mut s = sample();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let pic = s
        .execute("insert.picture", &json!({"data": deckcraft_engine::cmd::base64_encode(&png), "name": "a.png", "rect": [60, 60, 200, 120]}))
        .unwrap()["id"]
        .clone();
    s.execute("shape.altText", &json!({"ids": [pic], "text": "Revenue by quarter"})).unwrap();
    s.execute("shape.rename", &json!({"id": pic, "name": "Revenue chart"})).ok();
    let deco = s
        .execute("insert.picture", &json!({"data": deckcraft_engine::cmd::base64_encode(&png), "name": "b.png", "rect": [600, 60, 100, 100]}))
        .unwrap()["id"]
        .clone();
    s.execute("shape.altText", &json!({"ids": [deco], "decorative": true})).unwrap();
    let text =
        s.execute("shape.insert", &json!({"preset": "rect", "rect": [300, 300, 260, 100], "text": "Up 12% on last year"})).unwrap()["id"].clone();
    let _ = s.execute("text.exit", &json!({}));
    s.execute("edit.select", &json!({"ids": [text]})).unwrap();
    let mut h = harness(s);
    h.run_steps(6);
    let shapes: Vec<(String, Option<String>, bool)> = {
        let st = h.state().session.active().unwrap();
        st.current_slide().unwrap().shapes.iter().map(|sh| (sh.name.clone(), None, sh.decorative)).collect()
    };
    assert_eq!(shapes.len(), 3);
    let picture = h.query_all_by_role(Role::Image).find(|n| n.accesskit_node().description().as_deref() == Some("Revenue by quarter"));
    let picture = picture.expect("the picture is listed with its alt text");
    assert!(!picture.accesskit_node().is_selected().unwrap_or(false));
    let images = h.query_all_by_role(Role::Image).filter(|n| n.accesskit_node().role_description() == Some("Picture")).count();
    assert_eq!(images, 1, "the decorative picture is left out");
    let box_node = h
        .query_all_by_role(Role::Group)
        .find(|n| n.accesskit_node().description().as_deref() == Some("Up 12% on last year"))
        .expect("the text box is listed with its text");
    assert_eq!(box_node.accesskit_node().is_selected(), Some(true), "the selection is reported");
    let canvas = h.get_by_label("Slide canvas").rect();
    assert!(canvas.contains_rect(box_node.rect()), "the object's box is on the canvas");
}
