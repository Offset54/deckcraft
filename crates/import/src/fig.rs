//! Figma design files (`.fig`) as slides, best effort.
//!
//! `craft-fig` reads the container and the binary canvas and maps it onto Figma's REST JSON (the
//! public file format of `GET /v1/files/:key`); this module maps that onto slides:
//!
//! - **Slides:** every top-level frame (also a component, component set or instance) of every page,
//!   in document order, and the frames inside top-level sections. Loose layers on a page are not
//!   slides (warned). The first frame's size sets the slide size: a frame wider than 960 px is
//!   scaled to 960 pt (1920 × 1080 becomes 16:9 at 960 × 540); other frames are scaled to fit.
//! - **Layers:** rectangles (corner radius), ellipses, lines, stars and polygons as preset shapes;
//!   vectors and boolean results as custom geometry from their outlines (`fillGeometry`), else
//!   from their vector network; text as text boxes (characters, font, size, weight, italic,
//!   colour, alignment); groups, frames and instances as groups (a frame's fill as a rectangle
//!   behind its layers). Rotation and flips are kept.
//! - **Paints:** the topmost visible solid fill and stroke; an image fill as a picture; a
//!   gradient as its first stop's colour (warned). Layer opacity multiplies the colour's alpha.
//! - **Not imported:** effects, blend modes, masks, constraints, auto layout settings (layers keep
//!   where auto layout put them), prototyping, variables, comments, FigJam-only layers (warned
//!   once each).

use std::collections::HashMap;

use craft_figma_rest::{Node, NodeType, Paint, PaintType};
use deckcraft_model::text::Align;
use deckcraft_model::{Geom, Rgba, Shape};
use kurbo::{Affine, BezPath, PathEl, Point};

use crate::{Deck, ImportError, Imported, MAX_DEPTH, Result, TextLook};

const WHAT: &str = "Figma";

fn damaged(e: impl std::fmt::Display) -> ImportError {
    ImportError::Damaged(WHAT, e.to_string().chars().take(300).collect())
}

/// Import a `.fig` file (or a bare `canvas.fig`).
pub fn import(bytes: &[u8]) -> Result<Imported> {
    if !craft_fig::is_fig(bytes) {
        return Err(ImportError::NotOurs("Figma (.fig)"));
    }
    let archive = craft_fig::Archive::open(bytes).map_err(damaged)?;
    let packed = archive.canvas.len();
    let (schema, message) = craft_fig::decode_canvas(&archive.canvas).map_err(damaged)?;
    let root = schema.find("Message").ok_or_else(|| damaged("the canvas has no Message definition"))?;
    let msg = schema.decode_message_within(root, &message, craft_fig::value_budget(packed)).map_err(damaged)?;
    let name = archive.file_name.clone().unwrap_or_default();
    let max_nodes = craft_fig::rest::layer_budget(packed);
    let options = craft_fig::rest::Options { max_nodes, ..Default::default() };
    let mapped = craft_fig::rest::to_rest(&msg, &name, &options);
    let networks = mapped.networks;
    let file = craft_figma_rest::File::from_value(mapped.json, max_nodes).map_err(damaged)?;
    let document = file.document.ok_or_else(|| damaged("no document"))?;

    let frames = frames(&document);
    let Some(first) = frames.first() else {
        return Err(ImportError::Empty(WHAT, "no top-level frames"));
    };
    let (w, h) = size(first);
    let scale = if w > 960.0 { 960.0 / w } else { 1.0 };
    let mut deck = Deck::new((w, h), scale);
    if archive.is_board() {
        deck.warn("FigJam board: frames come in as slides, board-only layers as the closest shapes");
    }
    for w in mapped.warnings.iter().take(20) {
        deck.warn(format!("Figma file: {w}"));
    }
    let mut cx = Ctx { archive: &archive, networks: &networks, images: HashMap::new() };
    for frame in frames {
        let fit = deck.fit(size(frame));
        let mut shapes = Vec::new();
        // The frame's own fill is the slide's background; its layers are the slide's shapes.
        let background = visible_solid(frame.fills.as_deref(), 1.0);
        for child in frame.children.iter().flatten() {
            shapes.extend(layer(&mut deck, &mut cx, child, fit, 1));
        }
        if !deck.slide(frame.name.as_deref().unwrap_or("Frame"), shapes, background) {
            break;
        }
    }
    let title = file.name.as_deref().filter(|n| !n.is_empty()).or(archive.file_name.as_deref());
    deck.finish(WHAT, title)
}

struct Ctx<'a, 'b> {
    archive: &'a craft_fig::Archive<'b>,
    networks: &'a [Option<craft_figma_rest::ext::VectorNetwork>],
    /// Image hash → media id (or `None`: missing or unreadable).
    images: HashMap<String, Option<deckcraft_model::MediaId>>,
}

/// The layers that become slides, in order.
fn frames(document: &Node) -> Vec<&Node> {
    let is_frame = |n: &Node| matches!(n.kind, Some(NodeType::Frame | NodeType::Component | NodeType::ComponentSet | NodeType::Instance));
    let mut out = Vec::new();
    for page in document.children.iter().flatten().filter(|p| p.kind == Some(NodeType::Canvas)) {
        for n in page.children.iter().flatten() {
            if is_frame(n) {
                out.push(n);
            } else if n.kind == Some(NodeType::Section) {
                out.extend(n.children.iter().flatten().filter(|c| is_frame(c)));
            }
        }
    }
    out
}

fn size(n: &Node) -> (f64, f64) {
    let s = n.size.unwrap_or_default();
    let ok = |v: f64| if v.is_finite() && v > 0.0 { v } else { 1.0 };
    (ok(s.x), ok(s.y))
}

/// A layer's transform to its parent's space.
fn local(n: &Node) -> Affine {
    match n.relative_transform {
        Some([[a, c, tx], [b, d, ty]]) if [a, b, c, d, tx, ty].iter().all(|v| v.is_finite()) => Affine::new([a, b, c, d, tx, ty]),
        _ => Affine::IDENTITY,
    }
}

/// The uniform scale of `m` (for font sizes and stroke widths).
fn uniform(m: Affine) -> f64 {
    let d = m.determinant().abs().sqrt();
    if d.is_finite() { d } else { 1.0 }
}

fn color(c: &craft_figma_rest::Color, opacity: f64) -> Rgba {
    crate::rgba(c.r, c.g, c.b, c.a * opacity)
}

/// The topmost visible paint of `paints` (Figma lists them bottom to top).
fn top(paints: Option<&[Paint]>) -> Option<&Paint> {
    paints?.iter().rev().find(|p| p.visible != Some(false))
}

fn visible_solid(paints: Option<&[Paint]>, opacity: f64) -> Option<Rgba> {
    let p = top(paints)?;
    let alpha = p.opacity.unwrap_or(1.0) * opacity;
    match &p.kind {
        Some(PaintType::Solid) => p.color.as_ref().map(|c| color(c, alpha)),
        _ => p.gradient_stops.as_ref().and_then(|s| s.first()).map(|s| color(&s.color, alpha)),
    }
}

fn layer(deck: &mut Deck, cx: &mut Ctx<'_, '_>, n: &Node, parent: Affine, depth: usize) -> Vec<Shape> {
    if depth > MAX_DEPTH {
        deck.warn(format!("layers nested deeper than {MAX_DEPTH} were left out"));
        return vec![];
    }
    let m = parent * local(n);
    let (w, h) = n.size.map(|s| (s.x, s.y)).unwrap_or((0.0, 0.0));
    let name = n.name.clone().unwrap_or_default();
    let opacity = n.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
    let Some(xfrm) = crate::placement(m, w.max(0.0), h.max(0.0)) else {
        deck.warn("layers with a broken position were left out");
        return vec![];
    };
    let k = uniform(m);
    let fill = || {
        let paint = top(n.fills.as_deref());
        if paint.is_some_and(|p| {
            matches!(p.kind, Some(PaintType::GradientLinear | PaintType::GradientRadial | PaintType::GradientAngular | PaintType::GradientDiamond))
        }) {
            Some("gradients come in as their first colour")
        } else {
            None
        }
    };
    if let Some(w) = fill() {
        deck.warn(w);
    }
    let solid = visible_solid(n.fills.as_deref(), opacity);
    let stroke = visible_solid(n.strokes.as_deref(), opacity).map(|c| (c, n.stroke_weight.unwrap_or(1.0) * k));
    let kind = n.kind.clone().unwrap_or(NodeType::Other(String::new()));
    let mut out = match kind {
        NodeType::Text => {
            let s = n.style.clone().unwrap_or_default();
            let look = TextLook {
                font: s.font_family.clone(),
                size: s.font_size.map(|v| v * k),
                bold: s.font_weight.is_some_and(|w| w >= 600.0) || s.font_style.as_deref().is_some_and(|f| f.to_ascii_lowercase().contains("bold")),
                italic: s.italic == Some(true) || s.font_style.as_deref().is_some_and(|f| f.to_ascii_lowercase().contains("italic")),
                color: visible_solid(n.fills.as_deref(), opacity),
                align: match s.text_align_horizontal.as_deref() {
                    Some("CENTER") => Some(Align::Center),
                    Some("RIGHT") => Some(Align::Right),
                    Some("JUSTIFIED") => Some(Align::Justify),
                    _ => None,
                },
            };
            let text = n.characters.clone().unwrap_or_default();
            let paragraphs = text.split('\n').take(10_000).map(|line| crate::paragraph(line, &look)).collect();
            let wrap = s.text_auto_resize.as_deref() != Some("WIDTH_AND_HEIGHT");
            crate::text_box(deck, &name, xfrm, paragraphs, wrap).into_iter().collect()
        }
        NodeType::Rectangle | NodeType::Ellipse | NodeType::Star | NodeType::RegularPolygon | NodeType::Line => {
            if let Some(media) = image_fill(deck, cx, n) {
                crate::picture(deck, &name, xfrm, media).into_iter().collect()
            } else {
                let geom = match kind {
                    NodeType::Ellipse => crate::preset("ellipse", vec![]),
                    NodeType::Star => crate::preset("star5", vec![]),
                    NodeType::RegularPolygon => crate::preset("triangle", vec![]),
                    NodeType::Line => crate::preset("line", vec![]),
                    _ => crate::rounded(n.corner_radius.unwrap_or(0.0) * k, xfrm.w, xfrm.h),
                };
                crate::shape(deck, &name, xfrm, geom, solid, stroke).into_iter().collect()
            }
        }
        NodeType::Vector | NodeType::BooleanOperation => match outline(cx, n, w, h, solid.is_some()) {
            Some(geom) => crate::shape(deck, &name, xfrm, geom, solid, stroke).into_iter().collect(),
            None => {
                deck.warn("vectors without an outline come in as their box");
                crate::shape(deck, &name, xfrm, crate::preset("rect", vec![]), solid, stroke).into_iter().collect()
            }
        },
        NodeType::Frame | NodeType::Group | NodeType::Component | NodeType::ComponentSet | NodeType::Instance | NodeType::Section => {
            let mut members = Vec::new();
            if kind != NodeType::Group {
                if let Some(media) = image_fill(deck, cx, n) {
                    members.extend(crate::picture(deck, &format!("{name} fill"), xfrm, media));
                } else if solid.is_some() || stroke.is_some() {
                    let geom = crate::rounded(n.corner_radius.unwrap_or(0.0) * k, xfrm.w, xfrm.h);
                    members.extend(crate::shape(deck, &format!("{name} fill"), xfrm, geom, solid, stroke));
                }
            }
            for c in n.children.iter().flatten() {
                members.extend(layer(deck, cx, c, m, depth + 1));
            }
            if members.len() > 1 { crate::group(deck, &name, members).into_iter().collect() } else { members }
        }
        NodeType::Slice => vec![],
        other => {
            deck.warn(format!("{} layers come in as their box", other.as_str()));
            crate::shape(deck, &name, xfrm, crate::preset("rect", vec![]), solid, stroke).into_iter().collect()
        }
    };
    if n.visible == Some(false) {
        for s in &mut out {
            s.hidden = true;
        }
    }
    out
}

/// A layer's image fill, as a media item.
fn image_fill(deck: &mut Deck, cx: &mut Ctx<'_, '_>, n: &Node) -> Option<deckcraft_model::MediaId> {
    let p = top(n.fills.as_deref())?;
    if p.kind != Some(PaintType::Image) {
        return None;
    }
    let hash = p.image_ref.clone()?;
    if let Some(id) = cx.images.get(&hash) {
        return *id;
    }
    let id = cx.archive.image(&hash).and_then(|bytes| deck.media(&hash, &bytes));
    if id.is_none() {
        deck.warn("image fills whose picture is missing or not PNG, JPEG, GIF or WebP were left out");
    }
    cx.images.insert(hash, id);
    id
}

/// A vector layer's outline as custom geometry in its own `w` × `h` space.
fn outline(cx: &Ctx<'_, '_>, n: &Node, w: f64, h: f64, filled: bool) -> Option<Geom> {
    let mut paths: Vec<(BezPath, bool)> = n
        .fill_geometry
        .iter()
        .flatten()
        .filter_map(|p| p.path.as_deref())
        .take(256)
        .filter_map(|d| BezPath::from_svg(d).ok())
        .map(|b| (b, filled))
        .collect();
    if paths.is_empty() {
        let net = n.vector_network.clone().or_else(|| {
            let i = n.extra.get(craft_figma_rest::ext::VECTOR_NETWORK_REF)?.as_u64()?;
            cx.networks.get(usize::try_from(i).ok()?)?.clone()
        })?;
        paths = network_paths(&net, filled);
    }
    from_bez(w, h, &paths)
}

/// A vector network's regions as closed paths, or its segments as open ones.
fn network_paths(net: &craft_figma_rest::ext::VectorNetwork, filled: bool) -> Vec<(BezPath, bool)> {
    if !net.is_consistent() {
        return vec![];
    }
    let seg = |i: usize, path: &mut BezPath, first: bool| {
        let Some(s) = net.segments.get(i) else { return };
        let (Some(a), Some(b)) = (net.vertices.get(s.a), net.vertices.get(s.b)) else { return };
        let (pa, pb) = (Point::new(a.x, a.y), Point::new(b.x, b.y));
        if first {
            path.move_to(pa);
        }
        path.curve_to(pa + s.ta, pb + s.tb, pb);
    };
    let mut out = Vec::new();
    for region in net.regions.iter().take(256) {
        for lp in region.loops.iter().take(256) {
            let mut p = BezPath::new();
            for (i, s) in lp.iter().take(4096).enumerate() {
                seg(*s, &mut p, i == 0);
            }
            p.close_path();
            out.push((p, filled));
        }
    }
    if out.is_empty() {
        for i in 0..net.segments.len().min(4096) {
            let mut p = BezPath::new();
            seg(i, &mut p, true);
            out.push((p, false));
        }
    }
    out
}

/// Custom geometry from paths in a `w` × `h` space.
fn from_bez(w: f64, h: f64, paths: &[(BezPath, bool)]) -> Option<Geom> {
    let n = |v: f64| if v.is_finite() { (v * 100.0).round() / 100.0 } else { 0.0 };
    let mut out = Vec::new();
    for (path, filled) in paths {
        let mut d = String::new();
        let mut closed = false;
        for el in path.elements().iter().take(16_384) {
            match el {
                PathEl::MoveTo(p) => d.push_str(&format!("M {} {} ", n(p.x), n(p.y))),
                PathEl::LineTo(p) => d.push_str(&format!("L {} {} ", n(p.x), n(p.y))),
                PathEl::QuadTo(a, p) => d.push_str(&format!("Q {} {} {} {} ", n(a.x), n(a.y), n(p.x), n(p.y))),
                PathEl::CurveTo(a, b, p) => d.push_str(&format!("C {} {} {} {} {} {} ", n(a.x), n(a.y), n(b.x), n(b.y), n(p.x), n(p.y))),
                PathEl::ClosePath => {
                    d.push_str("Z ");
                    closed = true;
                }
            }
        }
        if d.is_empty() {
            continue;
        }
        let fill = if *filled && closed { deckcraft_geom::preset::FillMode::Norm } else { deckcraft_geom::preset::FillMode::None };
        out.push(deckcraft_model::CustomPath { w: n(w).max(0.01), h: n(h).max(0.01), d: d.trim_end().to_string(), fill, stroke: true });
    }
    (!out.is_empty()).then_some(Geom::Custom { paths: out })
}
