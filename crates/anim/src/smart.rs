//! Smart Animate (SlideCraft): Morph that matches layers by stable node id and layer name at
//! every level of a slide's tree, so the members of frames, auto layout frames and component
//! instances move one by one when the frame's state changes from one slide to the next.
//!
//! Matching works level by level, as Figma's Smart Animate matches layers within their parents:
//! 1. the same stable node id ([`Shape::node_id`]: a duplicated slide's shapes keep the node of
//!    the shapes they were copied from) and kind;
//! 2. the same layer name and kind (instances of a component, whose layers are named after the
//!    component's, and slides built twice from the library);
//! 3. Morph's own fallbacks: the same text, then the same preset geometry.
//!
//! A matched pair of unrotated groups or frames whose members lie in slide space (the canvas
//! pass keeps them so) is opened: its own box (fill, outline, corner radius) is drawn as an empty
//! frame on the moving box, and its members are matched in turn. Anything else moves whole, as
//! in Morph. Unmatched layers fade out or in whole.

use std::collections::{HashMap, HashSet};

use deckcraft_model::resolve::Ctx;
use deckcraft_model::{Presentation, Shape, ShapeId, ShapeKind, Slide, Xfrm};

use crate::clampf;
use crate::easing::smooth;
use crate::morph::{FrameBuilder, MorphFrame, MorphKey, PairLists, box_of, lerp, same_geom_key, same_text_key, text_of};

/// Deepest level of groups Smart Animate opens; deeper members move with their group.
pub const MAX_DEPTH: usize = 16;

/// Why two layers were matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmartMatch {
    /// The same stable node id.
    Node,
    /// The same layer name.
    Name,
    /// Morph's fallbacks: the same text or preset geometry.
    Content,
}

impl SmartMatch {
    pub fn as_str(self) -> &'static str {
        match self {
            SmartMatch::Node => "node",
            SmartMatch::Name => "name",
            SmartMatch::Content => "content",
        }
    }
}

/// One matched pair of layers: shape `a` on the old slide, `b` on the new one, at `depth` (0 for
/// shapes on the slide, 1 for members of a top-level group…).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmartPair {
    pub a: ShapeId,
    pub b: ShapeId,
    pub depth: usize,
    pub by: SmartMatch,
    /// Both are groups or frames that are opened: their members are matched one by one.
    pub opened: bool,
}

/// Progress of a Smart Animate transition with option `option` (its easing) at linear time `t`
/// (0..1). May leave 0..1 for `bouncy`, which overshoots the end and settles back.
pub fn smart_ease(option: &str, t: f64) -> f64 {
    let t = clampf(t, 0.0, 1.0, 0.0);
    let y = match option {
        "linear" => t,
        "easeIn" => t * t * t,
        "easeOut" => {
            let q = 1.0 - t;
            1.0 - q * q * q
        }
        "bouncy" => {
            // Back-out: overshoots by about 10% and settles.
            let c = 1.70158;
            let q = t - 1.0;
            1.0 + (c + 1.0) * q * q * q + c * q * q
        }
        _ => smooth(t),
    };
    if y.is_finite() { y.clamp(-0.5, 1.5) } else { t }
}

/// A box from `a` to `b` at progress `m`, which may leave 0..1 (overshoot): position and size
/// along the straight line (sizes never below zero), rotation the shortest way round, flips at
/// the midpoint.
pub fn smart_xfrm(a: Xfrm, b: Xfrm, m: f64) -> Xfrm {
    if (0.0..=1.0).contains(&m) {
        return crate::morph_xfrm(a, b, m);
    }
    let m = if m.is_finite() { m } else { 1.0 };
    let ra = if a.rot.is_finite() { a.rot } else { 0.0 };
    let rb = if b.rot.is_finite() { b.rot } else { 0.0 };
    let mut d = (rb - ra).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    let rot = (ra + d * m).rem_euclid(360.0);
    let late = m >= 0.5;
    Xfrm {
        x: lerp(a.x, b.x, m),
        y: lerp(a.y, b.y, m),
        w: lerp(a.w, b.w, m).max(0.0),
        h: lerp(a.h, b.h, m).max(0.0),
        rot: if rot.is_finite() { rot } else { 0.0 },
        flip_h: if late { b.flip_h } else { a.flip_h },
        flip_v: if late { b.flip_v } else { a.flip_v },
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.01 * (1.0 + a.abs().max(b.abs()))
}

/// Whether Smart Animate can open group `s`: an unrotated, unflipped group or frame whose child
/// space is its own box (so its members' boxes are slide positions), not a boolean, SmartArt or
/// diagram whose members are drawn as one.
fn openable(s: &Shape) -> bool {
    let ShapeKind::Group { child, .. } = &s.kind else { return false };
    let Some(x) = s.xfrm else { return false };
    s.boolean.is_none()
        && s.diagram.is_none()
        && x.rot.is_finite()
        && near(x.rot.rem_euclid(360.0), 0.0)
        && !x.flip_h
        && !x.flip_v
        && near(child.x, x.x)
        && near(child.y, x.y)
        && near(child.w, x.w)
        && near(child.h, x.h)
}

/// Pairs of layers matched between `a` and `b`, level by level, as the module describes.
pub fn smart_pairs(a: &Slide, b: &Slide) -> Vec<SmartPair> {
    let mut out = Vec::new();
    pair_level(&a.shapes, &b.shapes, 0, &mut out);
    out
}

fn pair_level(la: &[Shape], lb: &[Shape], depth: usize, out: &mut Vec<SmartPair>) {
    let text_a: Vec<String> = la.iter().map(text_of).collect();
    let text_b: Vec<String> = lb.iter().map(text_of).collect();
    let mut used_a = vec![false; la.len()];
    let mut used_b = vec![false; lb.len()];
    let node = |s: &Shape, _: &str| Some(MorphKey::Node(s.node_id(), s.kind_name()));
    let named = |s: &Shape, _: &str| (!s.name.is_empty()).then(|| MorphKey::Layer(s.name.clone(), s.kind_name()));
    let mut lists = PairLists { a: la, b: lb, text_a: &text_a, text_b: &text_b, used_a: &mut used_a, used_b: &mut used_b };
    let passes: [(&dyn Fn(&Shape, &str) -> Option<MorphKey>, SmartMatch); 4] =
        [(&node, SmartMatch::Node), (&named, SmartMatch::Name), (&same_text_key, SmartMatch::Content), (&same_geom_key, SmartMatch::Content)];
    let mut found: Vec<(ShapeId, ShapeId, SmartMatch)> = Vec::new();
    for (key, by) in passes {
        let mut pairs = Vec::new();
        lists.pass(key, &mut pairs);
        found.extend(pairs.into_iter().map(|(x, y)| (x, y, by)));
    }
    let a_by_id: HashMap<ShapeId, &Shape> = la.iter().map(|s| (s.id, s)).collect();
    let b_by_id: HashMap<ShapeId, &Shape> = lb.iter().map(|s| (s.id, s)).collect();
    for (ia, ib, by) in found {
        let (Some(sa), Some(sb)) = (a_by_id.get(&ia), b_by_id.get(&ib)) else { continue };
        let opened = depth < MAX_DEPTH && openable(sa) && openable(sb);
        out.push(SmartPair { a: ia, b: ib, depth, by, opened });
        if opened {
            pair_level(sa.children(), sb.children(), depth + 1, out);
        }
    }
}

/// An opened group drawn on its own: the group with no members on box `x` (the box at this
/// moment), its child space that box, so the two ends of a pair differ only in what changed.
fn shell(s: &Shape, x: Option<Xfrm>) -> Shape {
    let child = x.or(s.xfrm).unwrap_or_default();
    Shape { xfrm: x, kind: ShapeKind::Group { children: Vec::new(), child }, ..s.clone() }
}

struct Smart<'a> {
    ca: Option<Ctx<'a>>,
    cb: Option<Ctx<'a>>,
    hidden_b: &'a dyn Fn(ShapeId) -> bool,
    /// Eased progress for opacities and colours (0..1) and for motion (may overshoot).
    s: f64,
    m: f64,
    pairs: HashMap<ShapeId, SmartPair>,
    paired_a: HashSet<ShapeId>,
}

impl Smart<'_> {
    fn level(&self, fb: &mut FrameBuilder, la: &[Shape], lb: &[Shape]) {
        let s = self.s;
        let a_by_id: HashMap<ShapeId, &Shape> = la.iter().map(|x| (x.id, x)).collect();
        for sa in la {
            if !self.paired_a.contains(&sa.id) {
                fb.push(sa.clone(), true, 1.0 - s);
            }
        }
        for sb in lb {
            let pair = self.pairs.get(&sb.id).filter(|p| !(self.hidden_b)(p.b));
            let Some((sa, p)) = pair.and_then(|p| a_by_id.get(&p.a).map(|sa| (*sa, p))) else {
                if !(self.hidden_b)(sb.id) {
                    fb.push(sb.clone(), false, s);
                }
                continue;
            };
            let (xa, xb) = (box_of(self.ca.as_ref(), sa), box_of(self.cb.as_ref(), sb));
            let x = match (xa, xb) {
                (Some(xa), Some(xb)) => Some(smart_xfrm(xa, xb, self.m)),
                (_, xb) => xb,
            };
            if p.opened {
                fb.pair(self.ca.as_ref(), self.cb.as_ref(), &shell(sa, x), &shell(sb, x), (xa, xb, x));
                self.level(fb, sa.children(), sb.children());
            } else {
                fb.pair(self.ca.as_ref(), self.cb.as_ref(), sa, sb, (xa, xb, x));
            }
        }
    }
}

/// Smart Animate frame from slide `a` to slide `b` at linear progress `t` (0..1, eased here by
/// the transition's option, [`smart_ease`]). Matched layers ([`smart_pairs`]) move along
/// [`smart_xfrm`] and change as Morph's pairs do ([`crate::morph_frame`]); opened groups draw
/// their own box and then their members. Shapes of `b` for which `hidden_b` is true (entrance
/// animations, hidden media) stay out of the frame.
pub fn smart_frame(pres: &Presentation, a: &Slide, b: &Slide, t: f64, hidden_b: &dyn Fn(ShapeId) -> bool) -> MorphFrame {
    let option = b.transition.as_ref().map(|tr| tr.option.as_str()).unwrap_or("");
    smart_frame_eased(pres, a, b, option, t, hidden_b)
}

/// [`smart_frame`] with the easing `option` given rather than read from `b`'s transition (a
/// prototype link's Smart Animate).
pub fn smart_frame_eased(pres: &Presentation, a: &Slide, b: &Slide, option: &str, t: f64, hidden_b: &dyn Fn(ShapeId) -> bool) -> MorphFrame {
    let t = clampf(t, 0.0, 1.0, 0.0);
    let m = smart_ease(option, t);
    let s = clampf(m, 0.0, 1.0, 0.0);
    let pairs = smart_pairs(a, b);
    let paired_a: HashSet<ShapeId> = pairs.iter().filter(|p| !hidden_b(p.b)).map(|p| p.a).collect();
    let pairs: HashMap<ShapeId, SmartPair> = pairs.into_iter().map(|p| (p.b, p)).collect();
    let smart = Smart { ca: Ctx::for_slide(pres, a), cb: Ctx::for_slide(pres, b), hidden_b, s, m, pairs, paired_a };
    let mut fb = FrameBuilder::new(a, b, s, false, false);
    smart.level(&mut fb, &a.shapes, &b.shapes);
    fb.finish()
}

/// Whether transition `kind` is drawn shape by shape ([`shape_frame`]) rather than from pictures
/// of the two slides.
pub fn is_shape_transition(kind: &str) -> bool {
    matches!(kind, "morph" | "smartAnimate")
}

/// The frame of the shape-by-shape transition slide `b` comes in with: Smart Animate or Morph.
pub fn shape_frame(pres: &Presentation, a: &Slide, b: &Slide, t: f64, hidden_b: &dyn Fn(ShapeId) -> bool) -> MorphFrame {
    match b.transition.as_ref().map(|tr| tr.kind.as_str()) {
        Some("smartAnimate") => smart_frame(pres, a, b, t, hidden_b),
        _ => crate::morph_frame(pres, a, b, t, hidden_b),
    }
}

/// The frame of shape-by-shape transition `kind` with `option` from `a` to `b`, whatever `b`'s
/// own transition is (the show plays a prototype link's animation this way).
pub fn shape_frame_as(pres: &Presentation, a: &Slide, b: &Slide, kind: &str, option: &str, t: f64, hidden_b: &dyn Fn(ShapeId) -> bool) -> MorphFrame {
    match kind {
        "smartAnimate" => smart_frame_eased(pres, a, b, option, t, hidden_b),
        _ => crate::morph_frame(pres, a, b, t, hidden_b),
    }
}
