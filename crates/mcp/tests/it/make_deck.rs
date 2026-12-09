//! `make_deck` beyond the sample: the JSON outline, the theme and mode, adding to an open deck,
//! and outlines it must refuse or cut down. The 20-slide budget is an ignored timing test:
//! `cargo test --release -p deckcraft-mcp --test it make_deck_timing -- --ignored --nocapture`.

use deckcraft_mcp::{Headless, Server};
use serde_json::{Value, json};

fn server() -> Server {
    Server::new(Box::new(Headless::new()))
}

fn call(s: &mut Server, name: &str, arguments: Value) -> (bool, Vec<Value>) {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}});
    let reply: Value = serde_json::from_str(&s.handle_line(&line.to_string()).unwrap()).unwrap();
    (reply["result"]["isError"] == true, reply["result"]["content"].as_array().cloned().unwrap_or_default())
}

fn cmd(s: &mut Server, command: &str, params: Value) -> Value {
    let (err, c) = call(s, "run_command", json!({"command": command, "params": params}));
    assert!(!err, "{command}: {c:?}");
    serde_json::from_str(c[0]["text"].as_str().unwrap()).unwrap_or(Value::Null)
}

fn summary(c: &[Value]) -> Value {
    serde_json::from_str(c[0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn a_json_outline_in_another_theme_and_mode() {
    let mut s = server();
    let outline = json!({
        "theme": "Ember",
        "mode": "Dark",
        "slides": [
            {"title": "Launch plan", "subtitle": "Spring 2027", "kicker": "PRODUCT", "notes": "Hello"},
            {"title": "How we get there", "items": [{"heading": "Plan", "body": "Agree the scope"}, {"heading": "Build", "body": "Two sprints"}]},
            {"title": "Timeline", "layout": "timeline", "items": [{"heading": "March", "body": "Beta"}, {"heading": "April", "body": "Launch"}]},
            {"title": "One number", "stats": [{"value": "1.2M", "label": "people reached"}]},
            {"title": "Thank you"}
        ]
    });
    let (err, c) = call(&mut s, "make_deck", json!({"outline": outline, "previews": 0}));
    assert!(!err, "{c:?}");
    let sum = summary(&c);
    let layouts: Vec<&str> = sum["slides"].as_array().unwrap().iter().map(|x| x["layout"].as_str().unwrap()).collect();
    assert_eq!(layouts, ["title", "twoColumns", "timeline", "bigNumber", "closing"]);
    assert_eq!(c.len(), 1, "no previews asked for");
    let doc = cmd(&mut s, "document.inspect", json!({}));
    assert_eq!(doc["slides"].as_array().unwrap().len(), 5);
    let vars = cmd(&mut s, "variable.list", json!({}));
    let theme = vars["collections"].as_array().unwrap().iter().find(|c| c["name"] == "Theme").cloned().unwrap();
    let dark = theme["modes"].as_array().unwrap().iter().find(|m| m["name"] == "Dark").unwrap()["id"].clone();
    assert_eq!(theme["mode"], dark, "the deck is in Dark mode: {theme}");
    let first = cmd(&mut s, "slide.inspect", json!({"index": 0}));
    let texts: Vec<&str> = first["shapes"].as_array().unwrap().iter().filter_map(|x| x["text"].as_str()).collect();
    assert_eq!(texts, ["PRODUCT", "Launch plan", "Spring 2027"]);
    assert_eq!(first["notes"], "Hello");
    // The timeline's badges count the items given; the other two steps are removed.
    let tl = cmd(&mut s, "slide.inspect", json!({"index": 2}));
    let texts: Vec<&str> = tl["shapes"].as_array().unwrap().iter().filter_map(|x| x["text"].as_str()).collect();
    assert_eq!(texts, ["Timeline", "1", "March", "Beta", "2", "April", "Launch"]);
    // Previews: one per slide.
    let (_, c) = call(&mut s, "make_deck", json!({"outline": "# One\n## Two\n- a", "previews": 0.25}));
    assert_eq!(c.iter().filter(|x| x["type"] == "image").count(), 2);
}

#[test]
fn adding_to_the_open_deck_keeps_its_slides() {
    let mut s = server();
    cmd(&mut s, "file.new", json!({}));
    cmd(&mut s, "slide.new", json!({"layout": "blank"}));
    let (err, c) = call(&mut s, "make_deck", json!({"outline": "# Added\n## More\n- x", "new": false, "previews": 0}));
    assert!(!err, "{c:?}");
    let sum = summary(&c);
    assert_eq!(sum["slides"][0]["index"], 2);
    assert_eq!(cmd(&mut s, "document.inspect", json!({}))["slides"].as_array().unwrap().len(), 4);
}

#[test]
fn outlines_it_must_refuse_or_cut_down() {
    let mut s = server();
    cmd(&mut s, "file.new", json!({}));
    for bad in [json!(null), json!(42), json!({"slides": []}), json!(""), json!("no headings at all")] {
        let (err, _) = call(&mut s, "make_deck", json!({"outline": bad}));
        assert!(err, "{bad}");
    }
    // An unknown layout is refused before anything is made.
    let before = cmd(&mut s, "document.inspect", json!({}))["slides"].as_array().unwrap().len();
    let (err, c) = call(&mut s, "make_deck", json!({"outline": {"slides": [{"title": "A"}, {"title": "B", "layout": "nope"}]}}));
    assert!(err && c[0]["text"].as_str().unwrap().contains("nope"), "{c:?}");
    assert_eq!(cmd(&mut s, "document.inspect", json!({}))["slides"].as_array().unwrap().len(), before);
    // A huge outline is cut to 200 slides, long text to 2,000 characters, lists to 12.
    let mut md = String::from("# Big\n");
    for i in 0..300 {
        md.push_str(&format!("## Slide {i}\n"));
    }
    let o = deckcraft_mcp::deck_flow::Outline::parse(&json!(md)).unwrap();
    assert_eq!(o.slides.len(), 200);
    let long = format!("# {}\n## L\n{}", "x".repeat(5000), "- y\n".repeat(40));
    let o = deckcraft_mcp::deck_flow::Outline::parse(&json!(long)).unwrap();
    assert_eq!(o.slides[0].title.chars().count(), 2000);
    assert_eq!(o.slides[1].bullets.len(), 12);
}

#[test]
fn the_markdown_outline_reads_every_kind_of_line() {
    let md = "Theme: Slate\nMode: Dark\n\n# Title\nSub\nNotes: n1\nn2\n## Cards {layout=fourUp}\n### A\na\n### B\n## Nums\n- 12% — up\n- 3x: faster\n- plain bullet\n## Q\n> said\n— someone\n![a picture](x)\n";
    let o = deckcraft_mcp::deck_flow::Outline::parse(&json!(md)).unwrap();
    assert_eq!((o.theme.as_deref(), o.mode.as_deref()), (Some("Slate"), Some("Dark")));
    assert_eq!(o.slides.len(), 4);
    assert_eq!((o.slides[0].subtitle.as_str(), o.slides[0].notes.as_str()), ("Sub", "n1\nn2"));
    assert_eq!(o.slides[1].layout.as_deref(), Some("fourUp"));
    assert_eq!(o.slides[1].items, vec![("A".into(), "a".into()), ("B".into(), String::new())]);
    assert_eq!(o.slides[2].stats, vec![("12%".into(), "up".into()), ("3x".into(), "faster".into())]);
    assert_eq!(o.slides[2].bullets, vec!["plain bullet".to_string()]);
    assert_eq!((o.slides[3].quote.as_str(), o.slides[3].attribution.as_str()), ("said", "someone"));
    assert_eq!(o.slides[3].images, vec!["a picture".to_string()]);
}

/// The budget: a 20-slide outline made into a deck (with previews at half size) in under 2 s on a
/// release build.
#[test]
#[ignore = "timing; run with --release"]
fn make_deck_timing() {
    let mut md = String::from("Theme: Harbor\n# Twenty slides\nA subtitle\n");
    for i in 1..20 {
        match i % 5 {
            0 => md.push_str(&format!("## Section {i}\nWhat comes next\n")),
            1 => md.push_str(&format!("## Points {i}\n- one\n- two\n- three\n")),
            2 => md.push_str(&format!("## Cards {i}\n### A\nx\n### B\ny\n### C\nz\n")),
            3 => md.push_str(&format!("## Numbers {i}\n- 1 — a\n- 2 — b\n- 3 — c\n")),
            _ => md.push_str(&format!("## Quote {i}\n> Said well.\n— Someone\n")),
        }
    }
    let mut times = vec![];
    for _ in 0..7 {
        let mut s = server();
        let t = std::time::Instant::now();
        let (err, c) = call(&mut s, "make_deck", json!({"outline": md, "previews": 0.5}));
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        assert!(!err && c.len() == 21, "{c:?}");
    }
    let mut no_previews = vec![];
    for _ in 0..7 {
        let mut s = server();
        let t = std::time::Instant::now();
        call(&mut s, "make_deck", json!({"outline": md, "previews": 0}));
        no_previews.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    no_previews.sort_by(f64::total_cmp);
    println!("make_deck, 20 slides: median {:.1} ms with previews (slowest {:.1}), {:.1} ms without", times[3], times[6], no_previews[3]);
    assert!(times[3] < 2000.0, "budget 2 s");
}
