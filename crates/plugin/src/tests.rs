//! The sandbox on modules written in WebAssembly text: what a plugin can do, and what a hostile
//! one can't (endless loops, memory bombs, bad calls, unknown imports, out-of-bounds pointers).

use super::*;

/// A host that records calls and answers `echo` with its params.
#[derive(Default)]
struct Rec {
    calls: Vec<(String, String)>,
    notes: Vec<String>,
}

impl Host for Rec {
    fn call(&mut self, command: &str, params: &str) -> Result<String, String> {
        self.calls.push((command.into(), params.into()));
        match command {
            "echo" => Ok(params.to_string()),
            "slow" => {
                std::thread::sleep(std::time::Duration::from_millis(30));
                Ok("{}".into())
            }
            _ => Err(format!("no command `{command}`")),
        }
    }
    fn selection(&mut self) -> String {
        r#"{"slide":0,"shapes":[7]}"#.into()
    }
    fn notify(&mut self, message: &str) {
        self.notes.push(message.into());
    }
}

/// A module with the standard imports, one page of memory, `data` at offset 1024 and `body` as
/// `slidecraft_run`'s body.
fn module(data: &[(u32, &str)], body: &str) -> String {
    let data: String = data.iter().map(|(at, s)| format!("(data (i32.const {at}) \"{s}\")\n")).collect();
    format!(
        r#"(module
  (import "slidecraft" "call" (func $call (param i32 i32 i32 i32) (result i32)))
  (import "slidecraft" "selection" (func $selection (result i32)))
  (import "slidecraft" "reply_len" (func $reply_len (result i32)))
  (import "slidecraft" "reply_read" (func $reply_read (param i32 i32) (result i32)))
  (import "slidecraft" "log" (func $log (param i32 i32)))
  (import "slidecraft" "notify" (func $notify (param i32 i32)))
  (import "slidecraft" "set_output" (func $set_output (param i32 i32)))
  (memory (export "memory") 1)
  {data}
  (func (export "slidecraft_run") (param $len i32) (result i32)
    {body}))"#
    )
}

fn limits() -> Limits {
    Limits { fuel: 50_000_000, time_ms: 2_000, memory_bytes: 1024 * 1024, ..Limits::default() }
}

fn go(wat: &str, input: &str) -> (Result<RunOutput, PluginError>, Rec) {
    let mut h = Rec::default();
    let r = run(wat.as_bytes(), input, &limits(), &mut h);
    (r, h)
}

#[test]
fn a_plugin_reads_its_input_calls_commands_and_returns_output() {
    // Copy the input to 0, echo it through the host, copy the reply to 4096, output it.
    let body = r#"
    (drop (call $reply_read (i32.const 0) (local.get $len)))
    (drop (call $call (i32.const 1024) (i32.const 4) (i32.const 0) (local.get $len)))
    (call $set_output (i32.const 4096) (call $reply_read (i32.const 4096) (call $reply_len)))
    (call $notify (i32.const 1028) (i32.const 5))
    (call $log (i32.const 1028) (i32.const 5))
    (i32.const 0)"#;
    let (r, h) = go(&module(&[(1024, "echoHello")], body), r#"{"x":1}"#);
    let out = r.unwrap();
    assert_eq!(out.output, r#"{"x":1}"#);
    assert_eq!(out.logs, vec!["Hello".to_string()]);
    assert_eq!(h.calls, vec![("echo".to_string(), r#"{"x":1}"#.to_string())]);
    assert_eq!(h.notes, vec!["Hello".to_string()]);
    assert!(out.calls >= 4 && out.fuel > 0);
}

#[test]
fn a_refused_command_comes_back_as_status_one_with_the_reason() {
    let body = r#"
    (if (i32.ne (call $call (i32.const 1024) (i32.const 4) (i32.const 0) (i32.const 0)) (i32.const 1)) (then unreachable))
    (call $set_output (i32.const 4096) (call $reply_read (i32.const 4096) (call $reply_len)))
    (i32.const 0)"#;
    let (r, _) = go(&module(&[(1024, "nope")], body), "{}");
    assert_eq!(r.unwrap().output, "no command `nope`");
}

#[test]
fn a_failing_run_reports_its_message() {
    let body = r#"(call $set_output (i32.const 1024) (i32.const 6)) (i32.const 3)"#;
    let (r, _) = go(&module(&[(1024, "Broken")], body), "{}");
    assert_eq!(r.unwrap_err(), PluginError::Failed("Broken".into()));
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    let (r, _) = go(&module(&[], "(loop $l (br $l)) (i32.const 0)"), "{}");
    assert_eq!(r.unwrap_err(), PluginError::OutOfFuel);
}

#[test]
fn an_endless_loop_with_plenty_of_fuel_runs_out_of_time() {
    let wat = module(&[], "(loop $l (br $l)) (i32.const 0)");
    let l = Limits { fuel: Limits::MAX_FUEL, time_ms: 200, ..limits() };
    let t = std::time::Instant::now();
    let r = run(wat.as_bytes(), "{}", &l, &mut Rec::default());
    assert_eq!(r.unwrap_err(), PluginError::OutOfTime(200));
    assert!(t.elapsed() < std::time::Duration::from_secs(5), "stopped close to its limit: {:?}", t.elapsed());
}

#[test]
fn slow_commands_count_against_the_time_limit() {
    let body = r#"(loop $l (drop (call $call (i32.const 1024) (i32.const 4) (i32.const 0) (i32.const 0))) (br $l)) (i32.const 0)"#;
    let l = Limits { time_ms: 100, ..limits() };
    let r = run(module(&[(1024, "slow")], body).as_bytes(), "{}", &l, &mut Rec::default());
    assert_eq!(r.unwrap_err(), PluginError::OutOfTime(100));
}

#[test]
fn a_memory_bomb_is_stopped_at_the_cap() {
    // Grow by 64 KiB pages until growth fails, then trap: the cap (1 MiB) is reached, not the host's memory.
    let body = r#"(loop $l (br_if $l (i32.ne (memory.grow (i32.const 1)) (i32.const -1)))) unreachable"#;
    let (r, _) = go(&module(&[], body), "{}");
    assert!(matches!(r, Err(PluginError::Trap(_) | PluginError::OutOfMemory)), "{r:?}");
    // A module that asks for more memory than the cap up front can't start.
    let big = module(&[], "(i32.const 0)").replace("(memory (export \"memory\") 1)", "(memory (export \"memory\") 1000)");
    let (r, _) = go(&big, "{}");
    assert_eq!(r.unwrap_err(), PluginError::OutOfMemory);
}

#[test]
fn bad_pointers_and_lengths_trap_instead_of_reading_host_memory() {
    for body in [
        "(drop (call $call (i32.const 65530) (i32.const 100) (i32.const 0) (i32.const 0))) (i32.const 0)",
        "(drop (call $call (i32.const -1) (i32.const 4) (i32.const 0) (i32.const 0))) (i32.const 0)",
        "(drop (call $reply_read (i32.const 65535) (i32.const 1000))) (i32.const 0)",
        "(call $log (i32.const 0) (i32.const -1)) (i32.const 0)",
        "(call $set_output (i32.const 0) (i32.const 2000000000)) (i32.const 0)",
    ] {
        let (r, h) = go(&module(&[], body), "{}");
        assert!(r.is_err(), "{body}: {r:?}");
        assert!(h.calls.is_empty(), "{body}");
    }
}

#[test]
fn invalid_utf8_and_too_many_calls_or_logs_fail_the_run() {
    let (r, _) = go(&module(&[(1024, "\\ff\\fe")], "(call $notify (i32.const 1024) (i32.const 2)) (i32.const 0)"), "{}");
    assert!(matches!(r, Err(PluginError::Trap(_))), "{r:?}");
    let l = Limits { max_calls: 10, ..limits() };
    let calls = module(&[], "(loop $l (drop (call $reply_len)) (br $l)) (i32.const 0)");
    assert!(matches!(run(calls.as_bytes(), "{}", &l, &mut Rec::default()), Err(PluginError::Limit(_))));
    let logs = module(&[(1024, "x")], "(loop $l (call $log (i32.const 1024) (i32.const 1)) (br $l)) (i32.const 0)");
    assert!(matches!(run(logs.as_bytes(), "{}", &limits(), &mut Rec::default()), Err(PluginError::Limit(_))));
}

#[test]
fn modules_that_ask_for_more_than_slidecraft_gives_are_refused() {
    let wasi = r#"(module (import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))
      (memory (export "memory") 1) (func (export "slidecraft_run") (param i32) (result i32) (i32.const 0)))"#;
    assert!(matches!(check_module(wasi.as_bytes(), &limits()), Err(PluginError::InvalidModule(m)) if m.contains("wasi_snapshot_preview1")));
    let sig = r#"(module (import "slidecraft" "call" (func (param i32) (result i32)))
      (memory (export "memory") 1) (func (export "slidecraft_run") (param i32) (result i32) (i32.const 0)))"#;
    assert!(matches!(check_module(sig.as_bytes(), &limits()), Err(PluginError::InvalidModule(m)) if m.contains("wrong signature")));
    let no_entry = r#"(module (memory (export "memory") 1))"#;
    assert!(check_module(no_entry.as_bytes(), &limits()).is_err());
    let no_memory = r#"(module (func (export "slidecraft_run") (param i32) (result i32) (i32.const 0)))"#;
    assert!(check_module(no_memory.as_bytes(), &limits()).is_err());
    for junk in [&b"\0asm\x01\0\0\0garbage"[..], b"not wasm at all", &[0xff, 0xfe, 0x00]] {
        assert!(matches!(check_module(junk, &limits()), Err(PluginError::InvalidModule(_))));
    }
    let tiny = Limits { module_bytes: 10, ..limits() };
    assert!(matches!(check_module(module(&[], "(i32.const 0)").as_bytes(), &tiny), Err(PluginError::InvalidModule(m)) if m.contains("larger")));
}

#[test]
fn an_endless_start_function_is_stopped() {
    let wat = r#"(module (memory (export "memory") 1) (func $s (loop $l (br $l))) (start $s)
      (func (export "slidecraft_run") (param i32) (result i32) (i32.const 0)))"#;
    let r = run(wat.as_bytes(), "{}", &limits(), &mut Rec::default());
    assert_eq!(r.unwrap_err(), PluginError::OutOfFuel);
}

#[test]
fn deep_recursion_traps() {
    let wat = r#"(module (memory (export "memory") 1) (func $f (call $f))
      (func (export "slidecraft_run") (param i32) (result i32) (call $f) (i32.const 0)))"#;
    let r = run(wat.as_bytes(), "{}", &limits(), &mut Rec::default());
    assert!(matches!(r, Err(PluginError::Trap(_))), "{r:?}");
}

#[test]
fn manifests_are_checked() {
    let ok = r#"{"id": "org.example.t", "name": "T", "main": "t.wat",
      "permissions": {"access": "write", "commands": ["slide.*"]},
      "commands": [{"id": "go", "label": "Go", "params": [{"name": "case", "type": "select", "options": ["A", "B"], "default": "A"}]}]}"#;
    let m = Manifest::parse(ok).unwrap();
    assert!(m.permissions.allows("slide.new") && !m.permissions.allows("file.save"));
    assert!(!m.permissions.files);
    let c = m.command(None).unwrap();
    assert_eq!(c.resolve_params(&serde_json::json!({})).unwrap(), serde_json::json!({"case": "A"}));
    assert!(c.resolve_params(&serde_json::json!({"case": "C"})).is_err());
    assert!(c.resolve_params(&serde_json::json!({"other": 1})).is_err());
    let bare = Manifest::parse(r#"{"id": "a", "name": "A", "main": "a.wasm"}"#).unwrap();
    assert_eq!(bare.commands.len(), 1);
    assert_eq!(bare.permissions.access, Access::Read);
    for bad in [
        r#"{"id": "", "name": "A", "main": "a.wasm"}"#,
        r#"{"id": "a b", "name": "A", "main": "a.wasm"}"#,
        r#"{"id": "a", "name": "A", "main": "../a.wasm"}"#,
        r#"{"id": "a", "name": "A", "main": "/etc/a.wasm"}"#,
        r#"{"id": "a", "name": "A", "main": "a.exe"}"#,
        r#"{"id": "a", "name": "A", "main": "a.wasm", "api": 99}"#,
        r#"{"id": "a", "name": "", "main": "a.wasm"}"#,
        r#"{"id": "a", "name": "A", "main": "a.wasm", "commands": [{"id": "x", "label": "X"}, {"id": "x", "label": "Y"}]}"#,
        "[]",
        "not json",
    ] {
        assert!(Manifest::parse(bad).is_err(), "{bad}");
    }
}
