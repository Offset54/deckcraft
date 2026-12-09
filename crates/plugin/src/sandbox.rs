//! The sandbox: a plugin module runs in a metered WebAssembly interpreter (`wasmi`; no JIT) with
//! limits on instructions (fuel), memory and wall-clock time, and sees the outside world only
//! through the host functions below. There is no WASI: no file system, network, clock or
//! randomness. Adapted from FigCraft's `figcraft-plugin` sandbox (MIT OR Apache-2.0); the time
//! limit is SlideCraft's.
//!
//! # ABI (version 1)
//!
//! The module exports its `memory` and `slidecraft_run(input_len: i32) -> i32`. Host functions are
//! imported from the module `slidecraft`; strings are UTF-8 `(ptr, len)` pairs in the plugin's
//! memory.
//!
//! | Import | Signature | Does |
//! |---|---|---|
//! | `call` | `(cmd_ptr, cmd_len, params_ptr, params_len) -> i32` | Runs a command with JSON params. 0: ok, the reply holds the result JSON; 1: refused or failed, the reply holds the message. |
//! | `selection` | `() -> i32` | The reply becomes `{slide, shapes}` (the current slide's index and the selected shape ids); returns its length. |
//! | `reply_len` | `() -> i32` | Length of the reply. |
//! | `reply_read` | `(ptr, len) -> i32` | Copies up to `len` bytes of the reply to `ptr`; returns the count. |
//! | `log` | `(ptr, len)` | A line for the run's log. |
//! | `notify` | `(ptr, len)` | A short message shown to the user. |
//! | `set_output` | `(ptr, len)` | The run's result (JSON or text), or its error message when it fails. |
//!
//! When `slidecraft_run` starts, the reply holds the input JSON (`input_len` bytes):
//! `{"api", "command", "params", "selection"}`. It returns 0 on success; anything else fails the
//! run (and the engine puts the document back).

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

#[cfg(not(target_arch = "wasm32"))]
use wasmi::{
    Caller, Config, Engine, Extern, FuncType, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, TrapCode, TypedFunc, TypedResumableCall, Val,
    ValType,
};

/// The module host functions are imported from.
pub const IMPORT_MODULE: &str = "slidecraft";
/// The exported entry point.
pub const ENTRY: &str = "slidecraft_run";

#[cfg(not(target_arch = "wasm32"))]
/// The host functions: (name, params, results), all i32.
const IMPORTS: &[(&str, usize, usize)] =
    &[("call", 4, 1), ("selection", 0, 1), ("reply_len", 0, 1), ("reply_read", 2, 1), ("log", 2, 0), ("notify", 2, 0), ("set_output", 2, 0)];

/// Fuel handed to the interpreter at a time; the clock is checked between slices (and at every
/// host call), so an endless loop stops within about one slice of its time limit.
#[cfg(not(target_arch = "wasm32"))]
const FUEL_SLICE: u64 = 2_000_000;

/// What a run may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Instruction budget (wasmi fuel). Each host call costs [`Limits::call_fuel`] more, plus one
    /// fuel per byte copied out of or into the plugin's memory.
    pub fuel: u64,
    pub call_fuel: u64,
    /// Wall-clock time for the whole run, host calls (the commands the plugin runs) included.
    pub time_ms: u64,
    /// Linear memory cap in bytes.
    pub memory_bytes: usize,
    /// Largest module accepted.
    pub module_bytes: usize,
    /// Host calls per run.
    pub max_calls: u32,
    /// Largest string passed either way (command params, results, logs).
    pub max_message: usize,
    /// Log lines kept per run. Exceeding a log limit fails the run.
    pub max_logs: usize,
    /// Largest log line in UTF-8 bytes.
    pub max_log_line_bytes: usize,
    /// Total log bytes kept per run.
    pub max_log_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            fuel: 1_000_000_000,
            call_fuel: 10_000,
            time_ms: 10_000,
            memory_bytes: 64 * 1024 * 1024,
            module_bytes: 16 * 1024 * 1024,
            max_calls: 100_000,
            max_message: 16 * 1024 * 1024,
            max_logs: 1000,
            max_log_line_bytes: 8 * 1024,
            max_log_bytes: 1024 * 1024,
        }
    }
}

impl Limits {
    /// Largest fuel, time and memory a caller may ask for (`plugin.run {fuel, timeMs}` lowers the
    /// defaults; nothing raises them past these).
    pub const MAX_FUEL: u64 = 10_000_000_000;
    pub const MAX_TIME_MS: u64 = 60_000;
}

/// Why a run failed.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PluginError {
    #[error("not a valid plugin module: {0}")]
    InvalidModule(String),
    #[error("the plugin ran out of its instruction budget (an endless loop?)")]
    OutOfFuel,
    #[error("the plugin ran out of time ({0} ms)")]
    OutOfTime(u64),
    #[error("the plugin used more than its memory limit")]
    OutOfMemory,
    #[error("the plugin crashed: {0}")]
    Trap(String),
    #[error("the plugin went over a limit: {0}")]
    Limit(String),
    #[error("{0}")]
    Failed(String),
    /// This build has no plugin runtime (the browser version).
    #[error("plugins run in the desktop app and the command line, not in the browser version")]
    Unavailable,
}

/// What the sandbox asks of its host (the engine): run commands, read the selection, log.
pub trait Host {
    /// Run `command` with `params` (JSON text): the result JSON, or why it was refused or failed.
    fn call(&mut self, command: &str, params: &str) -> Result<String, String>;
    /// The selection as JSON (`{slide, shapes}`).
    fn selection(&mut self) -> String;
    /// A message for the user.
    fn notify(&mut self, message: &str);
    /// An admitted line of the run's log (also in [`RunOutput::logs`]).
    fn log(&mut self, _line: &str) {}
}

/// A finished run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunOutput {
    /// What the plugin passed to `set_output` (empty when nothing).
    pub output: String,
    pub logs: Vec<String>,
    /// Host calls made.
    pub calls: u32,
    /// Fuel used.
    pub fuel: u64,
    /// Wall-clock time of the run, in microseconds.
    pub micros: u64,
}

#[cfg(not(target_arch = "wasm32"))]
/// A host call that needs the [`Host`]: the plugin is paused while the host answers it, so the
/// store never borrows the host.
enum Request {
    Call(String, String),
    Selection,
    Log(String),
    Notify(String),
}

#[cfg(not(target_arch = "wasm32"))]
struct State {
    limits: Limits,
    store_limits: StoreLimits,
    reply: Vec<u8>,
    out: RunOutput,
    log_bytes: usize,
    /// Fuel not yet handed to the interpreter.
    reserve: u64,
    /// When the run started (the time limit counts from here).
    started: Instant,
    /// A limit the host tripped (reported instead of the trap it causes).
    abort: Option<PluginError>,
    request: Option<Request>,
}

#[cfg(not(target_arch = "wasm32"))]
impl State {
    /// Make `bytes` the reply; returns its length.
    fn set_reply(&mut self, bytes: Vec<u8>) -> i32 {
        let max = self.limits.max_message;
        let bytes = if bytes.len() > max { format!("the result is larger than {max} bytes").into_bytes() } else { bytes };
        let len = i32::try_from(bytes.len()).unwrap_or(i32::MAX);
        self.reply = bytes;
        len
    }

    /// Answer a paused host call; the host function's result, if it has one.
    fn answer(&mut self, host: &mut dyn Host, request: Request) -> Option<i32> {
        match request {
            Request::Call(cmd, params) => {
                let (status, reply) = match host.call(&cmd, &params) {
                    Ok(v) => (0, v),
                    Err(m) => (1, m),
                };
                self.set_reply(reply.into_bytes());
                Some(status)
            }
            Request::Selection => Some(self.set_reply(host.selection().into_bytes())),
            Request::Log(line) => {
                host.log(&line);
                self.out.logs.push(line);
                None
            }
            Request::Notify(msg) => {
                host.notify(&msg);
                None
            }
        }
    }

    fn time_limit(&self) -> Duration {
        Duration::from_millis(self.limits.time_ms)
    }

    fn out_of_time(&self) -> bool {
        self.started.elapsed() > self.time_limit()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn engine() -> Engine {
    let mut c = Config::default();
    c.consume_fuel(true);
    Engine::new(&c)
}

#[cfg(not(target_arch = "wasm32"))]
fn func_type(params: usize, results: usize) -> FuncType {
    FuncType::new(vec![ValType::I32; params], vec![ValType::I32; results])
}

#[cfg(not(target_arch = "wasm32"))]
/// The module's bytes: a WebAssembly binary as it is, WebAssembly text (`.wat`) compiled.
pub fn module_bytes(bytes: &[u8], limits: &Limits) -> Result<Vec<u8>, PluginError> {
    if bytes.len() > limits.module_bytes {
        return Err(PluginError::InvalidModule(format!("larger than {} MB", limits.module_bytes / (1024 * 1024))));
    }
    if bytes.starts_with(b"\0asm") {
        return Ok(bytes.to_vec());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| PluginError::InvalidModule("neither a WebAssembly binary nor WebAssembly text".into()))?;
    let wasm = wat::parse_str(text).map_err(|e| PluginError::InvalidModule(format!("WebAssembly text: {e}")))?;
    if wasm.len() > limits.module_bytes {
        return Err(PluginError::InvalidModule(format!("larger than {} MB", limits.module_bytes / (1024 * 1024))));
    }
    Ok(wasm)
}

#[cfg(not(target_arch = "wasm32"))]
/// Compile and check a module: its size, that it imports only SlideCraft's host functions (no
/// WASI) and exports `memory` and `slidecraft_run`.
pub fn check_module(bytes: &[u8], limits: &Limits) -> Result<(), PluginError> {
    compile(&engine(), bytes, limits).map(|_| ())
}

#[cfg(not(target_arch = "wasm32"))]
fn compile(engine: &Engine, bytes: &[u8], limits: &Limits) -> Result<Module, PluginError> {
    let bytes = module_bytes(bytes, limits)?;
    let module = Module::new(engine, &bytes).map_err(|e| PluginError::InvalidModule(e.to_string()))?;
    for imp in module.imports() {
        let known = IMPORTS.iter().find(|(n, ..)| imp.module() == IMPORT_MODULE && *n == imp.name());
        match (known, imp.ty().func()) {
            (Some((_, p, r)), Some(ty)) if *ty == func_type(*p, *r) => {}
            (Some(_), _) => {
                return Err(PluginError::InvalidModule(format!("`{}.{}` is imported with the wrong signature", imp.module(), imp.name())));
            }
            (None, _) => {
                return Err(PluginError::InvalidModule(format!(
                    "it imports `{}.{}`, which SlideCraft doesn't provide (plugins get no file system, network or clock)",
                    imp.module(),
                    imp.name()
                )));
            }
        }
    }
    let export = |name: &str| module.exports().find(|e| e.name() == name).map(|e| e.ty().clone());
    if export("memory").is_none_or(|t| t.memory().is_none()) {
        return Err(PluginError::InvalidModule("it doesn't export its `memory`".into()));
    }
    if export(ENTRY).is_none_or(|t| t.func() != Some(&func_type(1, 1))) {
        return Err(PluginError::InvalidModule(format!("it doesn't export `{ENTRY}(input_len: i32) -> i32`")));
    }
    Ok(module)
}

#[cfg(not(target_arch = "wasm32"))]
/// Run a plugin module once: `input` is the JSON handed to `slidecraft_run`.
pub fn run(bytes: &[u8], input: &str, limits: &Limits, host: &mut dyn Host) -> Result<RunOutput, PluginError> {
    let engine = engine();
    let module = compile(&engine, bytes, limits)?;
    let input_len = i32::try_from(input.len()).ok().filter(|_| input.len() <= limits.max_message);
    let input_len = input_len.ok_or_else(|| PluginError::Limit("the input is too large".into()))?;
    let store_limits = StoreLimitsBuilder::new().memory_size(limits.memory_bytes).memories(1).tables(4).table_elements(100_000).instances(1).build();
    let state = State {
        limits: *limits,
        store_limits,
        reply: input.as_bytes().to_vec(),
        out: RunOutput::default(),
        log_bytes: 0,
        reserve: limits.fuel,
        started: Instant::now(),
        abort: None,
        request: None,
    };
    let mut store = Store::new(&engine, state);
    store.limiter(|s| &mut s.store_limits);
    refill(&mut store, 0)?;
    let linker = linker(&engine)?;
    // A start function runs here, under the same fuel and time (it can't call host functions).
    let instance = linker.instantiate_and_start(&mut store, &module).map_err(|e| classify(&mut store, &e, true))?;
    let entry: TypedFunc<i32, i32> = instance.get_typed_func(&store, ENTRY).map_err(|e| PluginError::InvalidModule(e.to_string()))?;
    let mut call = entry.call_resumable(&mut store, input_len).map_err(|e| classify(&mut store, &e, false))?;
    let status = loop {
        match call {
            TypedResumableCall::Finished(status) => break status,
            TypedResumableCall::OutOfFuel(paused) => {
                if store.data().out_of_time() {
                    return Err(PluginError::OutOfTime(limits.time_ms));
                }
                refill(&mut store, paused.required_fuel())?;
                call = paused.resume(&mut store).map_err(|e| classify(&mut store, &e, false))?;
            }
            TypedResumableCall::HostTrap(paused) => {
                let Some(request) = store.data_mut().request.take() else {
                    return Err(classify(&mut store, paused.host_error(), false));
                };
                let results: Vec<Val> = store.data_mut().answer(host, request).map(Val::I32).into_iter().collect();
                // The command the host ran counts against the time limit too.
                if store.data().out_of_time() {
                    return Err(PluginError::OutOfTime(limits.time_ms));
                }
                call = paused.resume(&mut store, &results).map_err(|e| classify(&mut store, &e, false))?;
            }
        }
    };
    let left = store.get_fuel().unwrap_or(0).saturating_add(store.data().reserve);
    let mut out = std::mem::take(&mut store.data_mut().out);
    out.fuel = limits.fuel.saturating_sub(left);
    out.micros = u64::try_from(store.data().started.elapsed().as_micros()).unwrap_or(u64::MAX);
    if status != 0 {
        let msg = if out.output.trim().is_empty() { format!("the plugin failed (status {status})") } else { out.output };
        return Err(PluginError::Failed(msg));
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
/// Hand the interpreter its next slice of fuel (at least `needed`) from the reserve.
fn refill(store: &mut Store<State>, needed: u64) -> Result<(), PluginError> {
    let current = store.get_fuel().unwrap_or(0);
    let st = store.data_mut();
    let want = FUEL_SLICE.max(needed).min(st.reserve.saturating_add(current));
    if want <= current || want < needed {
        return Err(PluginError::OutOfFuel);
    }
    st.reserve = st.reserve.saturating_sub(want - current);
    store.set_fuel(want).map_err(|e| PluginError::Trap(e.to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
/// The error a failed instantiation or call stands for: a limit the host tripped first, else the
/// trap.
fn classify(store: &mut Store<State>, e: &wasmi::Error, instantiating: bool) -> PluginError {
    if let Some(abort) = store.data_mut().abort.take() {
        return abort;
    }
    match e.as_trap_code() {
        Some(TrapCode::OutOfFuel) => PluginError::OutOfFuel,
        Some(TrapCode::GrowthOperationLimited) => PluginError::OutOfMemory,
        Some(code) => PluginError::Trap(code.to_string()),
        // A memory larger than the cap fails instantiation.
        None if instantiating && e.to_string().to_ascii_lowercase().contains("limit") => PluginError::OutOfMemory,
        None if instantiating => PluginError::InvalidModule(e.to_string()),
        None => PluginError::Trap(e.to_string()),
    }
}

#[cfg(not(target_arch = "wasm32"))]
type Ctx<'a> = Caller<'a, State>;

#[cfg(not(target_arch = "wasm32"))]
/// Stop the run because of `err` (the trap it causes reports `err`).
fn abort(caller: &mut Ctx<'_>, err: PluginError) -> wasmi::Error {
    let msg = err.to_string();
    caller.data_mut().abort = Some(err);
    wasmi::Error::new(msg)
}

/// Pause the plugin until the host answers `request`.
// shortcut: a host function tail-called (`return_call`) from `slidecraft_run` itself can't be
// resumed and fails the run; fine for compiled plugins, which don't do that.
#[cfg(not(target_arch = "wasm32"))]
fn ask(caller: &mut Ctx<'_>, request: Request) -> wasmi::Error {
    caller.data_mut().request = Some(request);
    wasmi::Error::new("a host function was called outside slidecraft_run")
}

#[cfg(not(target_arch = "wasm32"))]
/// Charge a host call: fuel, the call count and the clock.
fn charge(caller: &mut Ctx<'_>) -> Result<(), wasmi::Error> {
    if caller.data().out_of_time() {
        let ms = caller.data().limits.time_ms;
        return Err(abort(caller, PluginError::OutOfTime(ms)));
    }
    let cost = caller.data().limits.call_fuel;
    spend_fuel(caller, cost)?;
    let st = caller.data_mut();
    st.out.calls = st.out.calls.saturating_add(1);
    if st.out.calls > st.limits.max_calls {
        let n = st.limits.max_calls;
        return Err(abort(caller, PluginError::Limit(format!("more than {n} host calls"))));
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
/// Spend `cost` fuel before copying or allocating: from the current slice, then the reserve.
fn spend_fuel(caller: &mut Ctx<'_>, cost: u64) -> Result<(), wasmi::Error> {
    let have = caller.get_fuel()?;
    if let Some(left) = have.checked_sub(cost) {
        return caller.set_fuel(left);
    }
    let need = cost - have;
    let st = caller.data_mut();
    let Some(reserve) = st.reserve.checked_sub(need) else {
        return Err(abort(caller, PluginError::OutOfFuel));
    };
    st.reserve = reserve;
    caller.set_fuel(0)
}

#[cfg(not(target_arch = "wasm32"))]
/// The bytes at `(ptr, len)` in the plugin's memory.
fn read_bytes(caller: &mut Ctx<'_>, ptr: i32, len: i32) -> Result<Vec<u8>, wasmi::Error> {
    let (ptr, len) = (ptr as u32 as usize, len as u32 as usize);
    if len > caller.data().limits.max_message {
        return Err(abort(caller, PluginError::Limit(format!("a {len}-byte string is too long"))));
    }
    spend_fuel(caller, len as u64)?;
    let Some(mem) = caller.get_export("memory").and_then(Extern::into_memory) else {
        return Err(abort(caller, PluginError::InvalidModule("no memory".into())));
    };
    match ptr.checked_add(len).and_then(|end| mem.data(&*caller).get(ptr..end)) {
        Some(b) => Ok(b.to_vec()),
        None => Err(wasmi::Error::from(TrapCode::MemoryOutOfBounds)),
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// The UTF-8 text at `(ptr, len)`.
fn read_str(caller: &mut Ctx<'_>, ptr: i32, len: i32) -> Result<String, wasmi::Error> {
    let bytes = read_bytes(caller, ptr, len)?;
    String::from_utf8(bytes).map_err(|_| abort(caller, PluginError::Trap("a string isn't valid UTF-8".into())))
}

#[cfg(not(target_arch = "wasm32"))]
/// Admit a log line before copying it out of the plugin's memory.
fn read_log(caller: &mut Ctx<'_>, ptr: i32, len: i32) -> Result<String, wasmi::Error> {
    let bytes = len as u32 as usize;
    let limits = caller.data().limits;
    if bytes > limits.max_log_line_bytes {
        return Err(abort(caller, PluginError::Limit(format!("a {bytes}-byte log line is too long (limit: {} bytes)", limits.max_log_line_bytes))));
    }
    if caller.data().out.logs.len() >= limits.max_logs {
        return Err(abort(caller, PluginError::Limit(format!("more than {} log lines", limits.max_logs))));
    }
    let total = caller
        .data()
        .log_bytes
        .checked_add(bytes)
        .filter(|total| *total <= limits.max_log_bytes)
        .ok_or_else(|| abort(caller, PluginError::Limit(format!("more than {} log bytes", limits.max_log_bytes))))?;
    let line = read_str(caller, ptr, len)?;
    caller.data_mut().log_bytes = total;
    Ok(line)
}

#[cfg(not(target_arch = "wasm32"))]
fn linker(engine: &Engine) -> Result<Linker<State>, PluginError> {
    let mut l = <Linker<State>>::new(engine);
    let err = |e: wasmi::errors::LinkerError| PluginError::InvalidModule(e.to_string());
    l.func_wrap(IMPORT_MODULE, "call", |mut c: Ctx<'_>, cp: i32, cl: i32, pp: i32, pl: i32| -> Result<i32, wasmi::Error> {
        charge(&mut c)?;
        let cmd = read_str(&mut c, cp, cl)?;
        let params = read_str(&mut c, pp, pl)?;
        let params = if params.trim().is_empty() { "{}".to_string() } else { params };
        Err(ask(&mut c, Request::Call(cmd, params)))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "selection", |mut c: Ctx<'_>| -> Result<i32, wasmi::Error> {
        charge(&mut c)?;
        Err(ask(&mut c, Request::Selection))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "reply_len", |mut c: Ctx<'_>| -> Result<i32, wasmi::Error> {
        charge(&mut c)?;
        Ok(i32::try_from(c.data().reply.len()).unwrap_or(i32::MAX))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "reply_read", |mut c: Ctx<'_>, ptr: i32, len: i32| -> Result<i32, wasmi::Error> {
        charge(&mut c)?;
        let (ptr, want) = (ptr as u32 as usize, len as u32 as usize);
        let n = want.min(c.data().reply.len());
        spend_fuel(&mut c, n as u64)?;
        let Some(mem) = c.get_export("memory").and_then(Extern::into_memory) else {
            return Err(abort(&mut c, PluginError::InvalidModule("no memory".into())));
        };
        let (data, st) = mem.data_and_store_mut(&mut c);
        let src = st.reply.get(..n).ok_or(TrapCode::MemoryOutOfBounds)?;
        let dst = ptr.checked_add(n).and_then(|end| data.get_mut(ptr..end)).ok_or(TrapCode::MemoryOutOfBounds)?;
        dst.copy_from_slice(src);
        Ok(i32::try_from(n).unwrap_or(i32::MAX))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "log", |mut c: Ctx<'_>, ptr: i32, len: i32| -> Result<(), wasmi::Error> {
        charge(&mut c)?;
        let line = read_log(&mut c, ptr, len)?;
        Err(ask(&mut c, Request::Log(line)))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "notify", |mut c: Ctx<'_>, ptr: i32, len: i32| -> Result<(), wasmi::Error> {
        charge(&mut c)?;
        let msg = read_str(&mut c, ptr, len)?;
        let msg: String = msg.chars().filter(|ch| !ch.is_control()).take(200).collect();
        Err(ask(&mut c, Request::Notify(msg)))
    })
    .map_err(err)?;
    l.func_wrap(IMPORT_MODULE, "set_output", |mut c: Ctx<'_>, ptr: i32, len: i32| -> Result<(), wasmi::Error> {
        charge(&mut c)?;
        let out = read_str(&mut c, ptr, len)?;
        c.data_mut().out.output = out;
        Ok(())
    })
    .map_err(err)?;
    Ok(l)
}

/// The browser build has no plugin runtime (the interpreter would add about a megabyte to the
/// page, and the web build can't run a plugin's commands off the page's thread): every module is
/// refused with [`PluginError::Unavailable`], so the app says why instead of running anything.
#[cfg(target_arch = "wasm32")]
mod unavailable {
    use super::{Host, Limits, PluginError, RunOutput};

    /// Refuse the module: this build runs no plugins.
    pub fn check_module(_bytes: &[u8], _limits: &Limits) -> Result<(), PluginError> {
        Err(PluginError::Unavailable)
    }

    /// Refuse the module: this build runs no plugins.
    pub fn module_bytes(_bytes: &[u8], _limits: &Limits) -> Result<Vec<u8>, PluginError> {
        Err(PluginError::Unavailable)
    }

    /// Refuse the module: this build runs no plugins.
    pub fn run(_bytes: &[u8], _input: &str, _limits: &Limits, _host: &mut dyn Host) -> Result<RunOutput, PluginError> {
        Err(PluginError::Unavailable)
    }
}

#[cfg(target_arch = "wasm32")]
pub use unavailable::{check_module, module_bytes, run};
