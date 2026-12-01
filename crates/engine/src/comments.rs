//! Comment pins that follow their layer (Phase 7, decision 005).
//!
//! A comment attached to a shape keeps an anchor: where its pin sits in the shape's box, as
//! fractions of the box (`Comment::anchor`). After every edit, [`follow`] puts the pin of every
//! such comment on a changed slide back on that point, so the pin moves, scales and turns with its
//! layer (a member of a group or frame included). A comment whose shape was deleted keeps its last
//! place on the slide and drops the link. `x`/`y` stay the pin's place in slide points, which is
//! what `.pptx` and every reader before Phase 7 use.

use std::collections::HashMap;
use std::sync::Arc;

use deckcraft_geom::{Affine, Point};
use deckcraft_model::{Comment, Presentation, Shape, ShapeId, Slide, SlideId};

use crate::cmd::xfrm_of;
use crate::{Selection, Target};

/// The selection a slide's own boxes are resolved with (its layout's placeholders).
fn on_slide(slide: usize) -> Selection {
    Selection { slide, target: Target::Slides, ..Default::default() }
}

/// The map from shape `id`'s local box (`0..w`, `0..h`) onto slide `index`, and the box's size.
fn local_to_slide(doc: &Presentation, index: usize, shapes: &[Shape], id: ShapeId) -> Option<(Affine, f64, f64)> {
    let sel = on_slide(index);
    let (s, to_abs) = crate::connect::locate(doc, &sel, shapes, id)?;
    let x = xfrm_of(doc, &sel, s);
    let a = to_abs * x.affine();
    let ok = a.as_coeffs().iter().all(|c| c.is_finite());
    ok.then_some((a, x.w, x.h))
}

/// Clamp an anchor to what [`Comment::anchor`] holds.
pub fn clamp_anchor(u: f64, v: f64) -> [f64; 2] {
    let m = Comment::MAX_ANCHOR;
    let c = |t: f64| if t.is_finite() { t.clamp(-m, m) } else { 0.0 };
    [c(u), c(v)]
}

/// Where a pin anchored at `anchor` in shape `id` sits on slide `index`, in slide points.
pub fn pin_point(doc: &Presentation, index: usize, shapes: &[Shape], id: ShapeId, anchor: [f64; 2]) -> Option<Point> {
    let (a, w, h) = local_to_slide(doc, index, shapes, id)?;
    let p = a * Point::new(anchor[0] * w, anchor[1] * h);
    (p.x.is_finite() && p.y.is_finite()).then_some(p)
}

/// The anchor in shape `id` of the slide point `p` (the inverse of [`pin_point`]). A shape with no
/// width (or height) anchors at its left (or top) edge on that axis.
pub fn anchor_at(doc: &Presentation, index: usize, shapes: &[Shape], id: ShapeId, p: Point) -> Option<[f64; 2]> {
    let (a, w, h) = local_to_slide(doc, index, shapes, id)?;
    if a.determinant().abs() < 1e-12 {
        return Some([0.0, 0.0]);
    }
    let l = a.inverse() * p;
    let frac = |v: f64, size: f64| if size.abs() > 1e-9 { v / size } else { 0.0 };
    Some(clamp_anchor(frac(l.x, w), frac(l.y, h)))
}

/// Put the pins of `slide` (index `index` in `doc`) back on their layers. Returns whether a comment
/// changed.
fn follow_slide(doc: &Presentation, index: usize, slide: &Slide) -> Option<Vec<Comment>> {
    if !slide.comments.iter().any(|c| c.shape.is_some()) {
        return None;
    }
    let mut out = slide.comments.clone();
    let mut changed = false;
    for c in out.iter_mut().filter(|c| c.shape.is_some()) {
        let Some(id) = c.shape else { continue };
        if deckcraft_model::find_shape(&slide.shapes, id).is_none() {
            // Its layer is gone: the pin stays where it was.
            c.shape = None;
            c.anchor = None;
            changed = true;
            continue;
        }
        // A comment attached before Phase 7 (or read from a file) gets its anchor from where its
        // pin is now.
        let anchor = match c.anchor {
            Some(a) => a,
            None => match anchor_at(doc, index, &slide.shapes, id, Point::new(c.x, c.y)) {
                Some(a) => {
                    c.anchor = Some(a);
                    changed = true;
                    a
                }
                None => continue,
            },
        };
        if let Some(p) = pin_point(doc, index, &slide.shapes, id, anchor) {
            // Points well below a hundredth keep the old value: no edit made of rounding.
            if (p.x - c.x).abs() > 1e-6 || (p.y - c.y).abs() > 1e-6 {
                c.x = p.x;
                c.y = p.y;
                changed = true;
            }
        }
    }
    changed.then_some(out)
}

/// After an edit: keep every pin attached to a layer on that layer, on each slide that changed
/// (a slide still shared with `old` is untouched, as are slides without attached comments).
pub fn follow(old: &Presentation, doc: &mut Presentation) {
    let before: HashMap<SlideId, &Arc<Slide>> = old.slides.iter().map(|s| (s.id, s)).collect();
    // A layout or master edit can move inherited placeholder boxes on any slide.
    let layouts_changed = old.masters.len() != doc.masters.len() || old.masters.iter().zip(&doc.masters).any(|(a, b)| !Arc::ptr_eq(a, b));
    let updates: Vec<(usize, Vec<Comment>)> = doc
        .slides
        .iter()
        .enumerate()
        .filter(|(_, s)| layouts_changed || before.get(&s.id).is_none_or(|o| !Arc::ptr_eq(o, s)))
        .filter_map(|(i, s)| follow_slide(doc, i, s).map(|c| (i, c)))
        .collect();
    for (i, comments) in updates {
        if let Some(s) = doc.slides.get_mut(i) {
            Arc::make_mut(s).comments = comments;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use serde_json::json;

    fn session_with_box() -> (Session, ShapeId) {
        let mut s = Session::with_new();
        let r = s.execute("shape.insert", &json!({"preset": "rect", "rect": [100, 100, 200, 100]})).unwrap();
        let id = ShapeId(r["id"].as_u64().unwrap() as u32);
        (s, id)
    }

    fn first(s: &Session) -> Comment {
        s.active().unwrap().doc.slides[0].comments[0].clone()
    }

    #[test]
    fn a_pin_follows_its_layer_when_it_moves_resizes_and_rotates() {
        let (mut s, id) = session_with_box();
        // On the top right corner.
        s.execute("comment.add", &json!({"text": "Here", "id": id.0, "x": 300, "y": 100})).unwrap();
        let c = first(&s);
        assert_eq!(c.shape, Some(id));
        assert_eq!(c.anchor, Some([1.0, 0.0]));
        s.execute("shape.move", &json!({"ids": [id.0], "x": 400, "y": 50})).unwrap();
        let c = first(&s);
        assert!((c.x - 600.0).abs() < 1e-6 && (c.y - 50.0).abs() < 1e-6, "{c:?}");
        s.execute("shape.resize", &json!({"ids": [id.0], "w": 100, "h": 100})).unwrap();
        let c = first(&s);
        assert!((c.x - 500.0).abs() < 1e-6, "resizing keeps the pin on the corner: {c:?}");
        s.execute("shape.rotate", &json!({"ids": [id.0], "deg": 90})).unwrap();
        let c = first(&s);
        // A 100×100 box at (400, 50) turned a quarter clockwise: its top right corner goes to
        // the bottom right.
        assert!((c.x - 500.0).abs() < 1e-6 && (c.y - 150.0).abs() < 1e-6, "{c:?}");
        // Undo takes the pin back with the shape.
        s.execute("edit.undo", &json!({})).unwrap();
        let c = first(&s);
        assert!((c.x - 500.0).abs() < 1e-6 && (c.y - 50.0).abs() < 1e-6, "{c:?}");
    }

    #[test]
    fn a_pin_on_a_grouped_layer_follows_the_group() {
        let (mut s, a) = session_with_box();
        let r = s.execute("shape.insert", &json!({"preset": "ellipse", "rect": [400, 100, 100, 100]})).unwrap();
        let b = ShapeId(r["id"].as_u64().unwrap() as u32);
        s.execute("comment.add", &json!({"text": "On the circle", "id": b.0})).unwrap();
        let g = s.execute("arrange.group", &json!({"ids": [a.0, b.0]})).unwrap();
        let gid = g["id"].as_u64().unwrap();
        let before = first(&s);
        s.execute("shape.move", &json!({"ids": [gid], "dx": -100, "dy": -100})).unwrap();
        let c = first(&s);
        assert_eq!(c.shape, Some(b));
        assert!((before.x - c.x - 100.0).abs() < 1e-6 && (before.y - c.y - 100.0).abs() < 1e-6, "{before:?} → {c:?}");
    }

    #[test]
    fn deleting_the_layer_leaves_the_pin_where_it_was() {
        let (mut s, id) = session_with_box();
        s.execute("comment.add", &json!({"text": "Here", "id": id.0})).unwrap();
        let before = first(&s);
        s.execute("edit.delete", &json!({"ids": [id.0]})).unwrap();
        let c = first(&s);
        assert_eq!((c.shape, c.anchor), (None, None));
        assert_eq!((c.x, c.y), (before.x, before.y));
    }

    #[test]
    fn hostile_anchors_and_degenerate_boxes_stay_finite() {
        let (mut s, id) = session_with_box();
        s.execute("comment.add", &json!({"text": "Here", "id": id.0})).unwrap();
        s.edit(|doc, _| {
            let c = &mut Arc::make_mut(&mut doc.slides[0]).comments[0];
            c.anchor = Some([f64::NAN, f64::INFINITY]);
            Ok(())
        })
        .unwrap();
        let c = first(&s);
        assert!(c.x.is_finite() && c.y.is_finite(), "{c:?}");
        s.execute("shape.resize", &json!({"ids": [id.0], "w": 0, "h": 0})).unwrap();
        let c = first(&s);
        assert!(c.x.is_finite() && c.y.is_finite(), "{c:?}");
        assert_eq!(clamp_anchor(f64::NAN, 1e300), [0.0, Comment::MAX_ANCHOR]);
    }
}
