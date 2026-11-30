//! Smart Animate: matching by stable node id and layer name at every level, opened frames, easing.

use deckcraft_model::{Fill, Geom, Presentation, Shape, ShapeId, ShapeKind, Slide, TextBody, Transition, Xfrm};

use crate::{SmartMatch, is_shape_transition, morph_frame, shape_frame, smart_ease, smart_frame, smart_pairs, smart_xfrm};

fn rect(id: u32, name: &str, x: f64, y: f64) -> Shape {
    Shape { id: ShapeId(id), name: name.into(), xfrm: Some(Xfrm::new(x, y, 100.0, 50.0)), geom: Geom::preset("rect"), ..Default::default() }
}

/// A frame at `x, y` (child space = its box) holding `children`.
fn frame(id: u32, name: &str, b: Xfrm, children: Vec<Shape>) -> Shape {
    Shape {
        id: ShapeId(id),
        name: name.into(),
        xfrm: Some(b),
        kind: ShapeKind::Group { children, child: b },
        fill: Some(Fill::solid(deckcraft_model::ColorRef::rgb(deckcraft_model::Rgba::rgb(240, 240, 240)))),
        frame: Some(Default::default()),
        ..Default::default()
    }
}

fn smart_slide(shapes: Vec<Shape>, option: &str) -> Slide {
    Slide { shapes, transition: Some(Transition { kind: "smartAnimate".into(), option: option.into(), ..Default::default() }), ..Default::default() }
}

fn pres() -> Presentation {
    deckcraft_model::defaults::new_presentation(None)
}

fn x_of(f: &crate::MorphFrame, name: &str) -> Vec<f64> {
    f.shapes.iter().filter(|(s, _)| s.name == name).filter_map(|(s, _)| s.xfrm.map(|x| x.x)).collect()
}

#[test]
fn a_duplicated_layer_matches_its_source_by_node_even_renamed() {
    let card = Shape { text: Some(TextBody::from_text("Q1")), ..rect(5, "Card", 0.0, 0.0) };
    let a = smart_slide(vec![card, rect(6, "Other", 0.0, 200.0)], "");
    // The copy: new ids, renamed, new text, the node of its source.
    let mut c = Shape { text: Some(TextBody::from_text("Q2")), ..rect(25, "Renamed", 400.0, 0.0) };
    c.node = Some(5);
    let mut o = rect(26, "Other", 400.0, 200.0);
    o.node = Some(6);
    let b = smart_slide(vec![o, c], "");
    let p = smart_pairs(&a, &b);
    assert_eq!(p.len(), 2);
    assert!(p.iter().all(|x| x.by == SmartMatch::Node && x.depth == 0));
    assert!(p.iter().any(|x| x.a == ShapeId(5) && x.b == ShapeId(25)));
    // Morph, by name, would not pair the renamed copy.
    assert!(!crate::morph_pairs(&a, &b).contains(&(ShapeId(5), ShapeId(25))));
}

#[test]
fn members_of_an_auto_layout_frame_move_one_by_one() {
    // Slide a: a row frame; slide b: the same frame in a column, taller (an auto layout state
    // change). The frame's members keep their nodes.
    let row = Xfrm::new(100.0, 100.0, 340.0, 70.0);
    let col = Xfrm::new(100.0, 100.0, 120.0, 190.0);
    let a = smart_slide(vec![frame(1, "Stack", row, vec![rect(2, "One", 110.0, 110.0), rect(3, "Two", 230.0, 110.0)])], "");
    let mut one = rect(12, "One", 110.0, 110.0);
    one.node = Some(2);
    let mut two = rect(13, "Two", 110.0, 170.0);
    two.node = Some(3);
    let mut f = frame(11, "Stack", col, vec![one, two]);
    f.node = Some(1);
    let b = smart_slide(vec![f], "linear");
    let p = smart_pairs(&a, &b);
    assert_eq!(p.len(), 3, "{p:?}");
    assert!(p[0].opened);
    assert_eq!(p.iter().filter(|x| x.depth == 1).count(), 2);
    let m = smart_frame(&pres(), &a, &b, 0.5, &|_| false);
    // The frame is drawn empty on its moving box, then each member on its own path.
    let (shell, _) = &m.shapes[0];
    assert!(shell.children().is_empty());
    assert!((shell.xfrm.map_or(0.0, |x| x.w) - 230.0).abs() < 1e-6);
    let two_at = m.shapes.iter().find(|(s, _)| s.name == "Two").and_then(|(s, _)| s.xfrm).unwrap_or_default();
    assert!((two_at.x - 170.0).abs() < 1e-6 && (two_at.y - 140.0).abs() < 1e-6, "{two_at:?}");
    // Morph moves the frame whole: its members stay inside it and are not listed on their own.
    let mut morph_b = b.clone();
    morph_b.transition = Some(Transition { kind: "morph".into(), ..Default::default() });
    let mm = morph_frame(&pres(), &a, &morph_b, 0.5, &|_| false);
    assert!(x_of(&mm, "Two").is_empty());
}

#[test]
fn instance_layers_match_by_name_when_ids_differ() {
    // Two instances of one component on unrelated slides: no shared nodes, the same layer names.
    let bx = Xfrm::new(0.0, 0.0, 200.0, 100.0);
    let a = smart_slide(vec![frame(1, "Badge", bx, vec![rect(2, "Label", 10.0, 10.0), rect(3, "Icon", 150.0, 10.0)])], "");
    let bx2 = Xfrm::new(300.0, 0.0, 200.0, 100.0);
    let b = smart_slide(vec![frame(21, "Badge", bx2, vec![rect(23, "Icon", 310.0, 10.0), rect(22, "Label", 360.0, 10.0)])], "");
    let p = smart_pairs(&a, &b);
    assert_eq!(p.len(), 3);
    assert!(p.iter().all(|x| x.by == SmartMatch::Name));
    assert!(p.iter().any(|x| x.a == ShapeId(2) && x.b == ShapeId(22) && x.depth == 1));
}

#[test]
fn rotated_groups_and_booleans_move_whole() {
    let bx = Xfrm::new(0.0, 0.0, 200.0, 100.0);
    let mut g = frame(1, "G", bx, vec![rect(2, "In", 10.0, 10.0)]);
    g.xfrm = Some(Xfrm { rot: 30.0, ..bx });
    let mut g2 = g.clone();
    g2.id = ShapeId(11);
    g2.node = Some(1);
    let p = smart_pairs(&smart_slide(vec![g], ""), &smart_slide(vec![g2], ""));
    assert_eq!(p.len(), 1);
    assert!(!p[0].opened);
}

#[test]
fn unmatched_layers_fade_and_hidden_ones_stay_out() {
    let a = smart_slide(vec![rect(1, "Gone", 0.0, 0.0)], "");
    let b = smart_slide(vec![rect(2, "New", 0.0, 0.0), rect(3, "Later", 0.0, 0.0)], "");
    // Different names but the same empty rectangle: Morph's geometry fallback pairs Gone/New.
    let p = smart_pairs(&a, &b);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].by, SmartMatch::Content);
    let f = smart_frame(&pres(), &a, &b, 0.5, &|id| id == ShapeId(3));
    assert!(x_of(&f, "Later").is_empty());
    let a = smart_slide(vec![Shape { text: Some(TextBody::from_text("Bye")), ..rect(1, "T1", 0.0, 0.0) }], "");
    let b = smart_slide(vec![Shape { text: Some(TextBody::from_text("Hi")), ..rect(2, "T2", 0.0, 0.0) }], "");
    let f = smart_frame(&pres(), &a, &b, 0.25, &|_| false);
    assert_eq!(f.shapes.len(), 2);
    assert!(f.opacity.iter().all(|(_, o)| *o > 0.0 && *o < 1.0));
}

#[test]
fn easing_options_and_overshoot() {
    for o in ["", "easeInOut", "easeIn", "easeOut", "linear", "bouncy", "bogus"] {
        assert!(smart_ease(o, 0.0).abs() < 1e-9, "{o}");
        assert!((smart_ease(o, 1.0) - 1.0).abs() < 1e-9, "{o}");
        for t in [f64::NAN, f64::INFINITY, -3.0, 7.0] {
            assert!(smart_ease(o, t).is_finite());
        }
    }
    assert!(smart_ease("easeOut", 0.3) > smart_ease("linear", 0.3));
    assert!(smart_ease("easeIn", 0.3) < smart_ease("linear", 0.3));
    let peak = (1..100).map(|i| smart_ease("bouncy", i as f64 / 100.0)).fold(0.0, f64::max);
    assert!(peak > 1.05 && peak < 1.2, "{peak}");
    // An overshooting box keeps a size of at least zero and finite numbers.
    let x = smart_xfrm(Xfrm::new(0.0, 0.0, 100.0, 10.0), Xfrm::new(100.0, 0.0, 0.0, 10.0), 1.2);
    assert!((x.x - 120.0).abs() < 1e-9 && x.w == 0.0);
    let x = smart_xfrm(Xfrm::new(0.0, 0.0, 1.0, 1.0), Xfrm::new(1.0, 1.0, 1.0, 1.0), f64::NAN);
    assert!(x.x.is_finite());
}

#[test]
fn shape_frame_picks_the_transition() {
    assert!(is_shape_transition("morph") && is_shape_transition("smartAnimate") && !is_shape_transition("fade"));
    let a = smart_slide(vec![rect(1, "A", 0.0, 0.0)], "");
    let mut c = rect(9, "Moved", 300.0, 0.0);
    c.node = Some(1);
    let b = smart_slide(vec![c], "linear");
    let f = shape_frame(&pres(), &a, &b, 0.5, &|_| false);
    assert_eq!(x_of(&f, "Moved"), vec![150.0]);
}

#[test]
fn deep_and_hostile_trees_stay_bounded() {
    // A chain of nested frames far deeper than the limit: matching stops opening at the limit.
    let bx = Xfrm::new(0.0, 0.0, 100.0, 100.0);
    let mut s = rect(1000, "Leaf", 0.0, 0.0);
    for i in 0..200u32 {
        s = frame(i + 1, &format!("F{i}"), bx, vec![s]);
    }
    let a = smart_slide(vec![s.clone()], "");
    let b = smart_slide(vec![s], "");
    let p = smart_pairs(&a, &b);
    assert!(p.len() <= crate::SMART_MAX_DEPTH + 1);
    let f = smart_frame(&pres(), &a, &b, 0.5, &|_| false);
    assert!(!f.shapes.is_empty());
    // Non-finite boxes don't panic.
    let mut bad = rect(1, "N", f64::NAN, f64::INFINITY);
    bad.xfrm = Some(Xfrm::new(f64::NAN, f64::INFINITY, -1.0, f64::NAN));
    let f = smart_frame(&pres(), &smart_slide(vec![bad.clone()], "bouncy"), &smart_slide(vec![bad], "bouncy"), 0.9, &|_| false);
    assert_eq!(f.shapes.len(), 1);
}

#[test]
fn a_duplicated_layer_that_only_moved_stays_solid() {
    // The copy differs from its source only in id, node and box: it moves at full opacity
    // instead of cross-fading (found on the Phase 5 sample's frames).
    let row = Xfrm::new(100.0, 100.0, 340.0, 70.0);
    let col = Xfrm::new(100.0, 100.0, 120.0, 190.0);
    let a = smart_slide(vec![frame(1, "Stack", row, vec![rect(2, "One", 110.0, 110.0)])], "");
    let mut one = rect(12, "One", 110.0, 170.0);
    one.node = Some(2);
    let mut f = frame(11, "Stack", col, vec![one]);
    f.node = Some(1);
    let m = smart_frame(&pres(), &a, &smart_slide(vec![f], ""), 0.5, &|_| false);
    assert_eq!(m.shapes.len(), 2, "one shell and one member, no cross-fading copies: {:?}", m.shapes.iter().map(|s| &s.0.name).collect::<Vec<_>>());
    assert!(m.opacity.is_empty());
}
