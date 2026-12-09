//! SlideCraft's own markup in `.pptx`: the settings PowerPoint has no markup for, carried in
//! extension lists PowerPoint keeps and ignores. The element names, URIs and namespace are the
//! ones SlideCraft has written since Phase 2, so files saved before the move to craft-pptx open
//! with everything.
//!
//! craft-pptx (with SlideCraft's craft-libs fork, `docs/fork-patches.md`) keeps unknown `a:ext`
//! children of `a:pPr`, `a:rPr`, `a:tblPr` and `p:cNvPr`, and unknown `p:ext` children of slides,
//! layouts, masters and the presentation, in `raw_ext`. This module is the app's side of that:
//!
//! - paragraphs, runs and tables go through `crate::convert`'s hooks ([`para_ext_to`],
//!   [`run_ext_to`], [`table_ext_to`] and their `_from`s);
//! - shapes, slides, layouts, masters and the presentation go through the model's own `raw_ext`:
//!   [`prepare`] adds SlideCraft's extensions before conversion, and [`restore`] takes them out
//!   after it and puts the settings back;
//! - Recent Colors (`p:clrMru`) and the talk target (`sc:talkTarget`) live in `presProps.xml`,
//!   which craft-pptx doesn't keep: [`patch_pres_props`] writes them into the saved package and
//!   [`read_pres_props`] reads them from the bytes.
//!
//! Two writer steps are app policy and happen in [`prepare`]: a frame's own box is written as a
//! background rectangle (its first member, dropped on reading), and an editable boolean is
//! written as one shape with its result outline (its operands ride in the extension).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use deckcraft_model::table::ColumnFormat;
use deckcraft_model::text::{Composer, ParaProps, RunProps};
use deckcraft_model::{BaselineGrid, Comment, Fill, Presentation, Rgba, Shape, ShapeId, ShapeKind, Slide, Table, TextWrap};

use crate::canvas_ext::CanvasExt;
use crate::xml::{El, Node};

/// SlideCraft's namespace.
pub const NS_SC: &str = "https://github.com/Offset54/deckcraft/ns/slidecraft/2026/main";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
/// `a:pPr` paragraph typography (`sc:typography`).
pub const EXT_TYPOGRAPHY: &str = "{60126004-4CC5-4FBA-82AA-1248CB7A995C}";
/// `a:rPr` character style (`sc:run/@style`).
pub const EXT_RUN: &str = "{9E1D3C51-6B7A-4F0E-9D52-2A8C4E7B1F36}";
/// Slide, layout and master baseline grid (`sc:baselineGrid`).
pub const EXT_GRID: &str = "{5B8E2D7A-91C4-4E36-A0F1-3D6C8B72E954}";
/// `p:cNvPr` threaded text box (`sc:thread/@next`, `@joined`).
pub const EXT_THREAD: &str = "{2F6A9C14-7D3B-4E85-B1C9-0A4E6D8F3B27}";
/// `p:cNvPr` text wrap (`sc:wrap/@margin`).
pub const EXT_WRAP: &str = "{8D41B7E2-6C95-4A3F-92D8-E15B07C4A6F9}";
/// `a:tblPr` column formats and header style (`sc:columns`).
pub const EXT_COLUMNS: &str = "{B3E9045C-2A71-4D8E-9F36-58C1A7D20E4B}";
/// `p:cNvPr` canvas data (`sc:canvas/@data`, JSON; [`CanvasExt`]).
pub const EXT_CANVAS: &str = "{A275C282-5F6D-4905-AC4E-FC5CB7D810DB}";
/// Slide variable modes and grid style (`sc:modes/@data`, `@gridStyle`).
pub const EXT_MODES: &str = "{E8B05D2C-71A4-4F3E-B96D-0C27A85F14D9}";
/// Slide transition PowerPoint shows as another (`sc:transition/@kind`, `@option`).
pub const EXT_TRANSITION: &str = "{3C9E6B1A-58D2-4F07-A6B4-E2917D0C5F83}";
/// Slide comment pins (`sc:commentPins/@data`, JSON `[[thread, shape id, u, v], …]`).
pub const EXT_COMMENT_PINS: &str = "{4A1F7C3E-9B62-4D58-8E07-C5D3A2B19F64}";
/// `p:showPr` talk target (`sc:talkTarget/@secs`).
pub const EXT_TALK: &str = "{6E0B3F92-4D7C-48A1-B5E3-9C21F7A04D68}";
/// Presentation design system (`sc:design`, JSON text).
pub const EXT_DESIGN: &str = "{7D3A61F0-2C84-4B9E-A5D7-93E1F6C0B482}";
/// Presentation text styles (`sc:textStyles`, JSON text).
pub const EXT_TEXT_STYLES: &str = "{C4A7F2E8-3B5D-4A19-8E6C-71D0B9F45A23}";

/// Largest kept extension list this module parses (bytes); a bigger one is left as it is.
const MAX_RAW: usize = 8 * 1024 * 1024;
/// Deepest shape tree walked.
const MAX_DEPTH: usize = 64;

// ---------------------------------------------------------------------------
// XML helpers
// ---------------------------------------------------------------------------

fn esc_attr(v: &str) -> String {
    let mut s = String::new();
    craft_xml::push_esc_attr(&mut s, v);
    s
}

fn esc_text(v: &str) -> String {
    let mut s = String::new();
    craft_xml::push_esc(&mut s, v);
    s
}

/// `<pfx:ext uri="…">inner</pfx:ext>`. The part's root declares `a:` and `p:`; SlideCraft's own
/// elements declare `sc:` themselves.
fn ext(pfx: &str, uri: &str, inner: &str) -> String {
    format!(r#"<{pfx}:ext uri="{uri}">{inner}</{pfx}:ext>"#)
}

/// `<sc:name k="v" …/>`.
fn sc_empty(name: &str, attrs: &[(&str, String)]) -> String {
    let mut s = format!(r#"<sc:{name} xmlns:sc="{NS_SC}""#);
    for (k, v) in attrs {
        s.push_str(&format!(r#" {k}="{}""#, esc_attr(v)));
    }
    s.push_str("/>");
    s
}

/// `<sc:name>text</sc:name>`.
fn sc_text(name: &str, text: &str) -> String {
    format!(r#"<sc:{name} xmlns:sc="{NS_SC}">{}</sc:{name}>"#, esc_text(text))
}

fn text_of(e: &El) -> String {
    e.children
        .iter()
        .map(|n| match n {
            Node::Text(t) => t.as_str(),
            Node::El(_) => "",
        })
        .collect()
}

/// The `ext` elements of a kept extension list.
fn exts(raw: Option<&str>) -> Vec<El> {
    let Some(raw) = raw.filter(|r| !r.trim().is_empty() && r.len() <= MAX_RAW) else { return Vec::new() };
    let wrapped = format!(r#"<x xmlns:a="{NS_A}" xmlns:p="{NS_P}" xmlns:sc="{NS_SC}">{raw}</x>"#);
    crate::xml::parse(wrapped.as_bytes()).map(|d| d.root.elements().filter(|e| e.is("ext")).cloned().collect()).unwrap_or_default()
}

/// The child named `name` of the extension with `uri`.
fn ours<'a>(list: &'a [El], uri: &str, name: &str) -> Option<&'a El> {
    list.iter().find(|e| e.attr("uri") == Some(uri)).and_then(|e| e.child(name))
}

/// `raw` without SlideCraft's extensions (the reader puts their settings back on the model).
fn without(raw: Option<String>, uris: &[&str]) -> Option<String> {
    let r = raw.as_deref()?;
    if !uris.iter().any(|u| r.contains(u)) {
        return raw;
    }
    if r.len() > MAX_RAW {
        return raw;
    }
    let kept: String = exts(Some(r)).iter().filter(|e| !e.attr("uri").is_some_and(|u| uris.contains(&u))).map(El::to_xml).collect();
    (!kept.is_empty()).then_some(kept)
}

/// `raw` followed by `more` (nothing to add leaves it as it is).
fn with(raw: Option<String>, more: String) -> Option<String> {
    if more.is_empty() {
        return raw;
    }
    Some(raw.unwrap_or_default() + &more)
}

fn num(v: f64) -> String {
    if v.is_finite() { format!("{v}") } else { "0".into() }
}

fn f64_attr(e: &El, k: &str) -> Option<f64> {
    e.attr(k).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite())
}

fn u32_attr(e: &El, k: &str) -> Option<u32> {
    e.attr(k).and_then(|v| v.trim().parse::<u32>().ok())
}

fn bool_attr(e: &El, k: &str) -> Option<bool> {
    match e.attr(k)?.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

fn bool_str(b: bool) -> String {
    if b { "1".into() } else { "0".into() }
}

// ---------------------------------------------------------------------------
// Paragraphs, runs and tables (through `crate::convert`)
// ---------------------------------------------------------------------------

/// `a:pPr`'s SlideCraft typography: the composer, hyphenation, optical margin, grid snap, style
/// and column-derived marks. PowerPoint breaks the lines its own way.
pub fn para_ext_to(p: &ParaProps) -> Option<String> {
    let has = p.composer.is_some()
        || p.hyphenate.is_some()
        || p.optical_margin.is_some()
        || p.style.is_some()
        || p.snap_to_grid.is_some()
        || p.column_derived != 0;
    if !has {
        return None;
    }
    let mut a: Vec<(&str, String)> = Vec::new();
    if let Some(s) = &p.style {
        a.push(("style", s.clone()));
    }
    if let Some(c) = p.composer {
        a.push(("composer", c.as_str().to_string()));
    }
    for (k, v) in [("hyphenate", p.hyphenate), ("opticalMargin", p.optical_margin), ("snapToGrid", p.snap_to_grid)] {
        if let Some(v) = v {
            a.push((k, bool_str(v)));
        }
    }
    if p.column_derived != 0 {
        a.push(("colDerived", p.column_derived.to_string()));
    }
    Some(ext("a", EXT_TYPOGRAPHY, &sc_empty("typography", &a)))
}

/// The SlideCraft fields of a paragraph read from `a:pPr`'s kept extensions; the rest default.
pub fn para_ext_from(raw: Option<&str>) -> ParaProps {
    let list = exts(raw);
    let Some(t) = ours(&list, EXT_TYPOGRAPHY, "typography") else { return ParaProps::default() };
    ParaProps {
        style: t.attr("style").filter(|id| deckcraft_model::text_style::valid_id(id)).map(String::from),
        composer: t.attr("composer").and_then(Composer::parse),
        hyphenate: bool_attr(t, "hyphenate"),
        optical_margin: bool_attr(t, "opticalMargin"),
        snap_to_grid: bool_attr(t, "snapToGrid"),
        column_derived: u32_attr(t, "colDerived").map_or(0, |v| (v & 3) as u8),
        ..ParaProps::default()
    }
}

/// `a:rPr`'s SlideCraft character style id; the style's settings are written as direct formatting.
pub fn run_ext_to(r: &RunProps) -> Option<Arc<str>> {
    let id = r.style.as_deref()?;
    Some(Arc::from(ext("a", EXT_RUN, &sc_empty("run", &[("style", id.to_string())]))))
}

/// A run's SlideCraft character style id, from `a:rPr`'s kept extensions.
pub fn run_ext_from(raw: Option<&str>) -> Option<String> {
    let list = exts(raw);
    ours(&list, EXT_RUN, "run").and_then(|r| r.attr("style")).filter(|id| deckcraft_model::text_style::valid_id(id)).map(String::from)
}

/// `a:tblPr`'s SlideCraft column formats and header style; the cells carry them flattened too.
pub fn table_ext_to(t: &Table) -> Option<String> {
    if !t.has_column_formats() {
        return None;
    }
    let mut cols = String::new();
    for (i, f) in t.col_formats.iter().enumerate().filter(|(_, f)| !f.is_empty()) {
        let mut a: Vec<(&str, String)> = vec![("i", i.to_string())];
        if let Some(al) = f.align {
            a.push(("align", al.xml().to_string()));
        }
        if f.decimal {
            a.push(("decimal", "1".into()));
        }
        if let Some(s) = &f.style {
            a.push(("style", s.clone()));
        }
        let mut e = String::from("<sc:col");
        for (k, v) in a {
            e.push_str(&format!(r#" {k}="{}""#, esc_attr(&v)));
        }
        e.push_str("/>");
        cols.push_str(&e);
    }
    let header = t.header_style.as_deref().map(|h| format!(r#" header="{}""#, esc_attr(h))).unwrap_or_default();
    Some(ext("a", EXT_COLUMNS, &format!(r#"<sc:columns xmlns:sc="{NS_SC}"{header}>{cols}</sc:columns>"#)))
}

/// A table's SlideCraft column formats and header style, from `a:tblPr`'s kept extensions.
pub fn table_ext_from(raw: Option<&str>) -> (Vec<ColumnFormat>, Option<String>) {
    let list = exts(raw);
    let Some(cols) = ours(&list, EXT_COLUMNS, "columns") else { return (Vec::new(), None) };
    let id = |v: Option<&str>| v.filter(|v| deckcraft_model::text_style::valid_id(v)).map(String::from);
    let mut formats: Vec<ColumnFormat> = Vec::new();
    for c in cols.children_named("col").take(1000) {
        let Some(i) = u32_attr(c, "i").map(|i| i as usize).filter(|i| *i < 1000) else { continue };
        if formats.len() <= i {
            formats.resize_with(i + 1, Default::default);
        }
        if let Some(f) = formats.get_mut(i) {
            f.align = c.attr("align").and_then(deckcraft_model::text::Align::from_xml);
            f.decimal = bool_attr(c, "decimal").unwrap_or(false);
            f.style = id(c.attr("style"));
        }
    }
    (formats, id(cols.attr("header")))
}

// ---------------------------------------------------------------------------
// Export: before conversion
// ---------------------------------------------------------------------------

/// The presentation as craft-pptx should write it: text styles flattened, frames and booleans
/// arranged for PowerPoint, and SlideCraft's settings in the extension lists.
pub fn prepare(p: &Presentation, thread_joined: &HashSet<ShapeId>) -> Presentation {
    let mut q = deckcraft_model::text_style::flatten_deck(p).unwrap_or_else(|| p.clone());
    for s in q.slides.iter_mut() {
        let s = Arc::make_mut(s);
        prepare_slide(s, thread_joined);
    }
    for m in q.masters.iter_mut() {
        let m = Arc::make_mut(m);
        let mut next = next_id(&m.shapes);
        m.shapes = prepare_shapes(&m.shapes, &tree_ids(&m.shapes), thread_joined, &mut next, 0);
        m.raw_ext = with(m.raw_ext.take(), grid_xml(m.baseline_grid));
        for l in m.layouts.iter_mut() {
            let mut next = next_id(&l.shapes);
            l.shapes = prepare_shapes(&l.shapes, &tree_ids(&l.shapes), thread_joined, &mut next, 0);
            l.raw_ext = with(l.raw_ext.take(), grid_xml(l.baseline_grid));
        }
    }
    let mut more = String::new();
    if let Some(json) = q.design.as_deref().filter(|d| !d.is_empty()).and_then(|d| serde_json::to_string(d).ok()) {
        more.push_str(&ext("p", EXT_DESIGN, &sc_text("design", &json)));
    }
    if let Some(json) = deckcraft_model::text_style::to_json(&q.text_styles) {
        more.push_str(&ext("p", EXT_TEXT_STYLES, &sc_text("textStyles", &json)));
    }
    q.raw_ext = with(q.raw_ext.take(), more);
    q
}

fn prepare_slide(s: &mut Slide, joined: &HashSet<ShapeId>) {
    let ids = tree_ids(&s.shapes);
    let mut next = next_id(&s.shapes);
    s.shapes = prepare_shapes(&s.shapes, &ids, joined, &mut next, 0);
    let mut more = grid_xml(s.baseline_grid);
    if !s.modes.is_empty() || s.grid_style.is_some() {
        let mut a = vec![("data", serde_json::to_string(&s.modes).unwrap_or_default())];
        if let Some(g) = s.grid_style {
            a.push(("gridStyle", g.to_string()));
        }
        more.push_str(&ext("p", EXT_MODES, &sc_empty("modes", &a)));
    }
    // Smart Animate: PowerPoint sees Morph (Objects); the extension carries the kind back.
    if let Some(t) = s.transition.as_mut().filter(|t| t.kind == "smartAnimate") {
        more.push_str(&ext("p", EXT_TRANSITION, &sc_empty("transition", &[("kind", t.kind.clone()), ("option", t.option.clone())])));
        t.kind = "morph".into();
        t.option = "objects".into();
    }
    let pins: Vec<(usize, u32, f64, f64)> = s
        .comments
        .iter()
        .take(10_000)
        .enumerate()
        .filter_map(|(i, c)| {
            let (id, [u, v]) = (c.shape?, c.anchor?);
            (u.is_finite() && v.is_finite() && ids.contains(&id)).then_some((i, id.0, u, v))
        })
        .collect();
    if !pins.is_empty() {
        more.push_str(&ext("p", EXT_COMMENT_PINS, &sc_empty("commentPins", &[("data", serde_json::to_string(&pins).unwrap_or_default())])));
    }
    s.raw_ext = with(s.raw_ext.take(), more);
}

fn grid_xml(g: Option<BaselineGrid>) -> String {
    let Some(g) = g else { return String::new() };
    let n = |v: f64| if v.is_finite() { v.clamp(0.0, 10_000.0) } else { 0.0 };
    ext("p", EXT_GRID, &sc_empty("baselineGrid", &[("increment", num(n(g.increment))), ("offset", num(n(g.offset)))]))
}

fn tree_ids(shapes: &[Shape]) -> HashSet<ShapeId> {
    let mut ids = HashSet::new();
    deckcraft_model::walk(shapes, &mut |s, _| {
        ids.insert(s.id);
    });
    ids
}

fn next_id(shapes: &[Shape]) -> u32 {
    let mut max = 1u32;
    deckcraft_model::walk(shapes, &mut |s, _| max = max.max(s.id.0));
    max.saturating_add(1)
}

fn prepare_shapes(list: &[Shape], ids: &HashSet<ShapeId>, joined: &HashSet<ShapeId>, next: &mut u32, depth: usize) -> Vec<Shape> {
    if depth > MAX_DEPTH {
        return list.to_vec();
    }
    let mut out = Vec::with_capacity(list.len());
    for s in list {
        match &s.kind {
            // An editable boolean: PowerPoint gets the result as one shape; the operands ride in
            // its extension.
            ShapeKind::Group { children, .. } if s.boolean.is_some() => {
                let mut flat = Shape { kind: ShapeKind::Shape, ..s.clone() };
                flat.raw_ext = with(flat.raw_ext.take(), shape_exts(s, Some(children), ids, joined));
                out.push(flat);
            }
            ShapeKind::Group { children, child } => {
                let mut g = s.clone();
                let mut kids = prepare_shapes(children, ids, joined, next, depth + 1);
                // A frame: its own box, drawn for PowerPoint as a first member.
                if let (Some(fr), Some(x)) = (s.frame, s.xfrm) {
                    let mut bg = frame_background(s, &x, &fr);
                    bg.id = ShapeId(*next);
                    *next = next.saturating_add(1);
                    let mark = CanvasExt { frame_background: true, ..Default::default() };
                    if let Some(json) = mark.to_json() {
                        bg.raw_ext = Some(ext("a", EXT_CANVAS, &sc_empty("canvas", &[("data", json)])));
                    }
                    kids.insert(0, bg);
                }
                g.kind = ShapeKind::Group { children: kids, child: *child };
                g.raw_ext = with(g.raw_ext.take(), shape_exts(s, None, ids, joined));
                out.push(g);
            }
            _ => {
                let mut c = s.clone();
                c.raw_ext = with(c.raw_ext.take(), shape_exts(s, None, ids, joined));
                out.push(c);
            }
        }
    }
    out
}

/// `p:cNvPr`'s SlideCraft extensions for `s`: threaded text, text wrap and canvas data.
fn shape_exts(s: &Shape, operands: Option<&[Shape]>, ids: &HashSet<ShapeId>, joined: &HashSet<ShapeId>) -> String {
    let mut out = String::new();
    let next = s.thread_next.filter(|n| ids.contains(n));
    let is_joined = joined.contains(&s.id);
    if next.is_some() || is_joined {
        let mut a = Vec::new();
        if let Some(n) = next {
            a.push(("next", n.0.to_string()));
        }
        if is_joined {
            a.push(("joined", "1".to_string()));
        }
        out.push_str(&ext("a", EXT_THREAD, &sc_empty("thread", &a)));
    }
    if let Some(w) = s.text_wrap {
        out.push_str(&ext("a", EXT_WRAP, &sc_empty("wrap", &[("margin", num(w.margin()))])));
    }
    if let Some(json) = CanvasExt::of(s, operands).and_then(|e| e.to_json()) {
        out.push_str(&ext("a", EXT_CANVAS, &sc_empty("canvas", &[("data", json)])));
    }
    out
}

/// The rectangle a SlideCraft frame draws behind its members (as the renderer's
/// `frame_background`, which this crate can't use: the layering keeps it off `render`).
fn frame_background(s: &Shape, x: &deckcraft_geom::Xfrm, fr: &deckcraft_model::canvas::Frame) -> Shape {
    let r = fr.radius(x.w, x.h);
    let short = x.w.abs().min(x.h.abs());
    let geom = if r > 0.0 && short > 0.0 {
        deckcraft_model::Geom::Preset { name: "roundRect".into(), adj: vec![(r / short * 100_000.0).clamp(0.0, 50_000.0)] }
    } else {
        deckcraft_model::Geom::preset("rect")
    };
    let fill = match &s.fill {
        Some(Fill::Group) | None => Some(Fill::None),
        Some(f) => Some(f.clone()),
    };
    let line = Some(s.line.clone().unwrap_or(deckcraft_model::style::Line { fill: Some(Fill::None), ..Default::default() }));
    Shape { name: format!("{} background", s.name), xfrm: Some(*x), geom, fill, line, effects: s.effects.clone(), ..Default::default() }
}

// ---------------------------------------------------------------------------
// Import: after conversion
// ---------------------------------------------------------------------------

const SLIDE_URIS: [&str; 4] = [EXT_GRID, EXT_MODES, EXT_TRANSITION, EXT_COMMENT_PINS];
const SHAPE_URIS: [&str; 3] = [EXT_THREAD, EXT_WRAP, EXT_CANVAS];

/// SlideCraft's settings back onto a presentation craft-pptx read, and its extensions out of the
/// kept lists. `bytes` is the package, for `presProps.xml`.
pub fn restore(p: &mut Presentation, bytes: &[u8]) {
    let list = exts(p.raw_ext.as_deref());
    if let Some(json) = ours(&list, EXT_TEXT_STYLES, "textStyles").map(text_of) {
        p.text_styles = deckcraft_model::text_style::from_json(&json);
    }
    // The engine cleans the design system on open (`DesignSystem::sanitize`).
    if let Some(json) = ours(&list, EXT_DESIGN, "design").map(text_of).filter(|j| j.len() <= crate::canvas_ext::MAX_LEN)
        && let Ok(d) = serde_json::from_str::<deckcraft_model::variables::DesignSystem>(&json)
    {
        p.design = Some(Arc::new(d));
    }
    p.raw_ext = without(p.raw_ext.take(), &[EXT_TEXT_STYLES, EXT_DESIGN]);
    let mut alloc = IdAlloc::of(p);
    // craft-pptx keeps no extension list of a slide when one of its extensions holds a
    // relationship id, which a slide with modern comments always has (`p188:commentRel`), so
    // the slides' own lists are read from the package as well.
    let from_package = slide_ext_lists(bytes).filter(|l| l.len() == p.slides.len());
    for i in 0..p.slides.len() {
        let Some(s) = p.slides.get_mut(i) else { continue };
        let fallback = from_package.as_ref().and_then(|l| l.get(i)).map(Vec::as_slice).unwrap_or(&[]);
        restore_slide(Arc::make_mut(s), fallback, &mut alloc);
    }
    for m in p.masters.iter_mut() {
        let m = Arc::make_mut(m);
        restore_shapes(&mut m.shapes, &mut alloc);
        m.baseline_grid = grid_from(&exts(m.raw_ext.as_deref()));
        m.raw_ext = without(m.raw_ext.take(), &[EXT_GRID]);
        for l in m.layouts.iter_mut() {
            restore_shapes(&mut l.shapes, &mut alloc);
            l.baseline_grid = grid_from(&exts(l.raw_ext.as_deref()));
            l.raw_ext = without(l.raw_ext.take(), &[EXT_GRID]);
        }
    }
    alloc.finish(p);
    // Text the writer flattened from SlideCraft styles gives the formatting back to its styles.
    deckcraft_model::text_style::unflatten_deck(p);
    read_pres_props(p, bytes);
}

/// Fresh shape ids for operands that come back from an extension (their saved ids may be taken).
struct IdAlloc {
    next: u32,
}

impl IdAlloc {
    fn of(p: &Presentation) -> Self {
        let mut max = 1u32;
        let mut see = |shapes: &[Shape]| deckcraft_model::walk(shapes, &mut |s, _| max = max.max(s.id.0));
        for s in &p.slides {
            see(&s.shapes);
        }
        for m in &p.masters {
            see(&m.shapes);
            for l in &m.layouts {
                see(&l.shapes);
            }
        }
        IdAlloc { next: max.max(p.next_id).saturating_add(1) }
    }

    fn alloc(&mut self) -> ShapeId {
        let id = ShapeId(self.next);
        self.next = self.next.saturating_add(1);
        id
    }

    fn finish(self, p: &mut Presentation) {
        p.next_id = p.next_id.max(self.next);
    }
}

fn restore_slide(s: &mut Slide, from_package: &[El], alloc: &mut IdAlloc) {
    let mut list = exts(s.raw_ext.as_deref());
    if !list.iter().any(|e| e.attr("uri").is_some_and(|u| SLIDE_URIS.contains(&u))) {
        list = from_package.iter().filter(|e| e.attr("uri").is_some_and(|u| SLIDE_URIS.contains(&u))).cloned().collect();
    }
    s.baseline_grid = grid_from(&list);
    if let Some(m) = ours(&list, EXT_MODES, "modes") {
        let data = m.attr("data").filter(|d| d.len() <= 64 * 1024);
        let mut v: Vec<(u32, u32)> = data.and_then(|d| serde_json::from_str(d).ok()).unwrap_or_default();
        v.truncate(256);
        s.modes = v;
        s.grid_style = u32_attr(m, "gridStyle");
    }
    // Smart Animate rides on a Morph transition; a Morph PowerPoint changed to something else
    // stays what PowerPoint made it.
    if let Some(sc) = ours(&list, EXT_TRANSITION, "transition")
        && sc.attr("kind") == Some("smartAnimate")
        && let Some(t) = s.transition.as_mut().filter(|t| t.kind == "morph")
    {
        let option = sc.attr("option").unwrap_or("");
        let known = deckcraft_model::anim::TRANSITIONS.iter().find(|x| x.0 == "smartAnimate").is_some_and(|x| x.4.contains(&option));
        t.kind = "smartAnimate".into();
        t.option = if known { option.to_string() } else { "easeInOut".into() };
    }
    let pins: Vec<(usize, u32, f64, f64)> = ours(&list, EXT_COMMENT_PINS, "commentPins")
        .and_then(|m| m.attr("data"))
        .filter(|d| d.len() <= 1024 * 1024)
        .and_then(|d| serde_json::from_str(d).ok())
        .unwrap_or_default();
    s.raw_ext = without(s.raw_ext.take(), &SLIDE_URIS);
    restore_shapes(&mut s.shapes, alloc);
    let ids = tree_ids(&s.shapes);
    for (thread, id, u, v) in pins.into_iter().take(10_000) {
        let m = Comment::MAX_ANCHOR;
        let id = ShapeId(id);
        if !(u.is_finite() && v.is_finite()) || !ids.contains(&id) {
            continue;
        }
        if let Some(c) = s.comments.get_mut(thread) {
            c.shape = Some(id);
            c.anchor = Some([u.clamp(-m, m), v.clamp(-m, m)]);
        }
    }
}

/// Each slide's `p:extLst` children, in the presentation's slide order (`None` when the package
/// can't be read that way).
fn slide_ext_lists(bytes: &[u8]) -> Option<Vec<Vec<El>>> {
    let pkg = craft_opc::Package::open(bytes, &craft_pptx::LIMITS).ok()?;
    let pres_path = pkg.rels("").first("officeDocument").map(|r| r.target.clone()).unwrap_or_else(|| "ppt/presentation.xml".into());
    let rels = pkg.rels(&pres_path);
    let pres = crate::xml::parse(pkg.get(&pres_path)?).ok()?;
    let list = pres.root.child("sldIdLst")?;
    let mut out = Vec::new();
    for id in list.children_named("sldId").take(10_000) {
        let exts = id
            .attr("r:id")
            .and_then(|rid| rels.target(rid))
            .and_then(|t| pkg.get(t))
            .and_then(|b| crate::xml::parse(b).ok())
            .and_then(|d| d.root.child("extLst").map(|l| l.children_named("ext").cloned().collect()))
            .unwrap_or_default();
        out.push(exts);
    }
    Some(out)
}

fn grid_from(list: &[El]) -> Option<BaselineGrid> {
    let g = ours(list, EXT_GRID, "baselineGrid")?;
    let n = |k: &str| f64_attr(g, k).map(|v| v.clamp(0.0, 10_000.0)).unwrap_or(0.0);
    Some(BaselineGrid { increment: n("increment"), offset: n("offset") })
}

/// What one shape's `p:cNvPr` extensions said.
#[derive(Default)]
struct ShapeExt {
    joined: bool,
    canvas: Option<CanvasExt>,
}

fn restore_shapes(shapes: &mut Vec<Shape>, alloc: &mut IdAlloc) {
    let mut found: HashMap<ShapeId, ShapeExt> = HashMap::new();
    read_shape_exts(shapes, &mut found, 0);
    if !found.is_empty() {
        apply_canvas(shapes, &found, alloc, 0);
    }
    let ids = tree_ids(shapes);
    clean_threads(shapes, &ids, 0);
    let joined: HashSet<ShapeId> = found.iter().filter(|(_, e)| e.joined).map(|(id, _)| *id).collect();
    merge_threads(shapes, &joined);
}

fn read_shape_exts(shapes: &mut [Shape], found: &mut HashMap<ShapeId, ShapeExt>, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    for s in shapes.iter_mut() {
        if s.raw_ext.as_deref().is_some_and(|r| SHAPE_URIS.iter().any(|u| r.contains(u))) {
            let list = exts(s.raw_ext.as_deref());
            let mut e = ShapeExt::default();
            if let Some(w) = ours(&list, EXT_WRAP, "wrap") {
                let margin = f64_attr(w, "margin").unwrap_or(0.0).clamp(0.0, TextWrap::MAX_MARGIN);
                s.text_wrap = Some(TextWrap { margin });
            }
            if let Some(t) = ours(&list, EXT_THREAD, "thread") {
                s.thread_next = u32_attr(t, "next").map(ShapeId);
                e.joined = bool_attr(t, "joined") == Some(true);
            }
            e.canvas = ours(&list, EXT_CANVAS, "canvas").and_then(|c| c.attr("data")).and_then(CanvasExt::parse);
            s.raw_ext = without(s.raw_ext.take(), &SHAPE_URIS);
            found.insert(s.id, e);
        }
        if let ShapeKind::Group { children, .. } = &mut s.kind {
            read_shape_exts(children, found, depth + 1);
        }
    }
}

/// SlideCraft's canvas data back onto the shapes it was written for: a frame's background
/// rectangle goes, an editable boolean written as its result becomes its group of operands again
/// (with fresh ids), and the other fields return as they were.
fn apply_canvas(shapes: &mut Vec<Shape>, found: &HashMap<ShapeId, ShapeExt>, alloc: &mut IdAlloc, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    shapes.retain(|s| !found.get(&s.id).and_then(|e| e.canvas.as_ref()).is_some_and(|c| c.frame_background));
    for s in shapes.iter_mut() {
        if let Some(e) = found.get(&s.id).and_then(|e| e.canvas.as_ref()) {
            e.apply(s);
            if e.boolean.is_some() && !e.operands.is_empty() && matches!(s.kind, ShapeKind::Shape) {
                let mut operands = e.operands.clone();
                fresh_ids(&mut operands, alloc, 0);
                let child = s.xfrm.unwrap_or_default();
                s.kind = ShapeKind::Group { children: operands, child };
            } else if e.boolean.is_some() && !matches!(s.kind, ShapeKind::Group { .. }) {
                // No operands to rebuild from: it stays the plain shape PowerPoint sees.
                s.boolean = None;
            }
        }
        if let ShapeKind::Group { children, .. } = &mut s.kind {
            apply_canvas(children, found, alloc, depth + 1);
        }
    }
}

fn fresh_ids(shapes: &mut [Shape], alloc: &mut IdAlloc, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    for s in shapes.iter_mut() {
        s.id = alloc.alloc();
        if let ShapeKind::Group { children, .. } = &mut s.kind {
            fresh_ids(children, alloc, depth + 1);
        }
    }
}

/// A thread link naming no shape of the tree, or the shape itself, is dropped.
fn clean_threads(shapes: &mut [Shape], ids: &HashSet<ShapeId>, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    for s in shapes.iter_mut() {
        let own = s.id;
        s.thread_next = s.thread_next.filter(|n| *n != own && ids.contains(n));
        if let ShapeKind::Group { children, .. } = &mut s.kind {
            clean_threads(children, ids, depth + 1);
        }
    }
}

/// Threaded text written by SlideCraft lands split across its boxes (each holds what it showed);
/// this gives the whole text back to each thread's first box, joining paragraphs that were cut,
/// so the thread flows anew. Links to missing boxes, loops and threads longer than 16 boxes stop.
pub fn merge_threads(shapes: &mut [Shape], joined: &HashSet<ShapeId>) {
    let at: HashMap<ShapeId, usize> = shapes.iter().enumerate().map(|(i, s)| (s.id, i)).collect();
    let targets: HashSet<ShapeId> = shapes.iter().filter_map(|s| s.thread_next).collect();
    let heads: Vec<usize> = shapes.iter().enumerate().filter(|(_, s)| s.thread_next.is_some() && !targets.contains(&s.id)).map(|(i, _)| i).collect();
    let mut seen: HashSet<usize> = HashSet::new();
    for h in heads {
        seen.insert(h);
        let mut story = shapes.get(h).and_then(|s| s.text.clone()).unwrap_or_default();
        let mut next = shapes.get(h).and_then(|s| s.thread_next);
        let mut frames = 1;
        while let Some(id) = next {
            let Some(&j) = at.get(&id) else { break };
            if frames >= 16 || !seen.insert(j) {
                break;
            }
            frames += 1;
            let Some(frame) = shapes.get_mut(j) else { break };
            let paras = frame.text.as_mut().map(|t| std::mem::take(&mut t.paragraphs)).unwrap_or_default();
            // A box holding no text (the empty paragraph every text body has) adds nothing.
            let paras = if paras.iter().all(|p| p.text().is_empty()) { Vec::new() } else { paras };
            let mut paras = paras.into_iter();
            if joined.contains(&frame.id)
                && let (Some(last), Some(first)) = (story.paragraphs.last_mut(), paras.next())
            {
                last.runs.extend(first.runs);
                last.end_props = first.end_props;
            }
            story.paragraphs.extend(paras);
            next = frame.thread_next;
        }
        if let Some(head) = shapes.get_mut(h) {
            head.text = Some(story);
        }
    }
}

// ---------------------------------------------------------------------------
// presProps.xml: Recent Colors and the talk target
// ---------------------------------------------------------------------------

/// Recent Colors (`p:clrMru`, after `p:showPr`) and the talk target (`sc:talkTarget` in
/// `p:showPr/p:extLst`) written into `presProps.xml`, which craft-pptx writes without them.
/// `None` when there is nothing to add or the part isn't where it should be.
pub fn patch_pres_props(p: &Presentation, xml: &str) -> Option<String> {
    let target = p.show.target_secs.filter(|t| *t > 0).map(|t| t.min(deckcraft_model::ShowSettings::MAX_TARGET_SECS));
    let colors: Vec<Rgba> = p.recent_colors.iter().take(deckcraft_model::recent::MAX_RECENT_COLORS).copied().collect();
    if target.is_none() && colors.is_empty() {
        return None;
    }
    let mut x = xml.to_string();
    if let Some(t) = target {
        let talk = ext("p", EXT_TALK, &sc_empty("talkTarget", &[("secs", t.to_string())]));
        if let Some(end) = x.find("</p:showPr>") {
            let show = x.get(..end).and_then(|h| h.rfind("<p:showPr")).unwrap_or(end);
            match x.get(show..end).and_then(|s| s.find("</p:extLst>")) {
                Some(e) => x.insert_str(show + e, &talk),
                None => x.insert_str(end, &format!("<p:extLst>{talk}</p:extLst>")),
            }
        } else if let Some(at) = x.find("<p:showPr") {
            // `<p:showPr …/>`: open it to hold the extension.
            let close = x.get(at..).and_then(|s| s.find("/>")).map(|c| at + c)?;
            x.replace_range(close..close + 2, &format!("><p:extLst>{talk}</p:extLst></p:showPr>"));
        } else {
            let end = x.rfind("</p:presentationPr>")?;
            x.insert_str(end, &format!("<p:showPr><p:extLst>{talk}</p:extLst></p:showPr>"));
        }
    }
    if !colors.is_empty() {
        let mru: String = colors.iter().map(|c| format!(r#"<a:srgbClr val="{}"/>"#, c.hex())).collect();
        let mru = format!("<p:clrMru>{mru}</p:clrMru>");
        // After `p:showPr`, where the schema puts it.
        if let Some(end) = x.find("</p:showPr>") {
            x.insert_str(end + "</p:showPr>".len(), &mru);
        } else {
            let end = x.rfind("</p:presentationPr>")?;
            x.insert_str(end, &mru);
        }
    }
    Some(x)
}

/// Recent Colors and the talk target from the package's `presProps.xml`.
pub fn read_pres_props(p: &mut Presentation, bytes: &[u8]) {
    let Ok(pkg) = craft_opc::Package::open(bytes, &craft_pptx::LIMITS) else { return };
    let root_rels = pkg.rels("");
    let pres_path = root_rels.first("officeDocument").map(|r| r.target.clone()).unwrap_or_else(|| "ppt/presentation.xml".into());
    let Some(props_path) = pkg.rels(&pres_path).first("presProps").map(|r| r.target.clone()) else { return };
    let Some(xml) = pkg.get(&props_path) else { return };
    let Ok(doc) = crate::xml::parse(xml) else { return };
    let root = &doc.root;
    if let Some(mru) = root.child("clrMru") {
        let mut out: Vec<Rgba> = Vec::new();
        let max = deckcraft_model::recent::MAX_RECENT_COLORS;
        // A hostile file may list any number of entries; look at a bounded few.
        for el in mru.children_named("srgbClr").take(max * 8) {
            let Some(c) = el.attr("val").filter(|v| v.len() == 6).and_then(Rgba::from_hex) else { continue };
            let c = c.with_alpha(255);
            if !out.contains(&c) {
                out.push(c);
            }
            if out.len() >= max {
                break;
            }
        }
        p.recent_colors = out;
    }
    if let Some(secs) = root.child("showPr").and_then(|sp| {
        ours(&sp.child("extLst").map(|l| l.elements().cloned().collect::<Vec<_>>()).unwrap_or_default(), EXT_TALK, "talkTarget")
            .and_then(|t| u32_attr(t, "secs"))
    }) {
        p.show.target_secs = Some(secs).filter(|t| *t > 0).map(|t| t.min(deckcraft_model::ShowSettings::MAX_TARGET_SECS));
    }
}
