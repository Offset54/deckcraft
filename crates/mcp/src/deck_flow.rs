//! "Make me a deck" (Phase 7): an outline in Markdown or JSON becomes a deck, through SlideCraft's
//! commands only. This is the brief's proof that the command surface is complete: everything below
//! goes through [`Backend::call`] with `engine.execute`, so it works the same against the headless
//! engine and a running app (`--connect`), and an agent could make the same calls itself.
//!
//! 1. A new presentation, the theme and mode as variables (`file.new`, `design.kit`).
//! 2. For each outline slide, a layout from the library (`slide.library {slots}`), picked by what
//!    the slide holds unless the outline names one (`slide.fromLibrary`).
//! 3. Its placeholders filled by what each slot is for (`slide.inspect`, `text.set`); slots the
//!    outline leaves empty are removed (`edit.delete`), so no sample text is left behind.
//! 4. Pictures the outline asks for: a frame each, filled by the image generator when the user set
//!    one up (`picture.generateFill`), else left as a labelled frame; then lined up with Tidy
//!    (`arrange.tidy`).
//! 5. Text that would overflow is shrunk to fit (`format.autofit {mode: shrink}`); notes
//!    (`slide.notes`).
//! 6. Previews (`ui.render`).
//!
//! The outline format is in `docs/mcp.md` ("make_deck").

use serde_json::{Map, Value, json};

use crate::backend::Backend;

/// Most slides one outline makes, and most items, bullets and pictures one slide takes.
pub const MAX_SLIDES: usize = 200;
const MAX_LIST: usize = 12;
const MAX_TEXT: usize = 2000;

/// One slide of an outline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlineSlide {
    pub layout: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub kicker: String,
    pub bullets: Vec<String>,
    /// Cards: a heading and a line of text each.
    pub items: Vec<(String, String)>,
    /// Numbers: a value and what it counts.
    pub stats: Vec<(String, String)>,
    pub quote: String,
    pub attribution: String,
    /// Prompts for pictures.
    pub images: Vec<String>,
    pub notes: String,
}

/// An outline: the deck's theme and mode, and its slides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub theme: Option<String>,
    pub mode: Option<String>,
    pub slides: Vec<OutlineSlide>,
}

fn clip(s: &str) -> String {
    s.trim().chars().take(MAX_TEXT).collect()
}

fn text_of(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).map(clip).unwrap_or_default()
}

fn list_of(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(clip).filter(|s| !s.is_empty()).take(MAX_LIST).collect())
        .unwrap_or_default()
}

fn pairs_of(v: Option<&Value>, a: &str, b: &str) -> Vec<(String, String)> {
    v.and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .take(MAX_LIST)
                .filter_map(|x| match x {
                    Value::String(s) => Some((clip(s), String::new())),
                    Value::Object(o) => Some((text_of(o.get(a)), text_of(o.get(b)))),
                    _ => None,
                })
                .filter(|(x, y)| !x.is_empty() || !y.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

impl Outline {
    /// An outline given as JSON (`{theme?, mode?, slides: [{layout?, title, subtitle?, kicker?,
    /// bullets?, items?: [{heading, body}|text], stats?: [{value, label}], quote?, attribution?,
    /// images?: [prompt], notes?}]}`) or as Markdown text.
    pub fn parse(v: &Value) -> Result<Outline, String> {
        match v {
            Value::String(md) => Ok(Self::markdown(md)),
            Value::Object(o) => Ok(Self::json(o)),
            _ => Err("`outline` is Markdown text or a JSON object".into()),
        }
        .and_then(|o: Outline| if o.slides.is_empty() { Err("the outline has no slides".into()) } else { Ok(o) })
    }

    fn json(o: &Map<String, Value>) -> Outline {
        let slides = o
            .get("slides")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .take(MAX_SLIDES)
                    .filter_map(Value::as_object)
                    .map(|s| OutlineSlide {
                        layout: s.get("layout").and_then(Value::as_str).map(str::to_string),
                        title: text_of(s.get("title")),
                        subtitle: text_of(s.get("subtitle")),
                        kicker: text_of(s.get("kicker")),
                        bullets: list_of(s.get("bullets")),
                        items: pairs_of(s.get("items"), "heading", "body"),
                        stats: pairs_of(s.get("stats"), "value", "label"),
                        quote: text_of(s.get("quote")),
                        attribution: text_of(s.get("attribution")),
                        images: list_of(s.get("images")),
                        notes: text_of(s.get("notes")),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Outline {
            theme: o.get("theme").and_then(Value::as_str).map(str::to_string),
            mode: o.get("mode").and_then(Value::as_str).map(str::to_string),
            slides,
        }
    }

    /// Markdown: `# Title` starts the title slide and `## Title` each other slide (`## Title
    /// {layout=quote}` names a layout); `Theme: Harbor` and `Mode: Dark` lines before the first
    /// heading; under a heading, the first paragraph is the subtitle, `- ` or `1. ` lines are
    /// bullets (`- 92% — of slides` is a number), `### Heading` and the paragraph after it an item,
    /// `> ` a quote and `— Name` its attribution, `![prompt](…)` a picture, and `Notes:` starts the
    /// speaker notes.
    fn markdown(md: &str) -> Outline {
        let mut out = Outline::default();
        let mut cur: Option<OutlineSlide> = None;
        let mut in_notes = false;
        let mut pending_item: Option<String> = None;
        for raw in md.lines().take(20_000) {
            let line = raw.trim();
            let heading = line.strip_prefix("## ").or_else(|| line.strip_prefix("# ").filter(|_| !line.starts_with("##")));
            if let Some(h) = heading {
                if let Some(s) = cur.take()
                    && out.slides.len() < MAX_SLIDES
                {
                    out.slides.push(finish_item(s, &mut pending_item));
                }
                let (title, layout) = match h.rsplit_once("{layout=") {
                    Some((t, l)) => (t.trim().to_string(), Some(l.trim_end_matches('}').trim().to_string())),
                    None => (h.trim().to_string(), None),
                };
                cur = Some(OutlineSlide { title: clip(&title), layout, ..Default::default() });
                in_notes = false;
                continue;
            }
            let Some(s) = cur.as_mut() else {
                let lower = line.to_lowercase();
                if let Some(t) = lower.strip_prefix("theme:") {
                    out.theme = Some(line[line.len() - t.len()..].trim().to_string());
                } else if let Some(m) = lower.strip_prefix("mode:") {
                    out.mode = Some(line[line.len() - m.len()..].trim().to_string());
                }
                continue;
            };
            if line.is_empty() {
                continue;
            }
            if in_notes {
                if !s.notes.is_empty() {
                    s.notes.push('\n');
                }
                s.notes.push_str(line);
                continue;
            }
            if let Some(n) = line.strip_prefix("Notes:").or_else(|| line.strip_prefix("notes:")) {
                in_notes = true;
                s.notes = clip(n);
                continue;
            }
            if let Some(h) = line.strip_prefix("### ") {
                if let Some(prev) = pending_item.take() {
                    s.items.push((prev, String::new()));
                }
                pending_item = Some(clip(h));
                continue;
            }
            if let Some(q) = line.strip_prefix("> ") {
                s.quote = if s.quote.is_empty() { clip(q) } else { clip(&format!("{} {q}", s.quote)) };
                continue;
            }
            if let Some(a) = line.strip_prefix("— ").or_else(|| line.strip_prefix("-- ")) {
                s.attribution = clip(a);
                continue;
            }
            if let Some(rest) = line.strip_prefix("![") {
                if let Some((prompt, _)) = rest.split_once("](")
                    && s.images.len() < MAX_LIST
                {
                    s.images.push(clip(prompt));
                }
                continue;
            }
            let bullet = line
                .strip_prefix("- ")
                .or_else(|| line.strip_prefix("* "))
                .or_else(|| line.split_once(". ").filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).map(|(_, t)| t));
            if let Some(b) = bullet {
                if let Some((value, label)) = stat(b) {
                    if s.stats.len() < MAX_LIST {
                        s.stats.push((value, label));
                    }
                } else if s.bullets.len() < MAX_LIST {
                    s.bullets.push(clip(b));
                }
                continue;
            }
            if let Some(h) = pending_item.take() {
                s.items.push((h, clip(line)));
                continue;
            }
            if s.subtitle.is_empty() {
                s.subtitle = clip(line);
            } else if s.bullets.len() < MAX_LIST {
                s.bullets.push(clip(line));
            }
        }
        if let Some(s) = cur.take()
            && out.slides.len() < MAX_SLIDES
        {
            out.slides.push(finish_item(s, &mut pending_item));
        }
        for s in &mut out.slides {
            s.items.truncate(MAX_LIST);
        }
        out
    }
}

fn finish_item(mut s: OutlineSlide, pending: &mut Option<String>) -> OutlineSlide {
    if let Some(h) = pending.take() {
        s.items.push((h, String::new()));
    }
    s
}

/// `92% — of slides` → (`92%`, `of slides`): a number (with a unit or currency) and what it counts.
fn stat(b: &str) -> Option<(String, String)> {
    let (value, label) = ["—", "–", " - ", ":"].iter().find_map(|sep| b.split_once(sep))?;
    let value = value.trim();
    let numeric = value.chars().any(|c| c.is_ascii_digit())
        && value.chars().all(|c| c.is_ascii_digit() || ",.%×x$€£+-kKmMbB ".contains(c))
        && value.chars().count() <= 12;
    numeric.then(|| (value.to_string(), clip(label)))
}

/// The library layout for `s` (the `index`-th slide of `count`): the one it names, else by what it
/// holds.
pub fn pick_layout(s: &OutlineSlide, index: usize, count: usize) -> String {
    if let Some(l) = &s.layout {
        return l.clone();
    }
    let title = s.title.to_lowercase();
    let pick = if index == 0 {
        "title"
    } else if !s.quote.is_empty() {
        if s.images.is_empty() { "quote" } else { "quotePhoto" }
    } else if s.stats.len() == 1 {
        "bigNumber"
    } else if (2..=3).contains(&s.stats.len()) {
        "stats"
    } else if s.stats.len() >= 4 {
        "dashboard"
    } else if s.images.len() == 2 {
        "twoImages"
    } else if s.images.len() == 3 {
        "gallery"
    } else if s.images.len() == 1 {
        if index.is_multiple_of(2) { "imageRight" } else { "imageLeft" }
    } else if s.items.len() == 2 {
        "twoColumns"
    } else if s.items.len() == 3 {
        "threeUp"
    } else if s.items.len() >= 4 {
        "fourUp"
    } else if title.contains("agenda") && !s.bullets.is_empty() {
        "agenda"
    } else if !s.bullets.is_empty() && !s.images.is_empty() {
        // Text with four pictures or more: the pictures go below, lined up with Tidy.
        "bullets"
    } else if !s.bullets.is_empty() {
        if s.bullets.len() <= 4 && (title.contains("check") || title.contains("before you")) { "checklist" } else { "bullets" }
    } else if !s.images.is_empty() {
        "bullets"
    } else if index + 1 == count && (title.contains("question") || title.ends_with('?')) {
        "questions"
    } else if index + 1 == count {
        "closing"
    } else if s.subtitle.is_empty() {
        "statement"
    } else {
        "section"
    };
    pick.to_string()
}
/// A slot of a library layout, as `slide.library {slots: true}` lists it.
#[derive(Clone, Debug, Default)]
struct Slot {
    placeholder: String,
    layer: String,
    role: String,
    sample: String,
}

fn slots_of(layout: &Value) -> Vec<Slot> {
    let s = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    layout["slots"]
        .as_array()
        .map(|a| {
            a.iter().map(|v| Slot { placeholder: s(v, "placeholder"), layer: s(v, "layer"), role: s(v, "role"), sample: s(v, "sample") }).collect()
        })
        .unwrap_or_default()
}

/// Where filling has got to on one slide.
#[derive(Default)]
struct Fill {
    titled: bool,
    kicked: bool,
    sub: bool,
    listed: bool,
    item: usize,
    /// An unnamed heading was filled with item `item`; its body comes next.
    item_open: bool,
    stat: usize,
    want_label: bool,
    bullet: usize,
    caption: usize,
}

/// What goes in each slot of a layout for outline slide `s` (`None`: the slot is removed, so no
/// sample text is left behind). Slots are matched by their layer's name where the library names
/// them, else by type role and order. `section` numbers a section slide's big number.
fn assign(slots: &[Slot], s: &OutlineSlide, section: usize) -> Vec<Option<String>> {
    let mut f = Fill::default();
    let given = |t: &str| (!t.trim().is_empty()).then(|| t.to_string());
    let mut out = vec![];
    for slot in slots {
        let upper = slot.sample.chars().any(char::is_alphabetic) && slot.sample.chars().filter(|c| c.is_alphabetic()).all(char::is_uppercase);
        let item_head = |f: &Fill| s.items.get(f.item).map(|i| i.0.clone());
        let v = match slot.layer.as_str() {
            "Kicker" => {
                f.kicked = true;
                given(&s.kicker)
            }
            "Mark" => Some(slot.sample.clone()),
            "Heading" | "Name" | "Tier" => {
                let v = item_head(&f);
                // A name with no role after it (a logo wall) ends its card here.
                if slot.layer == "Name" && !slots.iter().any(|x| x.layer == "Role") {
                    f.item += 1;
                }
                v
            }
            "Body" | "Role" | "Features" => {
                let v = s.items.get(f.item).and_then(|i| given(&i.1));
                f.item += 1;
                v
            }
            "Badge" => s.items.get(f.item).map(|_| (f.item + 1).to_string()),
            "Number" => s.bullets.get(f.bullet).map(|_| format!("{:02}", f.bullet + 1)),
            "Time" => None,
            "Value" | "Price" => {
                f.want_label = true;
                s.stats.get(f.stat).map(|x| x.0.clone())
            }
            "Label" => {
                f.want_label = false;
                let v = s.stats.get(f.stat).and_then(|x| given(&x.1));
                f.stat += 1;
                v
            }
            "Quote" => given(&s.quote),
            "Attribution" => given(&s.attribution),
            "Text" => {
                let v = s.bullets.get(f.bullet).cloned();
                f.bullet += 1;
                v
            }
            // A row's title (the agenda's): the next bullet.
            "Title" if slot.placeholder != "title" => {
                let v = s.bullets.get(f.bullet).cloned();
                f.bullet += 1;
                v
            }
            _ if slot.placeholder == "title" || (!f.titled && matches!(slot.role.as_str(), "display" | "title")) => {
                f.titled = true;
                given(&s.title)
            }
            _ if slot.role == "number" && !s.stats.is_empty() => {
                f.want_label = true;
                s.stats.get(f.stat).map(|x| x.0.clone())
            }
            _ if slot.role == "number" => Some(format!("{section:02}")),
            _ if f.want_label => {
                f.want_label = false;
                let v = s.stats.get(f.stat).and_then(|x| given(&x.1));
                f.stat += 1;
                v
            }
            _ if !f.kicked && slot.role == "caption" && upper => {
                f.kicked = true;
                given(&s.kicker)
            }
            // A picture's caption: the next item's heading or bullet.
            _ if slot.role == "caption" && f.titled => {
                let v = s.items.get(f.caption).map(|i| i.0.clone()).or_else(|| s.bullets.get(f.caption).cloned());
                f.caption += 1;
                v
            }
            // Unnamed heading and body pairs (Two Columns, Comparison).
            _ if f.titled && slot.role == "heading" && !s.items.is_empty() => {
                f.item_open = true;
                item_head(&f)
            }
            _ if f.item_open => {
                f.item_open = false;
                let v = s.items.get(f.item).and_then(|i| given(&i.1));
                f.item += 1;
                v
            }
            _ if !f.listed && slot.sample.contains('\n') => {
                f.listed = true;
                given(&s.bullets.join("\n"))
            }
            _ if !f.titled && slot.role == "heading" => {
                f.titled = true;
                given(&s.title)
            }
            _ if !f.sub => {
                f.sub = true;
                given(&s.subtitle).or_else(|| {
                    (!f.listed && !s.bullets.is_empty()).then(|| {
                        f.listed = true;
                        s.bullets.join("\n")
                    })
                })
            }
            _ => None,
        };
        out.push(v);
    }
    out
}

/// How `make_deck` runs.
#[derive(Clone, Debug)]
pub struct Options {
    /// Start a new presentation (else add to the open one, after its slides).
    pub new: bool,
    /// Render each slide made (PNG) at this scale; 0 for none.
    pub preview_scale: f64,
    /// Save here when done.
    pub save: Option<String>,
}

/// What `make_deck` did: per slide, the layout and what was filled, removed and generated; how
/// many commands it ran; and the previews (slide index, PNG as base64).
#[derive(Clone, Debug, Default)]
pub struct Made {
    pub summary: Value,
    pub previews: Vec<(usize, String)>,
}

/// Runs commands and counts them.
struct Run<'b> {
    b: &'b mut dyn Backend,
    calls: usize,
}

impl Run<'_> {
    fn cmd(&mut self, cmd: &str, params: Value) -> Result<Value, String> {
        self.calls += 1;
        self.b.call("engine.execute", json!({"command": cmd, "params": params})).map_err(|e| format!("{cmd}: {e}"))
    }
}

/// Build `outline` through commands only (see the module docs).
pub fn make(b: &mut dyn Backend, outline: &Outline, opts: &Options) -> Result<Made, String> {
    let mut r = Run { b, calls: 0 };
    // Every slide's layout first: an outline naming one the library lacks changes nothing.
    let library = r.cmd("slide.library", json!({}))?;
    let ids: Vec<&str> = library["layouts"].as_array().map(|a| a.iter().filter_map(|l| l["id"].as_str()).collect()).unwrap_or_default();
    let names: Vec<&str> = library["layouts"].as_array().map(|a| a.iter().filter_map(|l| l["name"].as_str()).collect()).unwrap_or_default();
    for (i, s) in outline.slides.iter().enumerate() {
        let want = pick_layout(s, i, outline.slides.len());
        if !ids.iter().chain(&names).any(|x| x.eq_ignore_ascii_case(&want)) {
            return Err(format!("slide {}: no library layout `{want}` (slide.library lists them)", i + 1));
        }
    }
    if opts.new {
        r.cmd("file.new", json!({}))?;
    }
    let start = r.cmd("document.inspect", json!({}))?["slides"].as_array().map(Vec::len).unwrap_or(0);
    let mut kit = json!({});
    if let Some(t) = &outline.theme {
        kit["theme"] = json!(t);
    }
    if let Some(m) = &outline.mode {
        kit["mode"] = json!(m);
    }
    r.cmd("design.kit", kit)?;
    let library = r.cmd("slide.library", json!({"slots": true}))?;
    let layouts: Vec<Value> = library["layouts"].as_array().cloned().unwrap_or_default();
    let generator = r.cmd("picture.generatorInfo", json!({})).is_ok_and(|v| v["configured"] == true);
    let count = outline.slides.len();
    let (mut report, mut section) = (vec![], 0usize);
    for (i, s) in outline.slides.iter().enumerate() {
        let want = pick_layout(s, i, count);
        let layout = layouts
            .iter()
            .find(|l| [&l["id"], &l["name"]].iter().any(|v| v.as_str().is_some_and(|x| x.eq_ignore_ascii_case(&want))))
            .ok_or_else(|| format!("slide {}: no library layout `{want}` (slide.library lists them)", i + 1))?;
        if layout["id"] == "section" {
            section += 1;
        }
        let made = r.cmd("slide.fromLibrary", json!({"layout": layout["id"], "at": start + i}))?;
        let index = made["index"].as_u64().unwrap_or((start + i) as u64);
        let shapes = r.cmd("slide.inspect", json!({"index": index}))?["shapes"].as_array().cloned().unwrap_or_default();
        let slots = slots_of(layout);
        let (mut filled, mut removed) = (vec![], vec![]);
        for (slot, v) in slots.iter().zip(assign(&slots, s, section)) {
            let shape = shapes.iter().find(|sh| match slot.placeholder.as_str() {
                "title" => sh["placeholder"] == "title",
                idx => sh["placeholder"] != "title" && sh["placeholderIdx"].as_u64().map(|n| n.to_string()).as_deref() == Some(idx),
            });
            let Some(id) = shape.map(|sh| sh["id"].clone()) else { continue };
            match v {
                Some(text) => {
                    // Text the slot can't hold is set smaller to fit; set first, so the text
                    // change stores the scale it is drawn at.
                    r.cmd("format.autofit", json!({"mode": "shrink", "ids": [id]}))?;
                    r.cmd("text.set", json!({"id": id, "text": text}))?;
                    filled.push(id);
                }
                None => removed.push(id),
            }
        }
        if !removed.is_empty() {
            r.cmd("edit.delete", json!({"ids": removed}))?;
        }
        // Pictures: the layout's picture boxes first, then a row below the text that Tidy lines up.
        let boxes: Vec<Value> = layout["pictures"].as_array().cloned().unwrap_or_default();
        let (mut pictures, mut loose) = (vec![], vec![]);
        // Loose pictures go in a row just below the slide's text, across the content width.
        let extra = s.images.len().saturating_sub(boxes.len()).clamp(1, 4) as f64;
        let lines = (s.bullets.len() + usize::from(!s.subtitle.is_empty())) as f64;
        let top = (130.0 + 34.0 * lines + 24.0).clamp(190.0, 330.0);
        let width = ((840.0 - 16.0 * (extra - 1.0)) / extra).min(260.0);
        for (k, prompt) in s.images.iter().enumerate() {
            let rect = match boxes.get(k) {
                Some(b) => b.clone(),
                None => {
                    // Placed roughly, a little apart and askew in height; Tidy makes them even.
                    let n = (k - boxes.len().min(k)) as f64;
                    json!([60.0 + n * (width + 20.0), top + (n % 2.0) * 8.0, width, width * 0.75])
                }
            };
            let id = r.cmd("shape.insert", json!({"preset": "rect", "rect": rect}))?["id"].clone();
            r.cmd("shape.rename", json!({"id": id, "name": "Picture"}))?;
            r.cmd("shape.line", json!({"ids": [id], "none": true}))?;
            r.cmd("shape.altText", json!({"ids": [id], "text": prompt}))?;
            if generator {
                r.cmd("picture.generateFill", json!({"id": id, "prompt": prompt}))?;
            }
            if boxes.get(k).is_none() {
                loose.push(id.clone());
            }
            pictures.push(json!({"id": id, "prompt": prompt, "generated": generator}));
        }
        let tidy = if loose.len() >= 2 { r.cmd("arrange.tidy", json!({"ids": loose}))? } else { Value::Null };
        if !s.notes.is_empty() {
            r.cmd("slide.notes", json!({"index": index, "text": s.notes}))?;
        }
        report.push(json!({"layout": layout["id"], "filled": filled.len(), "removed": removed.len(), "pictures": pictures, "tidy": tidy}));
    }
    if opts.new {
        // The new presentation's own first slide.
        for _ in 0..start {
            r.cmd("slide.delete", json!({"index": 0}))?;
        }
    }
    let first = if opts.new { 0 } else { start };
    r.cmd("slide.go", json!({"index": first}))?;
    let mut previews = vec![];
    if opts.preview_scale > 0.0 {
        for i in first..first + count {
            r.calls += 1;
            let v = r.b.call("ui.render", json!({"slide": i, "scale": opts.preview_scale}))?;
            if let Some(png) = v["png"].as_str() {
                previews.push((i, png.to_string()));
            }
        }
    }
    if let Some(path) = &opts.save {
        r.cmd("file.saveAs", json!({"path": path}))?;
    }
    for (k, v) in report.iter_mut().enumerate() {
        v["index"] = json!(first + k);
    }
    let summary = json!({"slides": report, "commands": r.calls, "theme": outline.theme, "mode": outline.mode, "imageGenerator": generator});
    Ok(Made { summary, previews })
}
