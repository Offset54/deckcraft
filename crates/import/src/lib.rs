//! Other apps' documents as slides, best effort.
//!
//! - [`fig`]: a Figma design file (`.fig`, or a bare `canvas.fig`): every top-level frame of every
//!   page becomes a slide. Through `craft-fig`, which maps the file onto Figma's REST JSON.
//! - [`idml`]: an InDesign Markup Language package (`.idml`): every page becomes a slide. Through
//!   `craft-idml`.
//!
//! Both build a new presentation on the Blank layout. The first frame or page decides the slide
//! size; each frame or page is scaled to fit its slide and centred. What maps is listed in each
//! module; what doesn't is skipped with a warning in [`Imported::warnings`]. Input is hostile:
//! counts, sizes and depths are bounded, and nothing panics.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod fig;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub mod idml;

use std::collections::HashMap;
use std::sync::Arc;

use deckcraft_model::style::{Fill, Line, PictureFill};
use deckcraft_model::text::{Align, BodyProps, Paragraph, Run, RunProps, TextBody};
use deckcraft_model::{
    Background, ColorRef, CustomPath, Geom, LayoutType, MediaId, MediaItem, Presentation, Rgba, Shape, ShapeId, ShapeKind, Size, Slide, SlideId,
};
use kurbo::{Affine, Point, Rect};

/// Most slides one import makes.
pub const MAX_SLIDES: usize = 1_000;
/// Most shapes on one slide.
pub const MAX_SHAPES: usize = 5_000;
/// Deepest nesting of layers followed.
pub const MAX_DEPTH: usize = 32;
/// Smallest and largest slide side, in points (PowerPoint's 1–56 in).
const SLIDE_SIDE: std::ops::RangeInclusive<f64> = 72.0..=4032.0;
/// Most warnings kept (each different one once).
const MAX_WARNINGS: usize = 100;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("not a {0} file")]
    NotOurs(&'static str),
    #[error("damaged {0} file: {1}")]
    Damaged(&'static str, String),
    #[error("{0}: nothing to import ({1})")]
    Empty(&'static str, &'static str),
}

pub type Result<T> = std::result::Result<T, ImportError>;

/// A presentation made from another app's document.
#[derive(Debug)]
pub struct Imported {
    pub presentation: Presentation,
    /// What was skipped or approximated, each once.
    pub warnings: Vec<String>,
}

/// The formats this crate reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Fig,
    Idml,
}

/// Which format `bytes` are in, if either.
pub fn sniff(bytes: &[u8]) -> Option<Format> {
    if craft_idml::is_idml(bytes) {
        Some(Format::Idml)
    } else if craft_fig::is_fig(bytes) {
        Some(Format::Fig)
    } else {
        None
    }
}

/// Import `bytes` in whichever format they are.
pub fn import(bytes: &[u8]) -> Result<Imported> {
    match sniff(bytes) {
        Some(Format::Fig) => fig::import(bytes),
        Some(Format::Idml) => idml::import(bytes),
        None => Err(ImportError::NotOurs("Figma (.fig) or IDML")),
    }
}

/// The deck being built.
pub(crate) struct Deck {
    p: Presentation,
    layout: deckcraft_model::LayoutId,
    media: HashMap<u64, MediaId>,
    warnings: Vec<String>,
}

impl Deck {
    /// A deck whose slides are `size` (source units) times `scale`, clamped to what a slide can be.
    pub fn new(size: (f64, f64), scale: f64) -> Deck {
        let side = |v: f64| if v.is_finite() { v.clamp(*SLIDE_SIDE.start(), *SLIDE_SIDE.end()) } else { 960.0 };
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let mut p = deckcraft_model::defaults::blank_presentation(Size::new(side(size.0 * scale), side(size.1 * scale)), Default::default(), false);
        p.slides.clear();
        let layout = p
            .masters
            .first()
            .and_then(|m| m.layouts.iter().find(|l| l.kind == LayoutType::Blank).or(m.layouts.first()))
            .map(|l| l.id)
            .unwrap_or_default();
        Deck { p, layout, media: HashMap::new(), warnings: Vec::new() }
    }

    pub fn slide_size(&self) -> (f64, f64) {
        (self.p.slide_size.width, self.p.slide_size.height)
    }

    /// The transform that puts a page or frame of `size` (source units) on a slide: scaled to fit
    /// and centred.
    pub fn fit(&self, size: (f64, f64)) -> Affine {
        let (sw, sh) = self.slide_size();
        let (w, h) = (size.0.max(1e-6), size.1.max(1e-6));
        let k = (sw / w).min(sh / h);
        let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
        Affine::translate(((sw - w * k) / 2.0, (sh - h * k) / 2.0)) * Affine::scale(k)
    }

    pub fn warn(&mut self, w: impl Into<String>) {
        let w = w.into();
        if self.warnings.len() < MAX_WARNINGS && !self.warnings.contains(&w) {
            self.warnings.push(w);
        }
    }

    pub fn id(&mut self) -> Option<ShapeId> {
        self.p.alloc_id().map(ShapeId)
    }

    /// The media item holding `bytes` (one per distinct picture).
    pub fn media(&mut self, name: &str, bytes: &[u8]) -> Option<MediaId> {
        let content_type = image_type(bytes)?;
        let key = fingerprint(bytes);
        if let Some(id) = self.media.get(&key) {
            return Some(*id);
        }
        let id = MediaId(self.p.alloc_id()?);
        self.p.media.push(MediaItem {
            id,
            name: name.chars().take(128).collect(),
            content_type: content_type.into(),
            data: Arc::new(bytes.to_vec()),
            link: None,
        });
        self.media.insert(key, id);
        Some(id)
    }

    /// Add a slide named `name` with `shapes` and a solid background.
    pub fn slide(&mut self, name: &str, shapes: Vec<Shape>, background: Option<Rgba>) -> bool {
        if self.p.slides.len() >= MAX_SLIDES {
            self.warn(format!("only the first {MAX_SLIDES} slides were imported"));
            return false;
        }
        let Some(id) = self.p.alloc_id() else { return false };
        let mut shapes = shapes;
        if shapes.len() > MAX_SHAPES {
            shapes.truncate(MAX_SHAPES);
            self.warn(format!("slides keep at most {MAX_SHAPES} shapes"));
        }
        let slide = Slide {
            id: SlideId(id),
            layout: self.layout,
            name: name.chars().take(256).collect(),
            shapes,
            background: background.map(|c| Background::Fill { fill: Fill::solid(ColorRef::rgb(c)) }),
            show_master_shapes: true,
            ..Default::default()
        };
        self.p.slides.push(Arc::new(slide));
        true
    }

    pub fn finish(self, what: &'static str, title: Option<&str>) -> Result<Imported> {
        let Deck { mut p, warnings, .. } = self;
        if p.slides.is_empty() {
            return Err(ImportError::Empty(what, "no pages or frames"));
        }
        if let Some(t) = title.map(str::trim).filter(|t| !t.is_empty()) {
            p.props.title = t.chars().take(256).collect();
        }
        p.fix_next_id();
        Ok(Imported { presentation: p, warnings })
    }
}

/// A cheap identity for picture bytes (FNV-1a with the length).
fn fingerprint(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ bytes.len() as u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The content type of picture bytes SlideCraft draws, by their signature.
pub(crate) fn image_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// Where a layer of size `(w, h)` (its own units) lands under `m` (its units to slide points):
/// the box, rotation and flip a shape needs. `None` for a degenerate or non-finite placement.
pub(crate) fn placement(m: Affine, w: f64, h: f64) -> Option<deckcraft_model::Xfrm> {
    let [a, b, c, d, _, _] = m.as_coeffs();
    let sx = a.hypot(b);
    let sy = c.hypot(d);
    let center = m * Point::new(w / 2.0, h / 2.0);
    let (w, h) = (w * sx, h * sy);
    let flip = a * d - b * c < 0.0;
    let rot = b.atan2(a).to_degrees();
    let rot = if rot.abs() < 1e-6 { 0.0 } else { rot.rem_euclid(360.0) };
    if ![center.x, center.y, w, h, rot].iter().all(|v| v.is_finite()) || w < 0.0 || h < 0.0 || w > 1e6 || h > 1e6 {
        return None;
    }
    let mut x = deckcraft_model::Xfrm::new(center.x - w / 2.0, center.y - h / 2.0, w, h);
    x.rot = rot;
    x.flip_v = flip;
    Some(x)
}

/// A shape `name` placed at `xfrm` with `geom`, `fill` and `line`.
pub(crate) fn shape(
    deck: &mut Deck,
    name: &str,
    xfrm: deckcraft_model::Xfrm,
    geom: Geom,
    fill: Option<Rgba>,
    line: Option<(Rgba, f64)>,
) -> Option<Shape> {
    Some(Shape {
        id: deck.id()?,
        name: name.chars().take(256).collect(),
        xfrm: Some(xfrm),
        geom,
        fill: Some(fill.map_or(Fill::None, |c| Fill::solid(ColorRef::rgb(c)))),
        line: Some(match line {
            Some((c, w)) if w > 0.0 && w.is_finite() => {
                Line { fill: Some(Fill::solid(ColorRef::rgb(c))), width: Some(w.min(1000.0)), ..Default::default() }
            }
            _ => Line { fill: Some(Fill::None), ..Default::default() },
        }),
        ..Default::default()
    })
}

/// A preset geometry.
pub(crate) fn preset(name: &str, adj: Vec<f64>) -> Geom {
    Geom::Preset { name: name.into(), adj }
}

/// A rounded rectangle of corner `radius` on a `w` × `h` box (or a plain one).
pub(crate) fn rounded(radius: f64, w: f64, h: f64) -> Geom {
    let short = w.min(h);
    if radius > 0.0 && radius.is_finite() && short > 0.0 {
        // roundRect's adjust is the radius over the shorter side, in 1/100 000, at most a half.
        preset("roundRect", vec![(radius / short * 100_000.0).clamp(0.0, 50_000.0).round()])
    } else {
        preset("rect", vec![])
    }
}

/// Custom geometry from sub-paths of points in a `w` × `h` box: each `(closed, [anchor, control
/// out, control in of the next…])` as cubic segments.
pub(crate) fn custom(w: f64, h: f64, paths: &[(bool, Vec<[Point; 3]>)], filled: bool) -> Option<Geom> {
    let mut out = Vec::new();
    let n = |v: f64| if v.is_finite() { (v * 100.0).round() / 100.0 } else { 0.0 };
    for (closed, pts) in paths.iter().take(256) {
        let Some(first) = pts.first() else { continue };
        let mut d = format!("M {} {}", n(first[0].x), n(first[0].y));
        let count = pts.len().min(4096);
        let segs = if *closed { count } else { count.saturating_sub(1) };
        for i in 0..segs {
            let (Some(p), Some(q)) = (pts.get(i), pts.get((i + 1) % count)) else { break };
            // p's control out (p[2]) and q's control in (q[1]).
            d.push_str(&format!(" C {} {} {} {} {} {}", n(p[2].x), n(p[2].y), n(q[1].x), n(q[1].y), n(q[0].x), n(q[0].y)));
        }
        if *closed {
            d.push_str(" Z");
        }
        let fill = if filled && *closed { deckcraft_geom::preset::FillMode::Norm } else { deckcraft_geom::preset::FillMode::None };
        out.push(CustomPath { w: n(w).max(0.01), h: n(h).max(0.01), d, fill, stroke: true });
    }
    (!out.is_empty()).then_some(Geom::Custom { paths: out })
}

/// What text looks like.
#[derive(Clone, Debug, Default)]
pub(crate) struct TextLook {
    pub font: Option<String>,
    pub size: Option<f64>,
    pub bold: bool,
    pub italic: bool,
    pub color: Option<Rgba>,
    pub align: Option<Align>,
}

/// A paragraph of `text` in `look`.
pub(crate) fn paragraph(text: &str, look: &TextLook) -> Paragraph {
    let props = RunProps {
        font: look.font.clone().filter(|f| !f.trim().is_empty()).map(|f| f.chars().take(128).collect()),
        size: look.size.filter(|s| s.is_finite()).map(|s| s.clamp(1.0, 4000.0)),
        bold: look.bold.then_some(true),
        italic: look.italic.then_some(true),
        fill: look.color.map(|c| Fill::solid(ColorRef::rgb(c))),
        ..Default::default()
    };
    let mut p = Paragraph::default();
    p.props.align = look.align;
    if !text.is_empty() {
        p.runs.push(Run::with(text.chars().take(100_000).collect::<String>(), props.clone()));
    }
    p.end_props = props;
    p
}

/// A text box `name` at `xfrm` holding `paragraphs`, with no insets so the text sits where it did.
pub(crate) fn text_box(deck: &mut Deck, name: &str, xfrm: deckcraft_model::Xfrm, paragraphs: Vec<Paragraph>, wrap: bool) -> Option<Shape> {
    let mut s = shape(deck, name, xfrm, preset("rect", vec![]), None, None)?;
    s.text_box = true;
    s.text = Some(TextBody {
        body: BodyProps { inset_l: Some(0.0), inset_t: Some(0.0), inset_r: Some(0.0), inset_b: Some(0.0), wrap: Some(wrap), ..Default::default() },
        paragraphs: if paragraphs.is_empty() { vec![Paragraph::default()] } else { paragraphs },
        ..Default::default()
    });
    Some(s)
}

/// A picture `name` at `xfrm` showing media `media`.
pub(crate) fn picture(deck: &mut Deck, name: &str, xfrm: deckcraft_model::Xfrm, media: MediaId) -> Option<Shape> {
    Some(Shape {
        id: deck.id()?,
        name: name.chars().take(256).collect(),
        xfrm: Some(xfrm),
        kind: ShapeKind::Picture { fill: PictureFill { media, ..Default::default() } },
        ..Default::default()
    })
}

/// A group `name` of `children` (already in slide space): its box and child space are their
/// bounds, as SlideCraft keeps groups.
pub(crate) fn group(deck: &mut Deck, name: &str, children: Vec<Shape>) -> Option<Shape> {
    let bounds = children.iter().filter_map(|c| c.xfrm).map(|x| Rect::new(x.x, x.y, x.x + x.w, x.y + x.h)).reduce(|a, b| a.union(b))?;
    let x = deckcraft_model::Xfrm::new(bounds.x0, bounds.y0, bounds.width(), bounds.height());
    Some(Shape {
        id: deck.id()?,
        name: name.chars().take(256).collect(),
        xfrm: Some(x),
        kind: ShapeKind::Group { children, child: x },
        ..Default::default()
    })
}

/// A colour from 0–1 channels and an opacity.
pub(crate) fn rgba(r: f64, g: f64, b: f64, a: f64) -> Rgba {
    let c = |v: f64| if v.is_finite() { (v.clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
    Rgba::rgba(c(r), c(g), c(b), c(a))
}

#[cfg(test)]
mod fig_tests;
#[cfg(test)]
mod idml_tests;
