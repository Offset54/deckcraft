//! The Phase 6 sample deck, `samples/phase-6.slidecraft`, built through MCP tool calls and nothing
//! else, as an agent would: every step is a `tools/call` request to the server.
//!
//! It exercises import and export: a Figma `.fig` file's frames imported as slides, a page of an
//! IDML package brought in with Reuse Slides, a closing slide that Smart Animate brings in from the
//! IDML page (its band and circle share their layer names), and speaker notes; then the deck saved as the SlideCraft archive (the native format), inspected
//! without opening it, and exported as PDF/X-4 and PDF/A-2b. The `.fig` and IDML inputs are
//! written in code (`deckcraft_import::fixtures`): no Figma or InDesign file is in the repository.
//!
//! The file in `samples/` is what this script writes. `DECKCRAFT_BLESS_GOLDEN=1` rewrites it;
//! only do that when the script changed on purpose, and bless its golden pictures too
//! (`crates/engine/tests/it/golden.rs`).

use std::path::PathBuf;

use deckcraft_format::archive;
use deckcraft_import::fixtures::{sample_fig, wide_idml};
use deckcraft_mcp::{Headless, Server};
use deckcraft_model::Presentation;
use serde_json::{Value, json};

struct Mcp {
    server: Server,
    requests: u64,
}

impl Mcp {
    fn new() -> Self {
        Mcp { server: Server::new(Box::new(Headless::new())), requests: 0 }
    }

    fn tool(&mut self, name: &str, arguments: Value) -> Value {
        self.requests += 1;
        let line = json!({"jsonrpc": "2.0", "id": self.requests, "method": "tools/call", "params": {"name": name, "arguments": arguments}});
        let reply: Value = serde_json::from_str(&self.server.handle_line(&line.to_string()).unwrap()).unwrap();
        let text = reply["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string();
        assert!(reply["error"].is_null() && reply["result"]["isError"] != true, "{name}: {text} {}", reply["error"]);
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    }

    fn cmd(&mut self, command: &str, params: Value) -> Value {
        self.tool("run_command", json!({"command": command, "params": params}))
    }
}

fn b64(bytes: &[u8]) -> String {
    deckcraft_engine::cmd::base64_encode(bytes)
}

fn build() -> Mcp {
    let mut m = Mcp::new();
    // 1–2. A Figma file's two frames, as slides of a new presentation.
    let r = m.cmd("file.importDesign", json!({"data": b64(&sample_fig()), "name": "Phase 6 fixture.fig"}));
    assert_eq!((r["format"].as_str(), r["slides"].as_u64()), (Some("fig"), Some(2)), "{r}");
    m.cmd("slide.go", json!({"index": 0}));
    m.cmd("slide.notes", json!({"text": "This slide was a frame in a .fig file: its layers came in as shapes, text and a group."}));
    m.cmd("slide.go", json!({"index": 1}));
    m.cmd("slide.notes", json!({"text": "Cards are frames inside the frame: each is a group with its picture, corners and stroke."}));

    // 3. A page of an IDML package, brought in with Reuse Slides (its own formatting kept).
    let list = m.cmd("slide.reuseList", json!({"data": b64(&wide_idml()), "name": "Wide fixture.idml"}));
    assert_eq!(list["slides"].as_array().map(Vec::len), Some(1), "{list}");
    m.cmd("slide.reuse", json!({"data": b64(&wide_idml()), "name": "Wide fixture.idml", "keepFormatting": true}));
    m.cmd("slide.notes", json!({"text": "This slide was a page of an IDML package: frames, pictures, stories and swatches."}));

    // 4. A closing slide made here.
    m.tool("add_slide", json!({"layout": "title", "title": "Import and export", "body": "Figma and IDML in; .slidecraft, PDF/X-4 and PDF/A-2b out"}));
    // Its band and circle are named as the IDML page's are, so Smart Animate moves them in.
    let band = m.tool("add_shape", json!({"preset": "rect", "x": 0, "y": 430, "w": 960, "h": 110, "fill": "#1A8C99", "line": "none"}));
    m.cmd("shape.rename", json!({"id": band["id"], "name": "Band"}));
    let sun = m.tool("add_shape", json!({"preset": "ellipse", "x": 820, "y": 60, "w": 80, "h": 80, "fill": "#F26B54", "line": "none"}));
    m.cmd("shape.rename", json!({"id": sun["id"], "name": "Sun"}));
    m.cmd("transition.set", json!({"kind": "smartAnimate", "option": "easeInOut", "duration": 800}));
    m.cmd("slide.notes", json!({"text": "Saved as the SlideCraft archive; exported for print and for archiving."}));
    m.cmd("file.properties", json!({"title": "Import and export"}));
    m
}

/// The deck saved through MCP under a `.slidecraft` name: the archive.
fn saved(m: &mut Mcp, tag: &str) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("slidecraft-phase6-{}-{tag}.slidecraft", std::process::id()));
    m.tool("save_presentation", json!({"path": path.to_string_lossy()}));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).ok();
    bytes
}

fn sample_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/phase-6.slidecraft")
}

fn load(bytes: &[u8]) -> Presentation {
    let o = archive::open(bytes).unwrap();
    assert_eq!(o.origin.kind, archive::Kind::Archive);
    o.presentation
}

#[test]
fn the_sample_deck_is_what_the_mcp_script_builds() {
    let built = saved(&mut build(), "sample");
    if std::env::var_os("DECKCRAFT_BLESS_GOLDEN").is_some() {
        std::fs::write(sample_path(), &built).unwrap();
    }
    let stored =
        std::fs::read(sample_path()).unwrap_or_else(|e| panic!("{}: {e}; run with DECKCRAFT_BLESS_GOLDEN=1 to write it", sample_path().display()));
    assert!(load(&built) == load(&stored), "samples/phase-6.slidecraft is not what the script builds; bless it if the script changed on purpose");
}

#[test]
fn the_script_builds_the_same_deck_every_time() {
    let (a, b) = (saved(&mut build(), "a"), saved(&mut build(), "b"));
    assert!(load(&a) == load(&b), "two runs of the script gave different decks");
    // The archive is deterministic: the same deck, the same bytes (the generator aside).
    assert_eq!(a, b);
}

/// Each Phase 6 step leaves its mark: the imported slides, the archive's manifest, and the print
/// exports.
#[test]
fn each_phase_6_feature_leaves_its_mark() {
    let mut m = build();
    let bytes = saved(&mut m, "features");
    let doc = load(&bytes);
    assert_eq!(doc.slides.len(), 4);
    assert_eq!(doc.slides[0].name, "Title card");
    assert!(doc.slides[2].shapes.iter().any(|s| s.name == "Headline"), "the IDML page");
    assert_eq!(doc.slides[3].transition.as_ref().map(|t| t.kind.as_str()), Some("smartAnimate"));
    assert!(doc.slides.iter().all(|s| !s.notes.text().is_empty()));
    assert!(!doc.media.is_empty(), "the pictures of both imports");

    // The archive, read without opening it, through MCP.
    let path = std::env::temp_dir().join(format!("slidecraft-phase6-{}-inspect.slidecraft", std::process::id()));
    std::fs::write(&path, &bytes).unwrap();
    let info = m.cmd("file.inspectNative", json!({"path": path.to_string_lossy()}));
    std::fs::remove_file(&path).ok();
    assert_eq!(info["kind"], "archive");
    assert_eq!(info["manifest"]["contents"]["slides"], 4);
    assert!(info["manifest"]["features"].as_array().unwrap().iter().any(|f| f == "smartAnimate"), "{info}");

    // PDF/X-4 and PDF/A-2b, through MCP's `export` tool.
    for (standard, marker) in [("pdfx4", "GTS_PDFXVersion"), ("pdfa2b", "pdfaid:part")] {
        let out = std::env::temp_dir().join(format!("slidecraft-phase6-{}-{standard}.pdf", std::process::id()));
        m.tool("export", json!({"path": out.to_string_lossy(), "standard": standard, "dpi": 72, "created": 1_796_000_000}));
        let pdf = std::fs::read(&out).unwrap();
        std::fs::remove_file(&out).ok();
        assert!(String::from_utf8_lossy(&pdf).contains(marker), "{standard}");
    }
}
