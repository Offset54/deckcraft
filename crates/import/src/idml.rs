//! InDesign Markup Language packages (`.idml`) as slides, best effort.
//!
//! `craft-idml` reads the package and types its spreads, pages, page items and stories; this
//! module maps them onto slides:
//!
//! - **Slides:** every page of every spread, in document order (parent spreads are not slides).
//!   The first page's size sets the slide size (points, as IDML measures by default); other pages
//!   are scaled to fit. A page item belongs to the page its centre is on; items on the pasteboard
//!   are left out.
//! - **Page items:** rectangles and ovals as preset shapes; polygons and graphic lines as custom
//!   geometry from their paths (Bézier handles kept); text frames as text boxes holding their
//!   story (paragraphs, font, size, bold and italic from the font style, colour, alignment). A
//!   story threaded through several frames is shown whole in its first frame (warned). Groups'
//!   members are imported in place. Rotation, shear-free scaling and flips are kept.
//! - **Colours:** fill and stroke swatches in RGB or CMYK (converted without a profile), with
//!   their tint; `Paper` and `Black` as white and black. Stroke weight.
//! - **Pictures:** a frame's embedded image (PNG, JPEG, GIF, WebP) as a picture filling the frame
//!   (its own position and scale in the frame are not kept), with the frame's fill behind it and
//!   its stroke over it. Linked images can't be read from the package: their frame comes in empty
//!   (warned).
//! - **Not imported:** parent spread items, paragraph and character styles (their direct
//!   formatting is), tables, text wrap, effects, layers' locking, gradients (warned once each).

use std::collections::HashMap;

use craft_idml::model::{self, ItemKind, Matrix, PageItem, Story, TextNode, Values};
use deckcraft_model::text::{Align, Paragraph};
use deckcraft_model::{Rgba, Shape};
use kurbo::{Affine, Point};

use crate::{Deck, ImportError, Imported, MAX_DEPTH, Result, TextLook};

const WHAT: &str = "IDML";

fn damaged(e: impl std::fmt::Display) -> ImportError {
    ImportError::Damaged(WHAT, e.to_string().chars().take(300).collect())
}

fn affine(m: &Matrix) -> Affine {
    if m.iter().all(|v| v.is_finite()) { Affine::new(*m) } else { Affine::IDENTITY }
}

/// Import an IDML package.
pub fn import(bytes: &[u8]) -> Result<Imported> {
    if !craft_idml::is_idml(bytes) {
        return Err(ImportError::NotOurs("IDML"));
    }
    let mut package = craft_idml::Package::open(bytes).map_err(damaged)?;
    let doc = package.document().map_err(damaged)?;
    let spreads = model::spreads(&doc);
    let stories: HashMap<String, Story> = model::stories(&doc.top).into_iter().filter_map(|s| Some((s.values.self_id()?.to_string(), s))).collect();
    let swatches: HashMap<String, Rgba> =
        model::swatches(&doc.top).into_iter().filter_map(|s| Some((s.values.self_id()?.to_string(), swatch_color(&s.values)?))).collect();

    // Pages in order, each with its box in spread coordinates.
    struct PageAt<'a> {
        spread: &'a model::Spread,
        name: String,
        /// Page inner coordinates → spread coordinates.
        to_spread: Affine,
        bounds: [f64; 4],
    }
    let mut pages = Vec::new();
    for spread in spreads.iter().filter(|s| !s.master) {
        for page in spread.pages() {
            let Some(b) = page.geometric_bounds() else { continue };
            pages.push(PageAt {
                spread,
                name: page.values.name().unwrap_or("Page").to_string(),
                to_spread: affine(&page.values.item_transform()),
                bounds: b,
            });
        }
    }
    let Some(first) = pages.first() else {
        return Err(ImportError::Empty(WHAT, "no pages"));
    };
    let page_size = |b: &[f64; 4]| ((b[3] - b[1]).abs(), (b[2] - b[0]).abs());
    let mut deck = Deck::new(page_size(&first.bounds), 1.0);
    for w in doc.warnings.iter().take(20) {
        deck.warn(format!("IDML package: {w}"));
    }
    if spreads.iter().any(|s| s.master && s.items().next().is_some()) {
        deck.warn("parent spread items were not imported");
    }
    let mut cx = Ctx { stories: &stories, swatches: &swatches, shown: Default::default() };
    // Items of each spread are placed once, on the page their centre falls on.
    for (i, page) in pages.iter().enumerate() {
        let [top, left, bottom, right] = page.bounds;
        let size = page_size(&page.bounds);
        // Spread coordinates → this page's top left corner at 0, 0 → the slide.
        let to_page = page.to_spread.inverse();
        let place = deck.fit(size) * Affine::translate((-left.min(right), -top.min(bottom))) * to_page;
        let mut shapes = Vec::new();
        for item in page.spread.items() {
            let m = affine(&item.values.item_transform());
            // Which page is it on? Its centre, in each page's coordinates.
            let centre = m * centre_of(item);
            let on = pages.iter().position(|p| std::ptr::eq(p.spread, page.spread) && inside(p.to_spread.inverse() * centre, &p.bounds));
            if on != Some(i) {
                continue;
            }
            shapes.extend(page_item(&mut deck, &mut cx, item, place * m, 0));
        }
        if !deck.slide(&format!("Page {}", page.name), shapes, None) {
            break;
        }
    }
    deck.finish(WHAT, doc.root.attr("Name"))
}

struct Ctx<'a> {
    stories: &'a HashMap<String, Story>,
    swatches: &'a HashMap<String, Rgba>,
    /// Stories already shown in a frame (a thread shows its story in its first frame only).
    shown: std::collections::HashSet<String>,
}

fn inside(p: Point, b: &[f64; 4]) -> bool {
    let [top, left, bottom, right] = *b;
    p.x >= left.min(right) && p.x <= left.max(right) && p.y >= top.min(bottom) && p.y <= top.max(bottom)
}

/// An item's outline bounds in its inner coordinates.
fn inner_bounds(item: &PageItem) -> Option<[f64; 4]> {
    let g = item.geometry();
    let mut it = g.paths.iter().flat_map(|p| p.points.iter()).map(|p| p.anchor);
    let first = it.next()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first[0], first[1], first[0], first[1]);
    for [x, y] in it {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    [x0, y0, x1, y1].iter().all(|v| v.is_finite()).then_some([x0, y0, x1, y1])
}

fn centre_of(item: &PageItem) -> Point {
    inner_bounds(item).map(|[x0, y0, x1, y1]| Point::new((x0 + x1) / 2.0, (y0 + y1) / 2.0)).unwrap_or(Point::ZERO)
}

/// A swatch's colour: RGB (0–255) or CMYK (0–100, converted without a profile).
fn swatch_color(v: &Values) -> Option<Rgba> {
    let nums: Vec<f64> = v.prop("ColorValue")?.split_whitespace().filter_map(|n| n.parse::<f64>().ok()).filter(|n| n.is_finite()).collect();
    match (v.get("Space"), nums.as_slice()) {
        (Some("RGB"), [r, g, b]) => Some(crate::rgba(r / 255.0, g / 255.0, b / 255.0, 1.0)),
        (Some("CMYK"), [c, m, y, k]) => {
            let k = (k / 100.0).clamp(0.0, 1.0);
            let ch = |x: f64| (1.0 - (x / 100.0).clamp(0.0, 1.0)) * (1.0 - k);
            Some(crate::rgba(ch(*c), ch(*m), ch(*y), 1.0))
        }
        _ => None,
    }
}

/// The colour a `FillColor` / `StrokeColor` names with its tint, or `None` for none.
fn color(cx: &Ctx<'_>, deck: &mut Deck, name: Option<&str>, tint: Option<f64>) -> Option<Rgba> {
    let name = name?;
    let base = match name {
        "Swatch/None" | "n" => return None,
        "Color/Paper" => Rgba::rgb(255, 255, 255),
        "Color/Black" | "Color/Registration" => Rgba::rgb(0, 0, 0),
        other => match cx.swatches.get(other) {
            Some(c) => *c,
            None => {
                deck.warn(if other.starts_with("Gradient/") { "gradients were left out" } else { "colours in Lab or mixed inks were left out" });
                return None;
            }
        },
    };
    // A tint mixes the colour with paper white.
    let t = tint.filter(|t| *t >= 0.0).map_or(1.0, |t| (t / 100.0).clamp(0.0, 1.0));
    let mix = |c: u8| (255.0 - (255.0 - f64::from(c)) * t).round().clamp(0.0, 255.0) as u8;
    Some(Rgba::rgba(mix(base.r), mix(base.g), mix(base.b), base.a))
}

fn page_item(deck: &mut Deck, cx: &mut Ctx<'_>, item: &PageItem, m: Affine, depth: usize) -> Vec<Shape> {
    if depth > MAX_DEPTH {
        deck.warn(format!("items nested deeper than {MAX_DEPTH} were left out"));
        return vec![];
    }
    let v = &item.values;
    let name = v.name().filter(|n| !n.starts_with('$')).unwrap_or(item.kind.name()).to_string();
    if item.kind == ItemKind::Group {
        let mut members = Vec::new();
        for c in item.items() {
            members.extend(page_item(deck, cx, c, m * affine(&c.values.item_transform()), depth + 1));
        }
        return if members.len() > 1 { crate::group(deck, &name, members).into_iter().collect() } else { members };
    }
    let Some([x0, y0, x1, y1]) = inner_bounds(item) else {
        deck.warn("items without a path were left out");
        return vec![];
    };
    let (w, h) = (x1 - x0, y1 - y0);
    let at = m * Affine::translate((x0, y0));
    let Some(xfrm) = crate::placement(at, w, h) else {
        deck.warn("items with a broken position were left out");
        return vec![];
    };
    let k = at.determinant().abs().sqrt();
    let k = if k.is_finite() { k } else { 1.0 };
    let fill = color(cx, deck, v.get("FillColor"), v.num("FillTint"));
    let stroke = color(cx, deck, v.get("StrokeColor"), v.num("StrokeTint")).map(|c| (c, v.num("StrokeWeight").unwrap_or(1.0) * k));
    let mut out = Vec::new();
    match &item.kind {
        ItemKind::TextFrame => {
            let story = v.get("ParentStory").map(str::to_string);
            let paragraphs = match story.as_deref().and_then(|s| cx.stories.get(s).map(|st| (s, st))) {
                Some((id, st)) if cx.shown.insert(id.to_string()) => story_paragraphs(cx, deck, st, k),
                Some(_) => {
                    deck.warn("a story threaded through several frames is shown whole in its first frame");
                    vec![]
                }
                None => vec![],
            };
            if fill.is_some() || stroke.is_some() {
                out.extend(crate::shape(deck, &format!("{name} frame"), xfrm, crate::preset("rect", vec![]), fill, stroke));
            }
            out.extend(crate::text_box(deck, &name, xfrm, paragraphs, true));
        }
        ItemKind::Rectangle | ItemKind::Oval | ItemKind::Polygon | ItemKind::GraphicLine => {
            let geom = match item.kind {
                ItemKind::Rectangle if is_box(item) => crate::preset("rect", vec![]),
                ItemKind::Oval => crate::preset("ellipse", vec![]),
                _ => outline(item, x0, y0, w, h, fill.is_some()).unwrap_or_else(|| crate::preset("rect", vec![])),
            };
            let pictures: Vec<_> = item
                .graphics()
                .filter_map(|g| match g.contents().and_then(|bytes| deck.media(&name, &bytes)) {
                    Some(media) => Some(media),
                    None => {
                        deck.warn(if g.link().is_some() {
                            "linked pictures can't be read from the package; their frames come in empty"
                        } else {
                            "pictures other than PNG, JPEG, GIF or WebP were left out"
                        });
                        None
                    }
                })
                .collect();
            if pictures.is_empty() {
                if fill.is_some() || stroke.is_some() {
                    out.extend(crate::shape(deck, &name, xfrm, geom, fill, stroke));
                }
            } else {
                // A graphics frame: its fill behind the picture, its stroke over it.
                if fill.is_some() {
                    out.extend(crate::shape(deck, &format!("{name} fill"), xfrm, geom.clone(), fill, None));
                }
                for media in pictures {
                    out.extend(crate::picture(deck, &name, xfrm, media));
                }
                if stroke.is_some() {
                    out.extend(crate::shape(deck, &format!("{name} frame"), xfrm, geom, None, stroke));
                }
            }
            for c in item.items() {
                out.extend(page_item(deck, cx, c, m * affine(&c.values.item_transform()), depth + 1));
            }
        }
        other => deck.warn(format!("{} items were left out", other.name())),
    }
    if !v.visible() {
        for s in &mut out {
            s.hidden = true;
        }
    }
    out
}

/// Whether a rectangle's path is its axis-aligned box (four corners, no handles).
fn is_box(item: &PageItem) -> bool {
    let g = item.geometry();
    g.paths.len() == 1 && g.paths.iter().all(|p| p.points.len() == 4 && p.points.iter().all(|pt| pt.left == pt.anchor && pt.right == pt.anchor))
}

/// An item's path as custom geometry in its `w` × `h` box at `(x0, y0)`.
fn outline(item: &PageItem, x0: f64, y0: f64, w: f64, h: f64, filled: bool) -> Option<deckcraft_model::Geom> {
    let g = item.geometry();
    let at = |p: [f64; 2]| Point::new(p[0] - x0, p[1] - y0);
    let paths: Vec<(bool, Vec<[Point; 3]>)> =
        g.paths.iter().map(|sp| (!sp.open, sp.points.iter().map(|pt| [at(pt.anchor), at(pt.left), at(pt.right)]).collect())).collect();
    crate::custom(w, h, &paths, filled)
}

/// A story's paragraphs, with the formatting of each paragraph's first character range.
fn story_paragraphs(cx: &Ctx<'_>, deck: &mut Deck, story: &Story, k: f64) -> Vec<Paragraph> {
    struct Walk<'d> {
        out: Vec<Paragraph>,
        text: String,
        look: TextLook,
        para_look: TextLook,
        deck: &'d mut Deck,
        nodes: usize,
    }
    impl Walk<'_> {
        fn flush(&mut self) {
            let text = std::mem::take(&mut self.text);
            if self.out.len() < 10_000 {
                self.out.push(crate::paragraph(&text, &self.look));
            }
        }
    }
    fn look_of(cx: &Ctx<'_>, deck: &mut Deck, v: &Values, base: &TextLook, k: f64) -> TextLook {
        let mut l = base.clone();
        if let Some(s) = v.num("PointSize") {
            l.size = Some(s * k);
        }
        if let Some(style) = v.prop("FontStyle") {
            let s = style.to_ascii_lowercase();
            l.bold = s.contains("bold") || s.contains("black") || s.contains("heavy");
            l.italic = s.contains("italic") || s.contains("oblique");
        }
        if let Some(f) = v.value("AppliedFont") {
            l.font = Some(f);
        }
        if v.get("FillColor").is_some() {
            l.color = color(cx, deck, v.get("FillColor"), v.num("FillTint"));
        }
        if let Some(j) = v.get("Justification") {
            l.align = match j {
                "CenterAlign" | "CenterJustified" => Some(Align::Center),
                "RightAlign" | "RightJustified" => Some(Align::Right),
                "LeftJustified" | "FullyJustified" => Some(Align::Justify),
                _ => None,
            };
        }
        l
    }
    fn walk(cx: &Ctx<'_>, w: &mut Walk<'_>, nodes: &[TextNode], k: f64, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        for n in nodes {
            w.nodes += 1;
            if w.nodes > 200_000 {
                return;
            }
            match n {
                TextNode::Paragraph(r) => {
                    let base = TextLook::default();
                    w.para_look = look_of(cx, w.deck, &r.values, &base, k);
                    w.look = w.para_look.clone();
                    walk(cx, w, &r.children, k, depth + 1);
                }
                TextNode::Character(r) => {
                    let base = w.para_look.clone();
                    // A paragraph takes the look of its first character range.
                    if w.text.is_empty() {
                        w.look = look_of(cx, w.deck, &r.values, &base, k);
                    }
                    walk(cx, w, &r.children, k, depth + 1);
                }
                TextNode::Content(parts) => {
                    for p in parts {
                        if let model::ContentPart::Text(t) = p {
                            // A line separator or carriage return inside content ends the paragraph.
                            let mut lines = t.split(['\r', '\u{2029}']).peekable();
                            while let Some(line) = lines.next() {
                                if w.text.len() < 100_000 {
                                    w.text.push_str(&line.replace('\u{2028}', " "));
                                }
                                if lines.peek().is_some() {
                                    w.flush();
                                }
                            }
                        }
                    }
                }
                TextNode::Break => w.flush(),
                TextNode::Container(c) => walk(cx, w, &c.children, k, depth + 1),
                TextNode::Table(_) => w.deck.warn("tables in stories were left out"),
                TextNode::Item(_) => w.deck.warn("items anchored in text were left out"),
                // Markers with no text of their own (craft-idml models these since `63196e6`;
                // they used to arrive as `Other`). A text variable's value is InDesign's to work
                // out, so it is left out as before.
                TextNode::ProcessingInstruction { .. }
                | TextNode::Anchor(_)
                | TextNode::PageReference(_)
                | TextNode::TextVariable(_)
                | TextNode::Other(_) => {}
            }
        }
    }
    let mut w = Walk { out: Vec::new(), text: String::new(), look: TextLook::default(), para_look: TextLook::default(), deck, nodes: 0 };
    walk(cx, &mut w, &story.children, k, 0);
    if !w.text.is_empty() || w.out.is_empty() {
        w.flush();
    }
    w.out
}
