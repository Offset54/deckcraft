//! The Phase 7 sample deck, `samples/phase-7.slidecraft`, built through MCP tool calls and nothing
//! else, as an agent would. Most of it comes from one `make_deck` call on a Markdown outline: the
//! flow picks library layouts, fills their placeholders, applies the theme and mode, places and
//! generates pictures (the image generator is a stub program built in the test, set up as the
//! operator would with `--image-generator`), lines loose pictures up with Tidy, shrinks text that
//! would overflow and renders previews. Then review comments pinned to layers, and a plugin run.
//!
//! `SLIDECRAFT_P7_SHOTS=<dir>` writes the previews to look at. The file in `samples/` is what this
//! script writes; `DECKCRAFT_BLESS_GOLDEN=1` rewrites it.

use std::path::PathBuf;

use deckcraft_engine::imagegen::ImageGenerator;
use deckcraft_format::archive;
use deckcraft_mcp::{Headless, Server};
use deckcraft_model::Presentation;
use serde_json::{Value, json};

/// The stub image generator: this test binary, run with only this test. It draws a soft
/// two-colour gradient picked from the prompt's words, so each picture differs and every run
/// gives the same bytes.
#[test]
#[ignore = "the Phase 7 sample's stub image generator; the sample script runs it"]
fn stub_image_generator() {
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
    let Ok(req) = serde_json::from_str::<Value>(&input) else { return };
    let (w, h) = (req["width"].as_u64().unwrap_or(64) as u32, req["height"].as_u64().unwrap_or(64) as u32);
    let prompt = req["prompt"].as_str().unwrap_or_default();
    let seed = prompt.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    let pick = |k: u32| {
        [[0x1B, 0x6F, 0x8C], [0xF2, 0x9E, 0x4C], [0x3E, 0x8E, 0x5E], [0x7A, 0x5C, 0xB8], [0xE0, 0x5A, 0x6A], [0x2F, 0x4B, 0x7C]][(k % 6) as usize]
    };
    let (a, b) = (pick(seed), pick(seed + 1 + (seed / 7) % 5));
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        let t = (x as f32 / w.max(1) as f32 * 0.6 + y as f32 / h.max(1) as f32 * 0.4).clamp(0.0, 1.0);
        let c = |i: usize| (a[i] as f32 * (1.0 - t) + b[i] as f32 * t) as u8;
        image::Rgb([c(0), c(1), c(2)])
    });
    img.save_with_format(req["output"].as_str().unwrap_or_default(), image::ImageFormat::Png).unwrap();
}

pub struct Mcp {
    server: Server,
    requests: u64,
}

impl Mcp {
    /// The server as the operator starts it: headless, with the stub image generator set up.
    pub fn new() -> Self {
        let mut h = Headless::new();
        let exe = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        let args = ["phase7_sample::stub_image_generator", "--exact", "--ignored", "--nocapture", "--test-threads=1", "-q"];
        h.session.prefs.image_generator =
            Some(ImageGenerator { program: exe, args: args.iter().map(|a| (*a).to_string()).collect(), timeout_ms: 60_000 });
        h.session.prefs.author = "Sam Okafor".into();
        Mcp { server: Server::new(Box::new(h)), requests: 0 }
    }

    /// A tools/call: the reply's content blocks.
    pub fn call(&mut self, name: &str, arguments: Value) -> Vec<Value> {
        self.requests += 1;
        let line = json!({"jsonrpc": "2.0", "id": self.requests, "method": "tools/call", "params": {"name": name, "arguments": arguments}});
        let reply: Value = serde_json::from_str(&self.server.handle_line(&line.to_string()).unwrap()).unwrap();
        let text = reply["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string();
        assert!(reply["error"].is_null() && reply["result"]["isError"] != true, "{name}: {text} {}", reply["error"]);
        reply["result"]["content"].as_array().cloned().unwrap_or_default()
    }

    pub fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let content = self.call(name, arguments);
        let text = content.first().and_then(|c| c["text"].as_str()).unwrap_or_default().to_string();
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    }

    pub fn cmd(&mut self, command: &str, params: Value) -> Value {
        self.tool("run_command", json!({"command": command, "params": params}))
    }
}

/// The outline the deck is made from.
pub const OUTLINE: &str = "Theme: Harbor
Mode: Light

# A year of open decks
Making slides together, in the open
Notes: Welcome. This deck was made from a page of notes, through the same commands an agent uses.

## Agenda
- Where we started
- What we built
- What people said
- What comes next

## What we built
### Comments
Pinned to the layer they are about.
### Plugins
Sandboxed, one undo step a run.
### Outlines
A deck from a page of notes.
Notes: Three features, three cards: the outline's headings became them.

## The year in numbers
- 34 — layouts in the library
- 8 — built-in themes
- 0 — network calls

## What people said
> We stopped fixing slides and started telling the story.
— A reviewer, after a month

## Field notes
Pictures made on this computer, by a program you choose.
![A lighthouse at dusk, flat illustration](lighthouse)

## Workshop wall
- Four pictures, lined up with Tidy
![Sticky notes on a window](notes)
![A whiteboard full of arrows](board)
![Paper prototypes on a table](paper)
![A laptop showing a slide](laptop)

## Questions?
Ask now, or write to us afterwards.
";

fn shots(content: &[Value], tag: &str) {
    let Some(dir) = std::env::var_os("SLIDECRAFT_P7_SHOTS") else { return };
    for (i, c) in content.iter().filter(|c| c["type"] == "image").enumerate() {
        let png = deckcraft_engine::cmd::base64_decode(c["data"].as_str().unwrap()).unwrap();
        std::fs::write(PathBuf::from(&dir).join(format!("{tag}-{:02}.png", i + 1)), png).unwrap();
    }
}

/// The id of the shape on `slide` showing `text`.
fn shape_with(m: &mut Mcp, slide: usize, text: &str) -> Value {
    let shapes = m.cmd("slide.inspect", json!({"index": slide}))["shapes"].as_array().cloned().unwrap_or_default();
    shapes.iter().find(|s| s["text"] == text).map(|s| s["id"].clone()).unwrap_or_else(|| panic!("no `{text}` on slide {slide}"))
}

/// The deck, built through MCP calls only.
pub fn build() -> Mcp {
    let mut m = Mcp::new();
    // 1. The outline, made into a deck: layouts, placeholders, theme, pictures, Tidy, previews.
    let content = m.call("make_deck", json!({"outline": OUTLINE, "previews": 1.0}));
    shots(&content, "made");
    // 2. Review: comments pinned to the layers they are about, a reply, a resolved thread.
    let zero = shape_with(&mut m, 3, "0");
    m.cmd("comment.add", json!({"slide": 3, "id": zero, "text": "Worth saying where this number comes from.", "date": "2026-12-01T09:30:00Z"}));
    m.cmd("comment.reply", json!({"slide": 3, "index": 0, "text": "Added to the notes.", "date": "2026-12-01T10:05:00Z"}));
    let quote = shape_with(&mut m, 4, "We stopped fixing slides and started telling the story.");
    m.cmd("comment.add", json!({"slide": 4, "id": quote, "text": "Can we name the reviewer?", "date": "2026-12-01T09:42:00Z"}));
    m.cmd("comment.resolve", json!({"slide": 4, "index": 0}));
    m.cmd(
        "comment.add",
        json!({"slide": 6, "text": "Swap in photos from the workshop before the talk.", "x": 700, "y": 120, "date": "2026-12-01T09:50:00Z"}),
    );
    m.cmd("slide.notes", json!({"index": 3, "text": "Counted in the repository on 1 December 2026."}));
    // 3. A plugin, run through its command: the review copy gets a stamp on every slide.
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/examples/stamp");
    m.cmd("plugin.import", json!({"path": dir.to_string_lossy()}));
    m.cmd("plugin.run", json!({"id": "io.github.offset54.slidecraft.examples.stamp", "params": {"label": "FOR REVIEW"}}));
    m.cmd("file.properties", json!({"title": "A year of open decks", "author": "SlideCraft contributors"}));
    m
}

/// The deck saved through MCP under a `.slidecraft` name: the archive.
fn saved(m: &mut Mcp, tag: &str) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("slidecraft-phase7-{}-{tag}.slidecraft", std::process::id()));
    m.tool("save_presentation", json!({"path": path.to_string_lossy()}));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).ok();
    bytes
}

fn sample_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/phase-7.slidecraft")
}

fn load(bytes: &[u8]) -> Presentation {
    archive::open(bytes).unwrap().presentation
}

#[test]
fn the_sample_deck_is_what_the_mcp_script_builds() {
    let built = saved(&mut build(), "sample");
    if std::env::var_os("DECKCRAFT_BLESS_GOLDEN").is_some() {
        std::fs::write(sample_path(), &built).unwrap();
    }
    let stored =
        std::fs::read(sample_path()).unwrap_or_else(|e| panic!("{}: {e}; run with DECKCRAFT_BLESS_GOLDEN=1 to write it", sample_path().display()));
    assert!(load(&built) == load(&stored), "samples/phase-7.slidecraft is not what the script builds; bless it if the script changed on purpose");
}

#[test]
fn the_script_builds_the_same_deck_every_time() {
    let (a, b) = (saved(&mut build(), "a"), saved(&mut build(), "b"));
    assert!(load(&a) == load(&b), "two runs of the script gave different decks");
    assert_eq!(a, b, "the same deck, the same bytes");
}

/// Each Phase 7 step leaves its mark in the saved deck.
#[test]
fn each_phase_7_feature_leaves_its_mark() {
    let mut m = build();
    let bytes = saved(&mut m, "features");
    let doc = load(&bytes);
    assert_eq!(doc.slides.len(), 8);
    // Library master layouts, one per kind of slide.
    let layout = |i: usize| doc.layout(doc.slides[i].layout).map(|(_, l)| l.name.clone()).unwrap_or_default();
    let names: Vec<String> = (0..8).map(layout).collect();
    assert_eq!(
        names,
        ["Title", "Agenda", "Three Up", "Three Stats", "Quote", "Image Left", "Title and Bullets", "Questions"].map(|n| format!("Library: {n}"))
    );
    // Every placeholder holds the outline's words, none the library's sample text.
    let all_text: String =
        doc.slides.iter().flat_map(|s| s.shapes.iter()).filter_map(|s| s.text.as_ref()).map(|t| t.text()).collect::<Vec<_>>().join("|");
    for sample in ["A deck that styles itself", "Where we are", "faster to build a deck", "Good design is", "Design in the open", "Why it matters"] {
        assert!(!all_text.contains(sample), "sample text `{sample}` left behind");
    }
    for want in
        ["A year of open decks", "What people said", "Pinned to the layer they are about.", "layouts in the library", "A reviewer, after a month"]
    {
        assert!(all_text.contains(want), "`{want}` missing");
    }
    // The theme and its mode.
    assert_eq!(doc.masters[0].theme.name, "Harbor");
    // Pictures: generated by the stub, filled into frames; the loose ones lined up by Tidy.
    let pictures: Vec<_> =
        doc.slides.iter().flat_map(|s| s.shapes.iter()).filter(|s| matches!(s.fill, Some(deckcraft_model::Fill::Picture(_)))).collect();
    assert_eq!(pictures.len(), 1, "Field notes' picture");
    let wall = &doc.slides[6];
    let frame = wall.shapes.iter().find(|s| s.auto_layout.is_some()).expect("Tidy's frame on the workshop wall");
    assert_eq!(frame.children().iter().filter(|c| matches!(c.fill, Some(deckcraft_model::Fill::Picture(_)))).count(), 4);
    // Comments pinned to layers, a reply, a resolved thread, and the manifest says so.
    assert_eq!(doc.slides[3].comments[0].replies.len(), 1);
    assert!(doc.slides[3].comments[0].shape.is_some() && doc.slides[3].comments[0].anchor.is_some());
    assert!(doc.slides[4].comments[0].resolved);
    let info = archive::read_manifest(&bytes).unwrap();
    assert!(info.features.iter().any(|f| f == "pinnedComments"), "{:?}", info.features);
    // The plugin's stamp, on every slide.
    assert!(doc.slides.iter().all(|s| s.shapes.iter().any(|x| x.name == "Stamp")));
    // Notes from the outline and from the review.
    assert!(doc.slides[0].notes.text().starts_with("Welcome."));
    assert!(doc.slides[3].notes.text().starts_with("Counted in the repository"));
}
