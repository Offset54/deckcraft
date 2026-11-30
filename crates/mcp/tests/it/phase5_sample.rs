//! The Phase 5 sample deck, `samples/phase-5.deckcraft`, built through MCP tool calls and nothing
//! else, as an agent would: every step is a `tools/call` request to the server.
//!
//! It exercises presenting: Smart Animate between auto layout states of a duplicated slide and
//! between two variants of a component instance, a talk length and rehearsed timings, speaker
//! notes, and (Labs) a poll and an alignment scale with votes and a prototype link.
//!
//! The file in `samples/` is what this script writes. `DECKCRAFT_BLESS_GOLDEN=1` rewrites it;
//! only do that when the script changed on purpose, and bless its golden pictures too
//! (`crates/engine/tests/it/golden.rs`).

use std::path::PathBuf;

use deckcraft_mcp::{Headless, Server};
use deckcraft_model::{Presentation, Shape};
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

    fn id(v: &Value) -> u64 {
        v["id"].as_u64().or_else(|| v["ids"][0].as_u64()).unwrap_or_else(|| panic!("no id in {v}"))
    }

    fn shape(&mut self, preset: &str, x: u32, y: u32, w: u32, h: u32, fill: &str) -> u64 {
        let id = Self::id(&self.tool("add_shape", json!({"preset": preset, "x": x, "y": y, "w": w, "h": h, "fill": fill})));
        self.cmd("shape.line", json!({"ids": [id], "none": true}));
        id
    }

    fn text(&mut self, x: u32, y: u32, w: u32, text: &str, size: u32) -> u64 {
        Self::id(&self.tool("add_text_box", json!({"x": x, "y": y, "w": w, "text": text, "size": size})))
    }

    /// The id of the shape named `name` on the current slide (any depth).
    fn named(&mut self, name: &str) -> u64 {
        let s = self.tool("inspect_slide", json!({}));
        fn find(v: &Value, name: &str) -> Option<u64> {
            for sh in v.as_array()? {
                if sh["name"] == name {
                    return sh["id"].as_u64();
                }
                if let Some(id) = find(&sh["children"], name) {
                    return Some(id);
                }
            }
            None
        }
        find(&s["shapes"], name).unwrap_or_else(|| panic!("no shape named {name}"))
    }
}

/// The script. Coordinates are points on a 960 × 540 slide.
fn build() -> Mcp {
    let mut m = Mcp::new();
    m.tool("new_presentation", json!({}));
    m.cmd("design.kit", json!({"theme": "Harbor"}));
    let first = m.tool("inspect_slide", json!({}));
    let (title, subtitle) = (Mcp::id(&first["shapes"][0]), Mcp::id(&first["shapes"][1]));
    m.tool("set_text", json!({"id": title, "text": "Presenting"}));
    m.tool("set_text", json!({"id": subtitle, "text": "Phase 5 sample deck, built through MCP only"}));
    m.cmd("slide.notes", json!({"text": "Welcome. Ten minutes: Smart Animate, rehearsing, and live polls."}));

    // 2. Three steps in a row: an auto layout frame.
    m.tool("add_slide", json!({"layout": "titleOnly", "title": "Three steps, side by side"}));
    let mut cards = vec![];
    for (i, (name, color)) in [("Plan", "#1B7FA6"), ("Build", "#36B3A8"), ("Ship", "#F78154")].iter().enumerate() {
        let id = m.shape("roundRect", 80 + i as u32 * 260, 160, 220, 96, color);
        m.tool("set_text", json!({"id": id, "text": name}));
        m.cmd("shape.rename", json!({"id": id, "name": name}));
        cards.push(id);
    }
    let frame = Mcp::id(&m.cmd("layout.set", json!({"ids": cards, "flow": "horizontal", "gap": 24, "padding": 20})));
    m.cmd("shape.rename", json!({"id": frame, "name": "Steps"}));
    m.cmd("slide.notes", json!({"text": "Each step is a card in one auto layout frame."}));

    // 3. The same slide duplicated, the frame turned into a column and the last card done:
    // Smart Animate moves each card from the row to the column.
    m.cmd("slide.duplicate", json!({}));
    let steps = m.named("Steps");
    m.cmd("layout.set", json!({"ids": [steps], "flow": "vertical", "gap": 10}));
    let ship = m.named("Ship");
    m.cmd("shape.fill", json!({"ids": [ship], "color": "#2EA36F"}));
    let t = Mcp::id(&m.tool("inspect_slide", json!({}))["shapes"][0]);
    m.tool("set_text", json!({"id": t, "text": "Three steps, one after another"}));
    m.cmd("transition.set", json!({"kind": "smartAnimate", "option": "easeInOut", "duration": 900}));
    let pairs = m.cmd("transition.smartPairs", json!({}));
    assert!(pairs.as_array().unwrap().iter().filter(|p| p["depth"] == 1).count() >= 3, "the cards match one by one: {pairs}");
    m.cmd("slide.notes", json!({"text": "Same frame, now vertical: the cards move one by one."}));

    // 4. A switch component with two variants (the mains sit on this slide).
    m.tool("add_slide", json!({"layout": "titleOnly", "title": "A switch with two states"}));
    let variant =
        |m: &mut Mcp, y: u32, on: bool| {
            let track = m.shape("roundRect", 100, y, 180, 84, if on { "#2EA36F" } else { "#B8C2CC" });
            m.cmd("shape.rename", json!({"id": track, "name": "Track"}));
            let knob = m.shape("ellipse", if on { 204 } else { 108 }, y + 8, 68, 68, "#FFFFFF");
            m.cmd("shape.rename", json!({"id": knob, "name": "Knob"}));
            let state = if on { "On" } else { "Off" };
            Mcp::id(&m.cmd(
                "component.create",
                json!({"ids": [track, knob], "name": format!("Switch {state}"), "set": "Switch", "variant": {"State": state}}),
            ))
        };
    let off = variant(&mut m, 170, false);
    let _on = variant(&mut m, 320, true);
    m.text(400, 200, 460, "Two variants of one component. The next slides switch an instance from Off to On.", 20);

    // 5–6. An instance Off, then a duplicate with the instance On: Smart Animate matches the
    // instance's layers by name and slides the knob across.
    m.tool("add_slide", json!({"layout": "titleOnly", "title": "Off"}));
    let inst = Mcp::id(&m.cmd("component.insert", json!({"component": off, "at": [390, 230]})));
    m.cmd("shape.rename", json!({"id": inst, "name": "Switch"}));
    m.cmd("slide.duplicate", json!({}));
    let inst = m.named("Switch");
    m.cmd("instance.set", json!({"ids": [inst], "variant": {"State": "On"}}));
    let t = Mcp::id(&m.tool("inspect_slide", json!({}))["shapes"][0]);
    m.tool("set_text", json!({"id": t, "text": "On"}));
    m.cmd("transition.set", json!({"kind": "smartAnimate", "option": "bouncy", "duration": 700}));

    // 7. A live poll (Labs), with a prototype link back to the steps.
    m.cmd("labs.set", json!({"interactive": true}));
    m.tool("add_slide", json!({"layout": "titleOnly", "title": "Quick poll"}));
    let poll = Mcp::id(&m.cmd(
        "interactive.poll",
        json!({"question": "Which step takes longest?", "options": ["Plan", "Build", "Ship"], "rect": [60, 130, 560, 360]}),
    ));
    for c in [2, 2, 1, 2, 3, 2, 1] {
        m.cmd("interactive.vote", json!({"id": poll, "choice": c}));
    }
    let back = m.shape("roundRect", 680, 400, 220, 64, "#1B7FA6");
    m.tool("set_text", json!({"id": back, "text": "Back to the steps"}));
    m.cmd("interactive.link", json!({"ids": [back], "slide": 1, "animation": "smartAnimate", "duration": 600}));
    m.cmd("slide.notes", json!({"text": "Click an option to vote; the bars update and the votes stay in the deck."}));

    // 8. An alignment scale (Labs).
    m.tool("add_slide", json!({"layout": "titleOnly", "title": "Are we ready?"}));
    let scale = Mcp::id(&m.cmd(
        "interactive.scale",
        json!({"question": "Ready to ship this quarter?", "low": "Not yet", "high": "Ship it", "steps": 5, "rect": [80, 130, 800, 360]}),
    ));
    for c in [4, 5, 3, 4, 4, 5, 2, 4] {
        m.cmd("interactive.vote", json!({"id": scale, "choice": c}));
    }

    // The talk: ten minutes, with rehearsed times for the first slides.
    m.cmd("show.target", json!({"minutes": 10}));
    m.cmd("show.rehearsal", json!({"timings": [{"index": 0, "after": 45000}, {"index": 1, "after": 60000}, {"index": 2, "after": 50000}]}));
    let pace = m.cmd("show.pace", json!({"index": 2, "elapsed": 160, "slideElapsed": 20}));
    assert_eq!(pace["status"], "behind", "{pace}");
    m
}

fn saved(m: &mut Mcp, tag: &str) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("deckcraft-phase5-{}-{tag}.deckcraft", std::process::id()));
    m.tool("save_presentation", json!({"path": path.to_string_lossy()}));
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).ok();
    bytes
}

fn sample_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/phase-5.deckcraft")
}

fn load(bytes: &[u8]) -> Presentation {
    deckcraft_format::load(bytes).unwrap()
}

#[test]
fn the_sample_deck_is_what_the_mcp_script_builds() {
    let built = saved(&mut build(), "sample");
    if std::env::var_os("DECKCRAFT_BLESS_GOLDEN").is_some() {
        std::fs::write(sample_path(), &built).unwrap();
    }
    let stored =
        std::fs::read(sample_path()).unwrap_or_else(|e| panic!("{}: {e}; run with DECKCRAFT_BLESS_GOLDEN=1 to write it", sample_path().display()));
    assert!(load(&built) == load(&stored), "samples/phase-5.deckcraft is not what the script builds; bless it if the script changed on purpose");
}

#[test]
fn the_script_builds_the_same_deck_every_time() {
    let (a, b) = (saved(&mut build(), "a"), saved(&mut build(), "b"));
    assert!(load(&a) == load(&b), "two runs of the script gave different decks");
}

fn all(shapes: &[Shape]) -> Vec<&Shape> {
    let mut v = vec![];
    deckcraft_model::walk(shapes, &mut |s, _| v.push(s));
    v
}

/// Every Phase 5 feature the script used is in the saved deck, not only in the session.
#[test]
fn each_phase_5_feature_leaves_its_mark_in_the_deck() {
    let doc = load(&saved(&mut build(), "features"));
    assert_eq!(doc.slides.len(), 8);
    let kind = |i: usize| doc.slides[i].transition.as_ref().map(|t| t.kind.clone()).unwrap_or_default();
    assert_eq!((kind(2).as_str(), kind(5).as_str()), ("smartAnimate", "smartAnimate"));
    // The duplicated slide's layers keep their nodes, so they match across the slides.
    let pairs = deckcraft_anim::smart_pairs(&doc.slides[1], &doc.slides[2]);
    assert!(pairs.iter().filter(|p| p.depth == 1 && p.by == deckcraft_anim::SmartMatch::Node).count() >= 3, "{pairs:?}");
    let switch = deckcraft_anim::smart_pairs(&doc.slides[4], &doc.slides[5]);
    assert!(switch.iter().any(|p| p.opened) && switch.iter().filter(|p| p.depth == 1).count() >= 2, "{switch:?}");
    assert_eq!(doc.show.target_secs, Some(600));
    assert_eq!(doc.slides[1].transition.as_ref().and_then(|t| t.advance_after_ms), Some(60000));
    assert!(!doc.slides[0].notes.text().is_empty());
    let poll = all(&doc.slides[6].shapes).into_iter().find(|s| s.interactive.is_some()).unwrap();
    assert_eq!(poll.interactive.as_ref().unwrap().votes, vec![2, 4, 1]);
    assert!(all(&doc.slides[6].shapes).iter().any(|s| s.proto.is_some() && s.click.is_some()));
    let scale = all(&doc.slides[7].shapes).into_iter().find(|s| s.interactive.is_some()).unwrap();
    assert_eq!(scale.interactive.as_ref().unwrap().average(), Some(3.875));
}
