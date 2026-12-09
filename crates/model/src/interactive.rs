//! Interactive slides (SlideCraft Phase 5, behind the engine's Labs flag): live polls and
//! alignment scales whose results are stored in the deck, and prototype links between slides.
//!
//! A poll or a scale is a frame whose members are made from its data by [`build`]: a question,
//! then one row per poll option (a track, a bar as long as the option's share of the votes, the
//! option and its count) or one column per scale step (a bar as tall as the step's share, the
//! step's number) with the scale's two end labels and the average. The members are ordinary
//! shapes, so every renderer, the `.pptx` writer and PowerPoint show the results as they stand;
//! the data rides in the frame (`Shape::interactive`) and the members are made again from it.
//!
//! Rows and columns are named `Option N` and `Step N` (1-based): a click in the show on one of
//! them votes for it.
//!
//! A prototype link is a shape's ordinary click action to another slide (`Shape::click`,
//! followed by PowerPoint too) plus how the show gets there ([`ProtoLink`]): instantly, with a
//! dissolve, or with Smart Animate.

use serde::{Deserialize, Serialize};

use deckcraft_color::SchemeSlot;

use crate::style::{ColorRef, Fill};
use crate::text::{Anchor, AutoFit, ParaProps, Paragraph, Run, RunKind, RunProps, TextBody};
use crate::{Geom, Shape, ShapeId, ShapeKind, Xfrm};

/// Most options a poll takes.
pub const MAX_OPTIONS: usize = 10;
/// Steps of a scale: at least 2, at most 10.
pub const MIN_STEPS: u8 = 2;
pub const MAX_STEPS: u8 = 10;
/// Longest question, option or label (characters).
pub const MAX_TEXT: usize = 300;
/// Most votes one option or step holds.
pub const MAX_VOTES: u32 = 1_000_000;

/// What kind of interactive element a frame is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// Pick one of several options.
    #[default]
    Poll,
    /// Place yourself on a scale from one statement to another (an alignment scale).
    Scale,
}

/// A poll or an alignment scale and its results.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Interactive {
    pub kind: Kind,
    pub question: String,
    /// A poll's options; a scale's two end labels (low, high).
    pub options: Vec<String>,
    /// A scale's number of steps.
    #[serde(skip_serializing_if = "is_zero")]
    pub steps: u8,
    /// Votes for each option (a poll) or step (a scale).
    pub votes: Vec<u32>,
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

fn clip(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() || *c == '\n').take(MAX_TEXT).collect()
}

impl Interactive {
    /// A poll with `options` (2–10), no votes yet.
    pub fn poll(question: &str, options: &[String]) -> Result<Interactive, String> {
        if options.len() < 2 || options.len() > MAX_OPTIONS {
            return Err(format!("a poll takes 2 to {MAX_OPTIONS} options"));
        }
        Ok(Interactive::sanitized(Interactive {
            kind: Kind::Poll,
            question: clip(question),
            options: options.iter().map(|o| clip(o)).collect(),
            steps: 0,
            votes: vec![0; options.len()],
        }))
    }

    /// A scale of `steps` (2–10) steps from `low` to `high`, no votes yet.
    pub fn scale(question: &str, low: &str, high: &str, steps: u8) -> Result<Interactive, String> {
        if !(MIN_STEPS..=MAX_STEPS).contains(&steps) {
            return Err(format!("a scale takes {MIN_STEPS} to {MAX_STEPS} steps"));
        }
        Ok(Interactive { kind: Kind::Scale, question: clip(question), options: vec![clip(low), clip(high)], steps, votes: vec![0; steps as usize] })
    }

    /// The number of choices: a poll's options or a scale's steps.
    pub fn choices(&self) -> usize {
        match self.kind {
            Kind::Poll => self.options.len().min(MAX_OPTIONS),
            Kind::Scale => self.steps.clamp(MIN_STEPS, MAX_STEPS) as usize,
        }
    }

    /// Made safe to use whatever a file held: bounded texts and lists, one vote count per choice.
    pub fn sanitized(mut self) -> Interactive {
        self.question = clip(&self.question);
        self.options.truncate(MAX_OPTIONS);
        for o in &mut self.options {
            *o = clip(o);
        }
        if self.kind == Kind::Scale {
            self.steps = self.steps.clamp(MIN_STEPS, MAX_STEPS);
            self.options.resize(2, String::new());
        } else {
            self.steps = 0;
        }
        let n = self.choices();
        self.votes.resize(n, 0);
        for v in &mut self.votes {
            *v = (*v).min(MAX_VOTES);
        }
        self
    }

    /// One vote for choice `i` (0-based).
    pub fn vote(&mut self, i: usize) -> Result<(), String> {
        let n = self.choices();
        self.votes.resize(n, 0);
        let v = self.votes.get_mut(i).ok_or_else(|| format!("no choice {} (there are {n})", i + 1))?;
        *v = v.saturating_add(1).min(MAX_VOTES);
        Ok(())
    }

    pub fn total(&self) -> u64 {
        self.votes.iter().map(|v| *v as u64).sum()
    }

    /// A scale's average step (1-based), `None` without votes.
    pub fn average(&self) -> Option<f64> {
        let t = self.total();
        (t > 0).then(|| self.votes.iter().enumerate().map(|(i, v)| (i as f64 + 1.0) * *v as f64).sum::<f64>() / t as f64)
    }

    /// Each choice's share of the votes, 0..1.
    pub fn shares(&self) -> Vec<f64> {
        let t = self.total();
        self.votes.iter().map(|v| if t == 0 { 0.0 } else { *v as f64 / t as f64 }).collect()
    }
}

/// How the show goes to a prototype link's slide.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProtoLink {
    /// `instant`, `dissolve` or `smartAnimate`.
    pub animation: String,
    pub duration_ms: u32,
}

impl Default for ProtoLink {
    fn default() -> Self {
        ProtoLink { animation: "smartAnimate".into(), duration_ms: 600 }
    }
}

/// The animations a prototype link can use.
pub const PROTO_ANIMATIONS: &[&str] = &["instant", "dissolve", "smartAnimate"];

impl ProtoLink {
    /// The transition (kind, option, seconds) the show plays to the link's slide.
    pub fn transition(&self) -> (&'static str, &'static str, f64) {
        let secs = (self.duration_ms.min(10_000) as f64) / 1000.0;
        match self.animation.as_str() {
            "dissolve" => ("fade", "smoothly", secs),
            "smartAnimate" => ("smartAnimate", "easeInOut", secs),
            _ => ("none", "", 0.0),
        }
    }
}

/// A text run's look in an interactive element.
fn body(text: &str, size: f64, bold: bool, color: SchemeSlot, anchor: Anchor) -> TextBody {
    let props = RunProps { size: Some(size), bold: Some(bold), fill: Some(Fill::solid(ColorRef::scheme(color))), ..Default::default() };
    let paragraphs = text
        .split('\n')
        .map(|line| Paragraph {
            runs: vec![Run { text: line.into(), props: props.clone(), kind: RunKind::Text }],
            end_props: props.clone(),
            props: ParaProps::default(),
            ..Default::default()
        })
        .collect();
    let mut b = TextBody { paragraphs, ..Default::default() };
    b.body.wrap = Some(true);
    b.body.autofit = Some(AutoFit::None);
    b.body.anchor = Some(anchor);
    for inset in [&mut b.body.inset_l, &mut b.body.inset_r, &mut b.body.inset_t, &mut b.body.inset_b] {
        *inset = Some(0.0);
    }
    b
}

fn rect(id: ShapeId, name: &str, x: Xfrm, fill: SchemeSlot) -> Shape {
    Shape {
        id,
        name: name.into(),
        xfrm: Some(x),
        geom: Geom::preset("roundRect"),
        fill: Some(Fill::solid(ColorRef::scheme(fill))),
        line: Some(crate::Line { fill: Some(Fill::None), ..Default::default() }),
        ..Default::default()
    }
}

/// A label's look: size (pt), bold, colour, vertical anchor.
struct Look(f64, bool, SchemeSlot, Anchor);

fn label(id: ShapeId, name: &str, x: Xfrm, text: &str, look: Look) -> Shape {
    let Look(size, bold, color, anchor) = look;
    Shape {
        id,
        name: name.into(),
        xfrm: Some(x),
        text_box: true,
        geom: Geom::preset("rect"),
        fill: Some(Fill::None),
        text: Some(body(text, size, bold, color, anchor)),
        ..Default::default()
    }
}

fn group(id: ShapeId, name: &str, x: Xfrm, children: Vec<Shape>) -> Shape {
    Shape { id, name: name.into(), xfrm: Some(x), kind: ShapeKind::Group { children, child: x }, ..Default::default() }
}

fn finite(x: Xfrm) -> Xfrm {
    let f = |v: f64, d: f64| if v.is_finite() { v } else { d };
    Xfrm {
        x: f(x.x, 0.0),
        y: f(x.y, 0.0),
        w: f(x.w, 400.0).clamp(120.0, 20_000.0),
        h: f(x.h, 300.0).clamp(90.0, 20_000.0),
        rot: 0.0,
        flip_h: false,
        flip_v: false,
    }
}

/// The members of an interactive element in box `b` (slide space): what the frame shows. `id`
/// gives each new shape its id (`None`: no ids left).
pub fn build(i: &Interactive, b: Xfrm, id: &mut dyn FnMut() -> Option<ShapeId>) -> Option<Vec<Shape>> {
    let b = finite(b);
    let pad = (b.w.min(b.h) * 0.05).clamp(8.0, 24.0);
    let (x0, w) = (b.x + pad, b.w - 2.0 * pad);
    let qh = (b.h * 0.18).clamp(24.0, 80.0);
    let qsize = (qh * 0.42).clamp(12.0, 32.0);
    let mut out = vec![label(id()?, "Question", Xfrm::new(x0, b.y + pad, w, qh), &i.question, Look(qsize, true, SchemeSlot::Tx1, Anchor::Top))];
    let top = b.y + pad + qh + pad * 0.5;
    let area = (b.y + b.h - pad - top).max(20.0);
    let shares = i.shares();
    let n = i.choices().max(1);
    match i.kind {
        Kind::Poll => {
            let row = area / n as f64;
            let bar_h = (row * 0.5).max(6.0);
            let size = (row * 0.3).clamp(9.0, 24.0);
            for k in 0..n {
                let y = top + row * k as f64;
                let rx = Xfrm::new(x0, y, w, row);
                let track = Xfrm::new(x0, y + row - bar_h - row * 0.08, w, bar_h);
                let share = shares.get(k).copied().unwrap_or(0.0);
                let votes = i.votes.get(k).copied().unwrap_or(0);
                let text = i.options.get(k).map(String::as_str).unwrap_or("");
                let mut members = vec![rect(id()?, "Track", track, SchemeSlot::Bg2)];
                if votes > 0 {
                    members.push(rect(id()?, "Bar", Xfrm { w: (w * share).max(bar_h), ..track }, SchemeSlot::Accent1));
                }
                let lh = (row - bar_h - row * 0.08).max(8.0);
                members.push(label(id()?, "Label", Xfrm::new(x0, y, w * 0.75, lh), text, Look(size, false, SchemeSlot::Tx1, Anchor::Bottom)));
                let count = format!("{votes} · {}%", (share * 100.0).round() as u32);
                let mut c =
                    label(id()?, "Count", Xfrm::new(x0 + w * 0.75, y, w * 0.25, lh), &count, Look(size, true, SchemeSlot::Tx2, Anchor::Bottom));
                if let Some(t) = c.text.as_mut()
                    && let Some(p) = t.paragraphs.first_mut()
                {
                    p.props.align = Some(crate::text::Align::Right);
                }
                members.push(c);
                out.push(group(id()?, &format!("Option {}", k + 1), rx, members));
            }
        }
        Kind::Scale => {
            let labels_h = (area * 0.16).clamp(14.0, 40.0);
            let size = (labels_h * 0.45).clamp(9.0, 20.0);
            let cols_h = (area - 2.0 * labels_h).max(10.0);
            let col = w / n as f64;
            let max = shares.iter().copied().fold(0.0, f64::max);
            for k in 0..n {
                let x = x0 + col * k as f64;
                let cx = Xfrm::new(x, top, col, cols_h + labels_h);
                let inner = (col * 0.7).max(2.0);
                let bx = x + (col - inner) / 2.0;
                let share = shares.get(k).copied().unwrap_or(0.0);
                let h = if max > 0.0 { (cols_h * share / max).max(if share > 0.0 { 4.0 } else { 0.0 }) } else { 0.0 };
                let mut members = vec![rect(id()?, "Track", Xfrm::new(bx, top, inner, cols_h), SchemeSlot::Bg2)];
                if h > 0.0 {
                    members.push(rect(id()?, "Bar", Xfrm::new(bx, top + cols_h - h, inner, h), SchemeSlot::Accent1));
                }
                members.push(label(
                    id()?,
                    "Number",
                    Xfrm::new(x, top + cols_h, col, labels_h),
                    &format!("{}", k + 1),
                    Look(size, true, SchemeSlot::Tx2, Anchor::Middle),
                ));
                if let Some(t) = members.last_mut().and_then(|m| m.text.as_mut())
                    && let Some(p) = t.paragraphs.first_mut()
                {
                    p.props.align = Some(crate::text::Align::Center);
                }
                out.push(group(id()?, &format!("Step {}", k + 1), cx, members));
            }
            let ly = top + cols_h + labels_h;
            let low = i.options.first().map(String::as_str).unwrap_or("");
            let high = i.options.get(1).map(String::as_str).unwrap_or("");
            out.push(label(id()?, "Low", Xfrm::new(x0, ly, w * 0.35, labels_h), low, Look(size, false, SchemeSlot::Tx1, Anchor::Top)));
            let avg = match i.average() {
                Some(a) => format!("Average {a:.1} · {} votes", i.total()),
                None => "No votes yet".to_string(),
            };
            let mut mid =
                label(id()?, "Average", Xfrm::new(x0 + w * 0.35, ly, w * 0.3, labels_h), &avg, Look(size, true, SchemeSlot::Tx2, Anchor::Top));
            let mut hi =
                label(id()?, "High", Xfrm::new(x0 + w * 0.65, ly, w * 0.35, labels_h), high, Look(size, false, SchemeSlot::Tx1, Anchor::Top));
            for (s, a) in [(&mut mid, crate::text::Align::Center), (&mut hi, crate::text::Align::Right)] {
                if let Some(p) = s.text.as_mut().and_then(|t| t.paragraphs.first_mut()) {
                    p.props.align = Some(a);
                }
            }
            out.push(mid);
            out.push(hi);
        }
    }
    Some(out)
}

/// The choice (0-based) a member named `Option N` or `Step N` stands for.
pub fn choice_of(name: &str) -> Option<usize> {
    let n = name.strip_prefix("Option ").or_else(|| name.strip_prefix("Step "))?;
    n.trim().parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|n| *n < MAX_OPTIONS.max(MAX_STEPS as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids() -> impl FnMut() -> Option<ShapeId> {
        let mut n = 100;
        move || {
            n += 1;
            Some(ShapeId(n))
        }
    }

    #[test]
    fn a_poll_draws_a_row_per_option_inside_its_box() {
        let mut p = Interactive::poll("Q", &["a".into(), "b".into(), "c".into()]).unwrap();
        p.vote(0).unwrap();
        p.vote(0).unwrap();
        p.vote(2).unwrap();
        let b = Xfrm::new(100.0, 50.0, 600.0, 400.0);
        let kids = build(&p, b, &mut ids()).unwrap();
        let rows: Vec<&Shape> = kids.iter().filter(|k| choice_of(&k.name).is_some()).collect();
        assert_eq!(rows.len(), 3);
        let mut inside = true;
        crate::walk(&kids, &mut |s, _| {
            if let Some(x) = s.xfrm {
                inside &= x.x >= b.x - 1e-6 && x.y >= b.y - 1e-6 && x.x + x.w <= b.x + b.w + 1e-6 && x.y + x.h <= b.y + b.h + 1e-6;
            }
        });
        assert!(inside, "every member stays inside the frame");
        let bar = |r: &Shape| r.children().iter().find(|c| c.name == "Bar").and_then(|c| c.xfrm).map(|x| x.w);
        assert!(bar(rows[0]).unwrap() > bar(rows[2]).unwrap());
        assert_eq!(bar(rows[1]), None);
        assert!(p.vote(3).is_err());
    }

    #[test]
    fn a_scale_has_a_column_per_step_and_an_average() {
        let mut s = Interactive::scale("Q", "low", "high", 4).unwrap();
        for k in [0, 3, 3] {
            s.vote(k).unwrap();
        }
        assert_eq!(s.average(), Some(3.0));
        let kids = build(&s, Xfrm::new(0.0, 0.0, 400.0, 300.0), &mut ids()).unwrap();
        assert_eq!(kids.iter().filter(|k| k.name.starts_with("Step ")).count(), 4);
        assert!(kids.iter().any(|k| k.text.as_ref().is_some_and(|t| t.text().starts_with("Average 3.0"))));
        assert!(Interactive::scale("Q", "a", "b", 1).is_err() && Interactive::scale("Q", "a", "b", 11).is_err());
    }

    #[test]
    fn hostile_data_is_made_safe() {
        let wild =
            Interactive { kind: Kind::Scale, question: "x".repeat(10_000), options: vec!["a".into(); 50], steps: 200, votes: vec![u32::MAX; 3] }
                .sanitized();
        assert_eq!((wild.steps, wild.options.len(), wild.votes.len()), (MAX_STEPS, 2, MAX_STEPS as usize));
        assert!(wild.question.chars().count() <= MAX_TEXT && wild.votes.iter().all(|v| *v <= MAX_VOTES));
        let mut ran_out = || None;
        assert!(build(&wild, Xfrm::new(f64::NAN, 0.0, f64::INFINITY, -5.0), &mut ran_out).is_none());
        let kids = build(&wild, Xfrm::new(f64::NAN, 0.0, f64::INFINITY, -5.0), &mut ids()).unwrap();
        crate::walk(&kids, &mut |s, _| assert!(s.xfrm.is_none_or(|x| x.x.is_finite() && x.w.is_finite() && x.w >= 0.0)));
        assert_eq!(choice_of("Option 3"), Some(2));
        assert_eq!(choice_of("Step 0"), None);
        assert_eq!(choice_of("Option 99"), None);
        assert_eq!(ProtoLink { animation: "explode".into(), duration_ms: u32::MAX }.transition(), ("none", "", 0.0));
    }
}
