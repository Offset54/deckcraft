//! Plugins through the engine: the sample plugin, one undo step per run, the policy (permissions,
//! denied commands, read-only access, files only when granted) and hostile plugins that must
//! leave the deck as it was.

use serde_json::{Value, json};

use crate::Session;

/// The sample plugin's folder.
fn stamp_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/examples/stamp")
}

const STAMP: &str = "io.github.offset54.slidecraft.examples.stamp";

fn deck(slides: usize) -> Session {
    let mut s = Session::with_new();
    for _ in 1..slides {
        s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    }
    s
}

fn doc(s: &Session) -> std::sync::Arc<deckcraft_model::Presentation> {
    s.active().unwrap().doc.clone()
}

/// A plugin given as WebAssembly text: `body` is `slidecraft_run`'s body, `data` strings at their offsets.
fn wat(data: &[(u32, &str)], body: &str) -> String {
    let data: String = data.iter().map(|(at, s)| format!("(data (i32.const {at}) \"{s}\")\n")).collect();
    format!(
        r#"(module
  (import "slidecraft" "call" (func $call (param i32 i32 i32 i32) (result i32)))
  (import "slidecraft" "reply_len" (func $reply_len (result i32)))
  (import "slidecraft" "reply_read" (func $reply_read (param i32 i32) (result i32)))
  (import "slidecraft" "set_output" (func $set_output (param i32 i32)))
  (memory (export "memory") 1)
  {data}
  (func (export "slidecraft_run") (param $len i32) (result i32)
    {body}))"#
    )
}

/// Call command `cmd` (at 1000) with params (at 2000); keep the reply as the output; return its status.
fn call_body(cmd_len: usize, params_len: usize) -> String {
    format!(
        "(local $st i32)
    (local.set $st (call $call (i32.const 1000) (i32.const {cmd_len}) (i32.const 2000) (i32.const {params_len})))
    (call $set_output (i32.const 4000) (call $reply_read (i32.const 4000) (i32.const 8000)))
    (local.get $st)"
    )
}

fn install(s: &mut Session, id: &str, access: &str, extra: Value, module: &str) -> Value {
    let mut manifest = json!({"id": id, "name": id, "main": "p.wat", "permissions": {"access": access}});
    if let (Some(m), Some(e)) = (manifest.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            m.insert(k.clone(), v.clone());
        }
    }
    s.execute("plugin.import", &json!({"manifest": manifest, "wat": module})).unwrap()
}

/// A plugin that runs `cmd` with `params` and fails when it is refused.
fn runs(s: &mut Session, id: &str, access: &str, extra: Value, cmd: &str, params: &str) -> crate::Result<Value> {
    let module = wat(&[(1000, cmd), (2000, &params.replace('"', "\\\""))], &call_body(cmd.len(), params.len()));
    install(s, id, access, extra, &module);
    s.execute("plugin.run", &json!({"id": id}))
}

#[test]
fn the_sample_plugin_stamps_every_slide_in_one_undo_step() {
    let mut s = deck(3);
    let r = s.execute("plugin.import", &json!({"path": stamp_dir().to_string_lossy()})).unwrap();
    assert_eq!(r["id"], STAMP);
    assert_eq!(r["permissions"]["access"], "write");
    let before = doc(&s);
    let undo_before = s.active().unwrap().history.undo.len();
    let out = s.execute("plugin.run", &json!({"id": STAMP, "params": {"label": "FOR REVIEW"}})).unwrap();
    assert_eq!(out["output"], json!({"stamped": 3}), "{out}");
    assert_eq!(out["logs"].as_array().unwrap().len(), 3);
    let after = doc(&s);
    for sl in &after.slides {
        let stamp = sl.shapes.iter().find(|x| x.name == "Stamp").expect("a stamp on every slide");
        assert_eq!(stamp.text.as_ref().unwrap().text(), "FOR REVIEW");
        let run = &stamp.text.as_ref().unwrap().paragraphs[0].runs[0].props;
        assert_eq!((run.size, run.bold), (Some(20.0), Some(true)));
    }
    assert_eq!(s.active().unwrap().selection.slide, 0, "back on the first slide");
    assert_eq!(s.active().unwrap().history.undo.len(), undo_before + 1, "one undo step");
    assert_eq!(s.plugin_messages.last().map(|m| m.1.as_str()), Some("Stamped every slide"));
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(*doc(&s), *before, "one undo takes every stamp off");
    // The default label.
    s.execute("plugin.run", &json!({"id": STAMP})).unwrap();
    assert!(doc(&s).slides.iter().all(|sl| sl.shapes.iter().any(|x| x.text.as_ref().is_some_and(|t| t.text() == "DRAFT"))));
    // A label the manifest doesn't offer, an unknown parameter or command.
    assert!(s.execute("plugin.run", &json!({"id": STAMP, "params": {"label": "SECRET"}})).is_err());
    assert!(s.execute("plugin.run", &json!({"id": STAMP, "params": {"other": 1}})).is_err());
    assert!(s.execute("plugin.run", &json!({"id": STAMP, "command": "nope"})).is_err());
}

#[test]
fn plugins_are_listed_kept_in_the_preferences_when_they_have_a_file_and_removed() {
    let mut s = deck(1);
    s.execute("plugin.import", &json!({"path": stamp_dir().to_string_lossy()})).unwrap();
    install(&mut s, "inline.one", "read", json!({}), &wat(&[], "(i32.const 0)"));
    let list = s.execute("plugin.list", &json!({})).unwrap();
    let ids: Vec<&str> = list["plugins"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
    assert_eq!(ids, vec![STAMP, "inline.one"]);
    assert_eq!(list["available"], true);
    // Only the one imported from a file is saved with the preferences.
    let saved = serde_json::to_value(&s.prefs).unwrap();
    let saved: Vec<&str> = saved["plugins"].as_array().unwrap().iter().filter_map(|p| p["manifest"]["id"].as_str()).collect();
    assert_eq!(saved, vec![STAMP]);
    // Importing the same id again replaces it.
    let again = install(&mut s, "inline.one", "write", json!({}), &wat(&[], "(i32.const 0)"));
    assert_eq!(again["replaced"], true);
    s.execute("plugin.remove", &json!({"id": "inline.one"})).unwrap();
    assert!(s.execute("plugin.run", &json!({"id": "inline.one"})).is_err());
    assert!(s.execute("plugin.remove", &json!({"id": "inline.one"})).is_err());
}

#[test]
fn a_plugin_reads_through_query_commands() {
    let mut s = deck(2);
    let out = runs(&mut s, "reader", "read", json!({}), "slide.inspect", r#"{"index":1}"#).unwrap();
    assert_eq!(out["output"]["index"], 1, "{out}");
    assert!(out["calls"].as_u64().unwrap() >= 2 && out["fuel"].as_u64().unwrap() > 0);
}

#[test]
fn the_policy_refuses_what_a_plugin_may_not_call_and_leaves_the_deck_alone() {
    let mut s = deck(1);
    let before = doc(&s);
    let refused = |s: &mut Session, id: &str, access: &str, extra: Value, cmd: &str, params: &str| {
        let e = runs(s, id, access, extra, cmd, params).unwrap_err().to_string();
        assert!(*doc(s) == *before, "{cmd}: the deck changed");
        e
    };
    // Read access can't edit.
    let e = refused(&mut s, "r1", "read", json!({}), "shape.insert", r#"{"preset":"rect","rect":[0,0,10,10]}"#);
    assert!(e.contains("may only read"), "{e}");
    // Not in its allowlist.
    let e = refused(&mut s, "r2", "write", json!({"permissions": {"access": "write", "commands": ["slide.*"]}}), "shape.insert", "{}");
    assert!(e.contains("asked permission"), "{e}");
    // Never, whatever its permissions.
    for (cmd, params) in [
        ("edit.undo", "{}"),
        ("file.save", "{}"),
        ("file.new", "{}"),
        ("plugin.run", r#"{"id":"r3"}"#),
        ("plugin.grant", r#"{"id":"r3","files":true}"#),
        ("show.fromStart", "{}"),
        ("view.pane", r#"{"pane":"comments"}"#),
        ("labs.set", r#"{"interactive":true}"#),
        ("picture.generateFill", r#"{"prompt":"x"}"#),
    ] {
        let e = refused(&mut s, "r3", "write", json!({}), cmd, params);
        assert!(e.contains("isn't available to plugins"), "{cmd}: {e}");
    }
    // A command that fails partway leaves nothing behind, and an unknown one is refused.
    let e = refused(&mut s, "r4", "write", json!({}), "nope.nope", "{}");
    assert!(e.contains("nope"), "{e}");
}

#[test]
fn files_need_the_manifest_to_ask_and_the_user_to_grant() {
    let dir = std::env::temp_dir().join(format!("slidecraft-plugin-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("dot.png");
    let mut img = image::RgbaImage::new(4, 4);
    img.put_pixel(1, 1, image::Rgba([200, 30, 30, 255]));
    img.save(&png).unwrap();
    let params = json!({"path": png.to_string_lossy()}).to_string();
    let asks = json!({"permissions": {"access": "write", "files": true}});
    let mut s = deck(1);
    let shapes = doc(&s).slides[0].shapes.len();
    // Without a grant, the path is refused by the file check, and nothing is inserted.
    let e = runs(&mut s, "pics", "write", asks.clone(), "insert.picture", &params).unwrap_err().to_string();
    assert!(e.contains("not granted"), "{e}");
    assert_eq!(doc(&s).slides[0].shapes.len(), shapes);
    // A plugin that didn't ask can't be granted.
    install(&mut s, "quiet", "write", json!({}), &wat(&[], "(i32.const 0)"));
    assert!(s.execute("plugin.grant", &json!({"id": "quiet", "files": true})).is_err());
    // Granted: it works; taken back: refused again.
    s.execute("plugin.grant", &json!({"id": "pics", "files": true})).unwrap();
    let list = s.execute("plugin.list", &json!({})).unwrap();
    let pics = list["plugins"].as_array().unwrap().iter().find(|p| p["id"] == "pics").unwrap().clone();
    assert_eq!(pics["filesGranted"], true);
    s.execute("plugin.run", &json!({"id": "pics"})).unwrap();
    assert_eq!(doc(&s).slides[0].shapes.len(), shapes + 1);
    s.execute("plugin.grant", &json!({"id": "pics", "files": false})).unwrap();
    assert!(s.execute("plugin.run", &json!({"id": "pics"})).is_err());
    // A new version asks again.
    s.execute("plugin.grant", &json!({"id": "pics", "files": true})).unwrap();
    runs(&mut s, "pics", "write", asks, "insert.picture", &params).unwrap_err();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hostile_plugins_change_nothing_and_add_no_undo_step() {
    let mut s = deck(1);
    let before = doc(&s);
    let undo = s.active().unwrap().history.undo.len();
    // Each edits first (a slide), then misbehaves.
    let edit = r#"(drop (call $call (i32.const 1000) (i32.const 9) (i32.const 2000) (i32.const 2)))"#;
    let cases = [
        ("loop", format!("{edit} (loop $l (br $l)) (i32.const 0)"), json!({"fuel": 5_000_000})),
        ("slow", format!("{edit} (loop $l (br $l)) (i32.const 0)"), json!({"fuel": 1e10, "timeMs": 150})),
        ("bomb", format!("{edit} (loop $l (br_if $l (i32.ne (memory.grow (i32.const 16)) (i32.const -1)))) unreachable"), json!({})),
        ("trap", format!("{edit} unreachable"), json!({})),
        ("fails", format!("{edit} (i32.const 7)"), json!({})),
        (
            "bad-pointer",
            format!("{edit} (drop (call $call (i32.const 65000) (i32.const 9999) (i32.const 0) (i32.const 0))) (i32.const 0)"),
            json!({}),
        ),
    ];
    for (name, body, limits) in cases {
        let module = wat(&[(1000, "slide.new"), (2000, "{}")], &body);
        install(&mut s, name, "write", json!({}), &module);
        let mut p = json!({"id": name});
        if let (Some(o), Some(l)) = (p.as_object_mut(), limits.as_object()) {
            o.extend(l.clone());
        }
        let t = std::time::Instant::now();
        let e = s.execute("plugin.run", &p).unwrap_err().to_string();
        assert!(t.elapsed() < std::time::Duration::from_secs(20), "{name} took {:?}", t.elapsed());
        assert!(*doc(&s) == *before, "{name}: the deck changed ({e})");
        assert_eq!(s.active().unwrap().history.undo.len(), undo, "{name}: an undo step was added");
        let expect = match name {
            "loop" => "instruction budget",
            "slow" => "ran out of time",
            "bomb" => "",
            "fails" => "status 7",
            _ => "crashed",
        };
        assert!(e.contains(expect), "{name}: {e}");
    }
    // Modules that ask for what SlideCraft doesn't give are refused at import.
    let wasi = r#"(module (import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))
      (memory (export "memory") 1) (func (export "slidecraft_run") (param i32) (result i32) (i32.const 0)))"#;
    let e = s.execute("plugin.import", &json!({"manifest": {"id": "wasi", "name": "W", "main": "w.wat"}, "wat": wasi})).unwrap_err();
    assert!(e.to_string().contains("wasi_snapshot_preview1"), "{e}");
    for bad in [
        json!({"manifest": {"id": "x", "name": "X", "main": "x.wasm"}, "wasm": "bm90IHdhc20="}),
        json!({"manifest": {"id": "x"}, "wat": "(module)"}),
        json!({}),
    ] {
        assert!(s.execute("plugin.import", &bad).is_err(), "{bad}");
    }
}

#[test]
fn every_plugin_command_is_reachable_and_documented() {
    for id in ["plugin.list", "plugin.import", "plugin.remove", "plugin.grant", "plugin.run"] {
        let c = crate::cmd::find_command(id).unwrap_or_else(|| panic!("{id}"));
        assert!(!c.params.is_empty(), "{id}");
    }
}

/// The budgets: an empty plugin run (compile, start, one call into it, the undo step) under 5 ms,
/// and a command called from a plugin costing under 20 µs more than the same command called
/// directly. `cargo test --release -p deckcraft-engine --lib plugin_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timing; run with --release"]
fn plugin_timing() {
    let mut s = deck(3);
    install(&mut s, "empty", "read", json!({}), &wat(&[], "(i32.const 0)"));
    let n = 10_000;
    let looped = format!(
        "(local $i i32) (loop $l (drop (call $call (i32.const 1000) (i32.const 8) (i32.const 2000) (i32.const 2))) (local.set $i (i32.add (local.get $i) (i32.const 1))) (br_if $l (i32.lt_u (local.get $i) (i32.const {n})))) (i32.const 0)"
    );
    install(&mut s, "calls", "read", json!({}), &wat(&[(1000, "labs.get"), (2000, "{}")], &looped));
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let empty = median((0..21).map(|_| timed(|| drop(s.execute("plugin.run", &json!({"id": "empty"})).unwrap()))).collect());
    let through = median((0..5).map(|_| timed(|| drop(s.execute("plugin.run", &json!({"id": "calls"})).unwrap()))).collect());
    let direct = median((0..5).map(|_| timed(|| (0..n).for_each(|_| drop(s.execute("labs.get", &json!({})).unwrap())))).collect());
    let per_call_us = (through - empty - direct) / f64::from(n) * 1000.0;
    println!("plugin: empty run {empty:.3} ms; {n} calls through a plugin {through:.1} ms vs direct {direct:.1} ms: {per_call_us:.2} µs more a call");
    assert!(empty < 5.0, "an empty run: {empty} ms");
    assert!(per_call_us < 20.0, "a call from a plugin: {per_call_us} µs more");
}

fn timed(f: impl FnOnce()) -> f64 {
    let t = std::time::Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}
