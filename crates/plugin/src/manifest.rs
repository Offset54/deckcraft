//! The plugin manifest, `slidecraft-plugin.json`: who the plugin is, which module to run, the
//! commands it adds (with their parameters) and the permissions it asks for. Adapted from
//! FigCraft's manifest (MIT OR Apache-2.0), without panels and widgets.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The manifest's file name.
pub const MANIFEST_FILE: &str = "slidecraft-plugin.json";
/// The plugin API version this build implements (`api` in the manifest).
pub const API_VERSION: u32 = 1;
/// Largest manifest read.
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;

const MAX_ID: usize = 128;
const MAX_NAME: usize = 64;
const MAX_LABEL: usize = 80;
const MAX_TEXT: usize = 1000;
const MAX_COMMANDS: usize = 64;
const MAX_PARAMS: usize = 32;
const MAX_OPTIONS: usize = 64;
const MAX_ALLOW: usize = 256;
/// Longest text parameter value.
const MAX_TEXT_VALUE: usize = 10_000;

/// A parsed, validated manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// Stable id, e.g. `org.example.title-case` (letters, digits, `.`, `-`, `_`).
    pub id: String,
    /// Shown in the Plugins menu.
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Who made it, as they typed it (nothing checks it).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// The module, relative to the manifest: a WebAssembly binary (`plugin.wasm`) or WebAssembly
    /// text (`plugin.wat`).
    pub main: String,
    /// The plugin API version the plugin was written for (1 when not given).
    #[serde(default = "api_version")]
    pub api: u32,
    #[serde(default)]
    pub permissions: Permissions,
    /// Commands; a manifest without any gets one, `run`.
    #[serde(default)]
    pub commands: Vec<PluginCommand>,
}

fn api_version() -> u32 {
    1
}

/// What a plugin may do.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Permissions {
    /// `read`: commands that leave the presentation as it is; `write`: edits too.
    #[serde(default)]
    pub access: Access,
    /// The commands the plugin may call: exact ids or prefixes ending in `*` (`slide.*`). Empty:
    /// any command its access allows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    /// The plugin asks to run commands that read or write files (any with a `path`). It gets
    /// them only after the user grants it (`plugin.grant {files: true}`); asking alone grants
    /// nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub files: bool,
}

impl Permissions {
    /// Whether the allowlist admits `command`.
    pub fn allows(&self, command: &str) -> bool {
        self.commands.is_empty()
            || self.commands.iter().any(|p| match p.strip_suffix('*') {
                Some(prefix) => command.starts_with(prefix),
                None => p == command,
            })
    }
}

/// Read-only or read-write access to the presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    #[default]
    Read,
    Write,
}

/// One command of a plugin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PluginCommand {
    /// Passed to the plugin as `command`.
    pub id: String,
    pub label: String,
    /// Parameters asked for before the command runs (a small form in the app).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Param>,
}

/// A command parameter: a form field in the app, a key of `params` everywhere.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(rename = "type", default)]
    pub kind: ParamKind,
    /// For `select`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub default: Value,
}

/// A parameter's type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParamKind {
    #[default]
    Text,
    Number,
    Boolean,
    Select,
}

fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_ID && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn plain(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(char::is_control)
}

impl Manifest {
    /// Parse and check a manifest's JSON text.
    pub fn parse(text: &str) -> Result<Manifest, String> {
        if text.len() > MAX_MANIFEST_BYTES {
            return Err(format!("the manifest is larger than {} KB", MAX_MANIFEST_BYTES / 1024));
        }
        let v: Value = serde_json::from_str(text).map_err(|e| format!("the manifest isn't JSON: {e}"))?;
        Self::from_value(&v)
    }

    /// Check a manifest given as JSON.
    pub fn from_value(v: &Value) -> Result<Manifest, String> {
        let mut m: Manifest = serde_json::from_value(v.clone()).map_err(|e| format!("the manifest: {e}"))?;
        m.check()?;
        if m.commands.is_empty() {
            m.commands.push(PluginCommand { id: "run".into(), label: m.name.clone(), params: vec![] });
        }
        Ok(m)
    }

    fn check(&self) -> Result<(), String> {
        if !valid_id(&self.id) {
            return Err(format!("`id` must be 1–{MAX_ID} letters, digits, `.`, `-` or `_`"));
        }
        if self.name.trim().is_empty() || !plain(&self.name, MAX_NAME) {
            return Err(format!("`name` must be 1–{MAX_NAME} characters"));
        }
        if !plain(&self.version, MAX_LABEL) || !plain(&self.description, MAX_TEXT) || !plain(&self.author, MAX_LABEL) {
            return Err("`version`, `description` or `author` is too long or has control characters".into());
        }
        let main_ok = !self.main.is_empty()
            && self.main.len() <= MAX_ID
            && !self.main.contains("..")
            && !self.main.starts_with(['/', '\\'])
            && !self.main.contains(':')
            && (self.main.ends_with(".wasm") || self.main.ends_with(".wat"));
        if !main_ok {
            return Err("`main` must name a .wasm or .wat file next to the manifest".into());
        }
        if self.api == 0 || self.api > API_VERSION {
            return Err(format!("written for plugin API {}; this SlideCraft has API {API_VERSION}", self.api));
        }
        if self.permissions.commands.len() > MAX_ALLOW || !self.permissions.commands.iter().all(|c| !c.is_empty() && plain(c, MAX_ID)) {
            return Err(format!("`permissions.commands` holds at most {MAX_ALLOW} command ids"));
        }
        if self.commands.len() > MAX_COMMANDS {
            return Err(format!("at most {MAX_COMMANDS} commands"));
        }
        let mut seen = std::collections::HashSet::new();
        for c in &self.commands {
            if !valid_id(&c.id) || !seen.insert(c.id.as_str()) {
                return Err(format!("command id `{}` is invalid or repeated", c.id));
            }
            if c.label.trim().is_empty() || !plain(&c.label, MAX_LABEL) {
                return Err(format!("command `{}` needs a label of 1–{MAX_LABEL} characters", c.id));
            }
            if c.params.len() > MAX_PARAMS {
                return Err(format!("command `{}` has more than {MAX_PARAMS} parameters", c.id));
            }
            let mut names = std::collections::HashSet::new();
            for p in &c.params {
                if !valid_id(&p.name) || !names.insert(p.name.as_str()) || !plain(&p.label, MAX_LABEL) {
                    return Err(format!("command `{}`: parameter `{}` is invalid or repeated", c.id, p.name));
                }
                if p.kind == ParamKind::Select && (p.options.is_empty() || p.options.len() > MAX_OPTIONS) {
                    return Err(format!("parameter `{}` needs 1–{MAX_OPTIONS} options", p.name));
                }
                if !p.default.is_null() {
                    p.coerce(&p.default).map_err(|e| format!("parameter `{}`'s default: {e}", p.name))?;
                }
            }
        }
        Ok(())
    }

    /// The command `id` (the first when `None`).
    pub fn command(&self, id: Option<&str>) -> Option<&PluginCommand> {
        match id {
            Some(id) => self.commands.iter().find(|c| c.id == id),
            None => self.commands.first(),
        }
    }
}

impl PluginCommand {
    /// `given` checked against the parameters, with defaults filled in. Unknown keys are refused.
    pub fn resolve_params(&self, given: &Value) -> Result<Value, String> {
        let given = match given {
            Value::Null => Map::new(),
            Value::Object(m) => m.clone(),
            _ => return Err("`params` must be an object".into()),
        };
        if let Some(k) = given.keys().find(|k| !self.params.iter().any(|p| &p.name == *k)) {
            return Err(format!("`{}` has no parameter `{k}`", self.id));
        }
        let mut out = Map::new();
        for p in &self.params {
            let v = match given.get(&p.name) {
                Some(v) => p.coerce(v)?,
                None if !p.default.is_null() => p.coerce(&p.default)?,
                None => continue,
            };
            out.insert(p.name.clone(), v);
        }
        Ok(Value::Object(out))
    }
}

impl Param {
    /// `v` as this parameter's type.
    pub fn coerce(&self, v: &Value) -> Result<Value, String> {
        let name = &self.name;
        match self.kind {
            ParamKind::Text => match v {
                Value::String(s) if s.chars().count() <= MAX_TEXT_VALUE => Ok(v.clone()),
                Value::String(_) => Err(format!("`{name}` is longer than {MAX_TEXT_VALUE} characters")),
                _ => Err(format!("`{name}` must be text")),
            },
            ParamKind::Number => v.as_f64().filter(|f| f.is_finite()).map(Value::from).ok_or_else(|| format!("`{name}` must be a number")),
            ParamKind::Boolean => v.as_bool().map(Value::Bool).ok_or_else(|| format!("`{name}` must be true or false")),
            ParamKind::Select => match v.as_str() {
                Some(s) if self.options.iter().any(|o| o == s) => Ok(v.clone()),
                _ => Err(format!("`{name}` must be one of {}", self.options.join(", "))),
            },
        }
    }
}
