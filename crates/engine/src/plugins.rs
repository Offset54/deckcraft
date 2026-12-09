//! Plugins (Phase 7): WebAssembly modules that act on the presentation through the same commands
//! as the menus, the CLI, the control channel and the MCP server, inside the sandbox of
//! `deckcraft-plugin`. This module is the policy:
//!
//! - **Commands only.** A plugin reads and writes the deck only by calling commands. Every run is
//!   one undo step (`plugin.run` is the outer command; what the plugin runs is nested in it), and
//!   a run that fails puts the deck back.
//! - **What it may call.** Its manifest's `permissions` (read or write access, an allowlist), and
//!   never: other documents and files of the app (`file.*` but `file.saveBytes` and, with file
//!   access, `file.export`), the undo history, plugins, the slide show, the app's views and
//!   preferences, the image-generation hook (it runs a program), or a command that opens a dialog.
//! - **No files unless granted.** Every command a plugin runs is confined to no folders
//!   ([`crate::file_access::AutomationRoots::none`]): any path it names is refused, by the same
//!   check that confines MCP automation. The user lifts that per plugin with
//!   `plugin.grant {id, files: true}`, and only for a plugin whose manifest asks
//!   (`permissions.files`); the grant then follows whatever roots are in force.
//! - **No network.** The sandbox has no import that reaches one, and no SlideCraft command makes a
//!   network call. There is nothing to grant.
//! - **Limits.** Fuel (instructions), memory and wall-clock time, from the sandbox's defaults;
//!   `plugin.run {fuel, timeMs}` may set them up to the sandbox's maxima.
//!
//! Installed plugins are kept in the preferences (manifest, where its file is, and the grant).
//! The browser build lists and refuses them. See `docs/plugins.md`.

use std::collections::HashMap;
use std::sync::Arc;

use deckcraft_plugin::{Access, Limits, MANIFEST_FILE, Manifest, PluginError, RunOutput};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::cmd::{CommandSpec, bad, base64_decode, bool_param, cmd, find_command, has_doc, str_param};
use crate::{EngineError, Result, Session};

/// An installed plugin (in the preferences).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPlugin {
    pub manifest: Manifest,
    /// Its manifest file; `None` when it was imported without one (its module then lives in this
    /// session only and isn't kept with the preferences).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The user let it run commands that read and write files (its manifest asked).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub files_granted: bool,
}

/// Saves only the plugins imported from a manifest file (the others can't be loaded again).
pub(crate) fn persisted<S: serde::Serializer>(list: &[InstalledPlugin], s: S) -> std::result::Result<S::Ok, S::Error> {
    s.collect_seq(list.iter().filter(|p| p.path.is_some()))
}

/// Per-session plugin state: the modules loaded, as WebAssembly binaries, by plugin id.
#[derive(Debug, Default)]
pub struct Runtime {
    pub(crate) modules: HashMap<String, Arc<Vec<u8>>>,
}

/// Command prefixes no plugin may call, whatever its permissions (see the module docs).
const DENIED: &[&str] = &[
    "file.",
    "plugin.",
    "edit.undo",
    "edit.redo",
    "edit.repeat",
    "show.",
    "view.",
    "window.",
    "labs.set",
    "picture.generate",
    "review.addToDictionary",
];
/// Exceptions to [`DENIED`]: the deck as bytes (nothing touches a file), and an export, which
/// writes a file only with file access.
const ALLOWED: &[&str] = &["file.saveBytes", "file.export"];
/// Most plugins kept installed.
const MAX_PLUGINS: usize = 256;

/// Why a plugin may not call `command`, if it may not (checked before running it).
fn refusal(m: &Manifest, command: &str) -> Option<String> {
    if DENIED.iter().any(|p| command.starts_with(p)) && !ALLOWED.contains(&command) {
        return Some(format!("`{command}` isn't available to plugins"));
    }
    if !m.permissions.allows(command) {
        return Some(format!("`{command}` isn't in the commands {} asked permission for", m.name));
    }
    if m.permissions.access == Access::Read && find_command(command).is_some_and(|c| c.undoable && c.journal) {
        return Some(format!("`{command}` edits the presentation, and {} may only read it", m.name));
    }
    None
}

/// The sandbox's view of the session.
struct EngineHost<'s> {
    s: &'s mut Session,
    manifest: &'s Manifest,
    files: bool,
}

impl deckcraft_plugin::Host for EngineHost<'_> {
    fn call(&mut self, command: &str, params: &str) -> std::result::Result<String, String> {
        let params: Value = serde_json::from_str(params).map_err(|e| format!("params for `{command}` aren't JSON: {e}"))?;
        if let Some(why) = refusal(self.manifest, command) {
            return Err(why);
        }
        let read_only = self.manifest.permissions.access == Access::Read;
        let (ui_before, before) = (self.s.ui_requests.len(), self.s.active().map(|d| (d.doc.clone(), d.selection.clone())));
        let none = crate::file_access::AutomationRoots::none();
        let roots = (!self.files).then_some(&none);
        let r = crate::file_access::confine(roots, || self.s.execute(command, &params));
        let opened_ui = self.s.ui_requests.len() > ui_before;
        self.s.ui_requests.truncate(ui_before);
        let changed = |s: &Session| before.as_ref().is_some_and(|(doc, _)| s.active().is_some_and(|d| !Arc::ptr_eq(doc, &d.doc)));
        let refused = match &r {
            Err(e) => Some(e.to_string()),
            Ok(_) if opened_ui => Some(format!("`{command}` opens a dialog, which plugins can't")),
            Ok(_) if read_only && changed(self.s) => {
                Some(format!("`{command}` changed the presentation, and {} may only read it", self.manifest.name))
            }
            Ok(_) => None,
        };
        if let Some(why) = refused {
            // A refused or failed command leaves nothing behind (it's nested in the run).
            if let (Some((doc, sel)), Some(st)) = (before, self.s.active_mut())
                && !Arc::ptr_eq(&doc, &st.doc)
            {
                st.doc = doc;
                st.selection = sel;
                st.revision += 1;
            }
            return Err(why);
        }
        r.map(|v| v.to_string()).map_err(|e| e.to_string())
    }

    fn selection(&mut self) -> String {
        match self.s.active() {
            Some(d) => json!({"slide": d.selection.slide, "shapes": d.selection.shapes.iter().map(|i| i.0).collect::<Vec<_>>()}).to_string(),
            None => json!({"slide": null, "shapes": []}).to_string(),
        }
    }

    fn notify(&mut self, message: &str) {
        self.s.plugin_messages.push((self.manifest.id.clone(), message.to_string()));
        if self.s.plugin_messages.len() > 100 {
            self.s.plugin_messages.drain(..50);
        }
    }
}

/// The installed plugin `id`.
fn installed<'a>(s: &'a Session, cmd: &str, id: &str) -> Result<&'a InstalledPlugin> {
    s.prefs.plugins.iter().find(|p| p.manifest.id == id).ok_or_else(|| bad(cmd, format!("no plugin `{id}` is installed (plugin.list)")))
}

/// Read a file of at most `max` bytes, as the automation roots allow.
#[cfg(not(target_arch = "wasm32"))]
fn read_capped(cmd: &str, path: &std::path::Path, max: usize) -> Result<Vec<u8>> {
    crate::io::read_file_capped(&path.to_string_lossy(), max as u64).map_err(|e| bad(cmd, e))
}

/// The manifest at `path` (the file, or the folder holding `slidecraft-plugin.json`), its path and
/// its module.
#[cfg(not(target_arch = "wasm32"))]
fn load_from_disk(cmd: &str, path: &str) -> Result<(Manifest, String, Vec<u8>)> {
    let mut file = std::path::PathBuf::from(path.trim());
    if crate::io::is_dir(&file) {
        file.push(MANIFEST_FILE);
    }
    let text = read_capped(cmd, &file, deckcraft_plugin::manifest::MAX_MANIFEST_BYTES)?;
    let text = String::from_utf8(text).map_err(|_| bad(cmd, "the manifest isn't UTF-8 text"))?;
    let manifest = Manifest::parse(&text).map_err(|e| bad(cmd, e))?;
    let module = module_file(cmd, &file, &manifest)?;
    Ok((manifest, file.to_string_lossy().into_owned(), module))
}

#[cfg(target_arch = "wasm32")]
fn load_from_disk(cmd: &str, _path: &str) -> Result<(Manifest, String, Vec<u8>)> {
    Err(bad(cmd, "there are no files in the browser, and plugins run in the desktop app only"))
}

/// The module the manifest at `manifest_file` names, as a WebAssembly binary.
#[cfg(not(target_arch = "wasm32"))]
fn module_file(cmd: &str, manifest_file: &std::path::Path, m: &Manifest) -> Result<Vec<u8>> {
    let dir = manifest_file.parent().unwrap_or(std::path::Path::new("."));
    let raw = read_capped(cmd, &dir.join(&m.main), Limits::default().module_bytes)?;
    deckcraft_plugin::module_bytes(&raw, &Limits::default()).map_err(|e| plugin_error(&m.name, e))
}

/// The module of an installed plugin: from the session, else read again from its file.
fn module_of(s: &mut Session, cmd: &str, p: &InstalledPlugin) -> Result<Arc<Vec<u8>>> {
    if let Some(m) = s.plugins.modules.get(&p.manifest.id) {
        return Ok(m.clone());
    }
    let Some(path) = &p.path else {
        return Err(bad(cmd, format!("{} was imported without a manifest file: import it again", p.manifest.name)));
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let m = Arc::new(module_file(cmd, std::path::Path::new(path), &p.manifest)?);
        s.plugins.modules.insert(p.manifest.id.clone(), m.clone());
        Ok(m)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        Err(plugin_error(&p.manifest.name, PluginError::Unavailable))
    }
}

fn plugin_error(name: &str, e: PluginError) -> EngineError {
    EngineError::Other(format!("{name}: {e}"))
}

/// A plugin as `plugin.list` reports it.
fn describe(s: &Session, p: &InstalledPlugin) -> Value {
    let mut v = serde_json::to_value(&p.manifest).unwrap_or_else(|_| json!({"id": p.manifest.id}));
    v["path"] = json!(p.path);
    v["filesGranted"] = json!(p.files_granted);
    v["loaded"] = json!(p.path.is_some() || s.plugins.modules.contains_key(&p.manifest.id));
    v
}

fn list(s: &mut Session, _p: &Value) -> Result<Value> {
    let plugins: Vec<Value> = s.prefs.plugins.iter().map(|p| describe(s, p)).collect();
    Ok(json!({"plugins": plugins, "available": cfg!(not(target_arch = "wasm32")), "api": deckcraft_plugin::API_VERSION}))
}

fn import(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "plugin.import";
    let (manifest, path, wasm) = match (str_param(p, "path"), p.get("manifest")) {
        (Some(path), _) => {
            let (m, path, wasm) = load_from_disk(cmd, path)?;
            (m, Some(path), wasm)
        }
        (None, Some(m)) => {
            let m = match m {
                Value::String(text) => Manifest::parse(text),
                other => Manifest::from_value(other),
            }
            .map_err(|e| bad(cmd, e))?;
            let max = Limits::default().module_bytes;
            let raw = match (str_param(p, "wasm"), str_param(p, "wat")) {
                (Some(b64), _) => {
                    if b64.len() > max / 3 * 4 + 4 {
                        return Err(bad(cmd, "the module is too large"));
                    }
                    base64_decode(b64.trim()).ok_or_else(|| bad(cmd, "`wasm` isn't base64"))?
                }
                (None, Some(text)) => text.as_bytes().to_vec(),
                (None, None) => return Err(bad(cmd, "pass the module as `wasm` (base64) or `wat` (WebAssembly text) with `manifest`")),
            };
            let wasm = deckcraft_plugin::module_bytes(&raw, &Limits::default()).map_err(|e| plugin_error(&m.name, e))?;
            (m, None, wasm)
        }
        (None, None) => return Err(bad(cmd, "pass `path` (a slidecraft-plugin.json or its folder), or `manifest` with `wasm` or `wat`")),
    };
    deckcraft_plugin::check_module(&wasm, &Limits::default()).map_err(|e| plugin_error(&manifest.name, e))?;
    let id = manifest.id.clone();
    let entry = InstalledPlugin { manifest, path, files_granted: false };
    let count = s.prefs.plugins.len();
    let replaced = match s.prefs.plugins.iter_mut().find(|x| x.manifest.id == id) {
        // A new version of a plugin asks again for whatever it asks.
        Some(slot) => {
            *slot = entry;
            true
        }
        None if count >= MAX_PLUGINS => return Err(bad(cmd, format!("at most {MAX_PLUGINS} plugins can be installed"))),
        None => {
            s.prefs.plugins.push(entry);
            false
        }
    };
    s.plugins.modules.insert(id.clone(), Arc::new(wasm));
    let mut out = installed(s, cmd, &id).map(|p| describe(s, p))?;
    out["replaced"] = json!(replaced);
    Ok(out)
}

fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "plugin.remove";
    let id = str_param(p, "id").ok_or_else(|| bad(cmd, "`id` required"))?.to_string();
    installed(s, cmd, &id)?;
    s.prefs.plugins.retain(|x| x.manifest.id != id);
    s.plugins.modules.remove(&id);
    Ok(json!({"removed": id}))
}

fn grant(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "plugin.grant";
    let id = str_param(p, "id").ok_or_else(|| bad(cmd, "`id` required"))?.to_string();
    let files = bool_param(p, "files").ok_or_else(|| bad(cmd, "`files: true|false` required"))?;
    let plugin = s.prefs.plugins.iter_mut().find(|x| x.manifest.id == id).ok_or_else(|| bad(cmd, format!("no plugin `{id}` is installed")))?;
    if files && !plugin.manifest.permissions.files {
        return Err(bad(cmd, format!("{} didn't ask for file access (`permissions.files`)", plugin.manifest.name)));
    }
    plugin.files_granted = files;
    Ok(json!({"id": id, "files": files}))
}

/// The limits for a run: the sandbox's defaults, with `fuel` and `timeMs` set within its maxima.
fn limits(p: &Value) -> Limits {
    let mut l = Limits::default();
    if let Some(f) = p.get("fuel").and_then(Value::as_f64).filter(|f| f.is_finite()) {
        l.fuel = (f.max(1000.0) as u64).min(Limits::MAX_FUEL);
    }
    if let Some(t) = p.get("timeMs").and_then(Value::as_f64).filter(|t| t.is_finite()) {
        l.time_ms = (t.max(1.0) as u64).min(Limits::MAX_TIME_MS);
    }
    l
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "plugin.run";
    let id = str_param(p, "id").ok_or_else(|| bad(cmd, "`id` required (see plugin.list)"))?.to_string();
    let plugin = installed(s, cmd, &id)?.clone();
    let m = &plugin.manifest;
    let c = m
        .command(str_param(p, "command"))
        .ok_or_else(|| bad(cmd, format!("{} has no command `{}`", m.name, str_param(p, "command").unwrap_or_default())))?;
    let params = c.resolve_params(p.get("params").unwrap_or(&Value::Null)).map_err(|e| bad(cmd, e))?;
    let wasm = module_of(s, cmd, &plugin)?;
    let limits = limits(p);
    let selection = deckcraft_plugin::Host::selection(&mut EngineHost { s, manifest: m, files: false });
    let selection: Value = serde_json::from_str(&selection).unwrap_or(Value::Null);
    let input = json!({"api": m.api, "command": c.id, "params": params, "selection": selection}).to_string();
    let files = plugin.files_granted && m.permissions.files;
    let out: RunOutput = {
        let mut host = EngineHost { s, manifest: m, files };
        deckcraft_plugin::run(&wasm, &input, &limits, &mut host).map_err(|e| plugin_error(&m.name, e))?
    };
    let output = serde_json::from_str::<Value>(&out.output).unwrap_or(Value::String(out.output));
    Ok(json!({
        "plugin": m.id, "command": c.id, "output": output, "logs": out.logs, "calls": out.calls, "fuel": out.fuel,
        "ms": out.micros as f64 / 1000.0,
    }))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "plugin.list", "Plugins", ["Plugins"], None, "{} → {plugins: [{id, name, version, description, author, main, api, permissions, commands, path, filesGranted, loaded}], available, api}", crate::cmd::always, list),
        cmd!(
            noundo "plugin.import",
            "Import Plugin…",
            ["Plugins"],
            None,
            "{path: slidecraft-plugin.json or its folder} | {manifest: object|JSON text, wasm: base64 | wat: WebAssembly text} → the plugin as plugin.list shows it, with replaced (installs it; not an undo step; a new version loses its file grant)",
            crate::cmd::always,
            import
        ),
        cmd!(noundo "plugin.remove", "Remove Plugin", ["Plugins"], None, "{id} → {removed}", crate::cmd::always, remove),
        cmd!(
            noundo "plugin.grant",
            "Plugin File Access",
            ["Plugins"],
            None,
            "{id, files: bool} → {id, files} (let a plugin whose manifest asks run commands that read or write files; off again with false; not an undo step)",
            crate::cmd::always,
            grant
        ),
        cmd!(
            "plugin.run",
            "Run Plugin",
            ["Plugins"],
            None,
            "{id, command?: its command (default: the first), params?: object, fuel?: instructions, timeMs?} → {plugin, command, output, logs, calls, fuel, ms} (one undo step; a failed run changes nothing; limits default to 1e9 fuel, 10 s and 64 MB, at most 1e10 fuel and 60 s)",
            has_doc,
            run
        ),
    ]
}

#[cfg(test)]
#[path = "tests_plugins.rs"]
mod tests;
