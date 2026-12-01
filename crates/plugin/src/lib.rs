//! SlideCraft plugins (Phase 7): the manifest (`slidecraft-plugin.json`) and the WebAssembly
//! sandbox a plugin runs in. The engine decides what a plugin may do (its permissions, which
//! commands it may call, file access only when the user grants it, one undo step per run); this
//! crate only runs modules safely: a metered interpreter with fuel, memory and time limits, no WASI
//! and a handful of host functions. Ported from FigCraft's `figcraft-plugin`. See `docs/plugins.md`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod manifest;
mod sandbox;

pub use manifest::{API_VERSION, Access, MANIFEST_FILE, Manifest, Param, ParamKind, Permissions, PluginCommand};
pub use sandbox::{ENTRY, Host, IMPORT_MODULE, Limits, PluginError, RunOutput, check_module, module_bytes, run};

#[cfg(test)]
mod tests;
