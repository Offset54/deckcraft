//! The image-generation hook (Phase 7, decision 006): an opt-in command that sends a placeholder's
//! (or any shape's) size and a text prompt to a local program the user configured, and drops the
//! picture it writes into that shape as an image fill.
//!
//! - **Off by default.** Without a program in the preferences (`Prefs::image_generator`), the
//!   command is disabled and says why. Only the person configures it: in Preferences, or with
//!   `deckcraft-cli … --image-generator PROGRAM` when they start the CLI or the MCP server. No
//!   command sets it, so an agent driving SlideCraft can't choose what runs.
//! - **SlideCraft makes no network call.** It starts the configured program and nothing else.
//!   What that program does is the user's choice.
//! - **The protocol.** The program gets one JSON line on its standard input:
//!   `{"version": 1, "prompt", "width", "height", "output"}` (pixels; `output` is a path inside a
//!   temporary folder SlideCraft made for this request). It writes a PNG or JPEG there and exits
//!   with status 0. Anything it prints on standard error is kept (4 KiB) for the error message.
//! - **Hostile output.** The file is read with a size cap and decoded like any inserted picture
//!   (pixel caps; a decode error is reported, never a panic). The program is killed when it runs
//!   past its time limit. The fill is one undo step.
//! - **Not in the browser.** The web build has no local programs; the command says so.
//!
//! This module creates and removes its own temporary folder, which is never a path a command
//! names; it is one of the modules the `file_access` guard lets touch the file system.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::cmd::{CommandSpec, bad, base64_encode, cmd, f64_param, str_param, targets, xfrm_of};
use crate::{EngineError, Result, Session};

/// The local program the user configured (Preferences ▸ Image generation, or
/// `--image-generator`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ImageGenerator {
    /// The program to run: a path, or a name found on the `PATH`.
    pub program: String,
    /// Arguments passed before anything else; SlideCraft adds none.
    pub args: Vec<String>,
    /// How long it may run before it is killed.
    pub timeout_ms: u64,
}

impl Default for ImageGenerator {
    fn default() -> Self {
        Self { program: String::new(), args: Vec::new(), timeout_ms: DEFAULT_TIMEOUT_MS }
    }
}

impl ImageGenerator {
    /// The configuration with its values in range (`prefs.json` is a file anyone can edit).
    pub fn sanitized(mut self) -> Option<Self> {
        self.program = self.program.trim().to_string();
        if self.program.is_empty() || self.program.chars().any(char::is_control) || self.program.len() > 4096 {
            return None;
        }
        self.args.truncate(64);
        self.args.retain(|a| a.len() <= 4096 && !a.contains('\0'));
        self.timeout_ms = self.timeout_ms.clamp(1_000, MAX_TIMEOUT_MS);
        Some(self)
    }
}

/// Default and largest time a generator may run.
pub const DEFAULT_TIMEOUT_MS: u64 = 120_000;
pub const MAX_TIMEOUT_MS: u64 = 600_000;
/// Longest prompt sent.
const MAX_PROMPT: usize = 4_000;
/// Largest picture read back, and its largest side.
const MAX_IMAGE_BYTES: u64 = 64 << 20;
const MAX_SIDE: u32 = 8192;
/// Most stderr kept for the error message.
const MAX_STDERR: usize = 4096;

/// Why the command is off, if it is.
fn enabled(s: &Session) -> std::result::Result<(), String> {
    if cfg!(target_arch = "wasm32") {
        return Err("image generation runs a program on this computer, which the browser version can't".into());
    }
    if s.prefs.image_generator.as_ref().is_none_or(|g| g.program.trim().is_empty()) {
        return Err("no image generator is set up (Preferences ▸ Image generation, or --image-generator)".into());
    }
    crate::cmd::has_slide(s)
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "picture.generateFill",
            "Generate Picture Fill…",
            ["Insert", "Images"],
            None,
            "{prompt, id?: shape or placeholder (else the selected one), width?, height?: pixels (else the shape's size at 192 dpi)} → {id, width, height, ms}: runs the image generator the user set up (off until then) with the prompt and size, and fills the shape with the picture it makes (one undo step)",
            enabled,
            generate_fill
        ),
        cmd!(
            query "picture.generatorInfo",
            "Image Generator",
            [],
            None,
            "{} → {configured, program, args, timeoutMs, available}: the program image generation runs, as the user set it up (no command sets it)",
            crate::cmd::always,
            info
        ),
    ]
}

fn info(s: &mut Session, _p: &Value) -> Result<Value> {
    let g = s.prefs.image_generator.clone();
    Ok(json!({
        "configured": g.is_some(),
        "program": g.as_ref().map(|g| g.program.clone()),
        "args": g.as_ref().map(|g| g.args.clone()).unwrap_or_default(),
        "timeoutMs": g.as_ref().map(|g| g.timeout_ms),
        "available": cfg!(not(target_arch = "wasm32")),
    }))
}

/// Pixels for `pt` points at 192 dpi, within the generator's range.
fn pixels(pt: f64) -> u32 {
    let px = pt * 192.0 / 72.0;
    if px.is_finite() { px.round().clamp(64.0, 4096.0) as u32 } else { 1024 }
}

fn generate_fill(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "picture.generateFill";
    let prompt = str_param(p, "prompt").map(str::trim).filter(|t| !t.is_empty()).ok_or_else(|| bad(cmd, "`prompt` required"))?;
    if prompt.chars().count() > MAX_PROMPT {
        return Err(bad(cmd, format!("the prompt is longer than {MAX_PROMPT} characters")));
    }
    let generator = s.prefs.image_generator.clone().and_then(ImageGenerator::sanitized).ok_or_else(|| bad(cmd, "no image generator is set up"))?;
    let id = *targets(s, p)?.first().ok_or_else(|| bad(cmd, "select the shape or placeholder to fill, or pass `id`"))?;
    let (w, h) = {
        let st = s.doc()?;
        let shape = st.shape(id).ok_or_else(|| bad(cmd, format!("no shape {} on this slide", id.0)))?;
        let x = xfrm_of(&st.doc, &st.selection, shape);
        let side = |key: &str, pt: f64| f64_param(p, key).map(|v| v.round().clamp(16.0, f64::from(MAX_SIDE)) as u32).unwrap_or_else(|| pixels(pt));
        (side("width", x.w), side("height", x.h))
    };
    let started = std::time::Instant::now();
    let bytes = run_generator(&generator, prompt, w, h).map_err(|e| EngineError::Other(format!("image generation: {e}")))?;
    let name = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) { "generated.jpg" } else { "generated.png" };
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    s.execute("shape.fill", &json!({"ids": [id.0], "picture": base64_encode(&bytes), "name": name}))?;
    Ok(json!({"id": id.0, "width": w, "height": h, "ms": ms}))
}

/// Check what came back: a PNG or JPEG that decodes, of a sensible size.
fn check_image(bytes: &[u8]) -> std::result::Result<(), String> {
    let png = bytes.starts_with(b"\x89PNG\r\n\x1a\n");
    let jpeg = bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
    if !png && !jpeg {
        return Err("the program wrote something that isn't a PNG or JPEG picture".into());
    }
    let img = deckcraft_render::decode_image(bytes).ok_or("the picture it wrote can't be read")?;
    if img.width() > MAX_SIDE || img.height() > MAX_SIDE || img.width() == 0 || img.height() == 0 {
        return Err(format!("the picture is {}×{} pixels; at most {MAX_SIDE} a side", img.width(), img.height()));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn run_generator(_g: &ImageGenerator, _prompt: &str, _w: u32, _h: u32) -> std::result::Result<Vec<u8>, String> {
    Err("the browser version can't run programs".into())
}

/// A temporary folder of this hook's own, removed when dropped.
#[cfg(not(target_arch = "wasm32"))]
struct TempDir(std::path::PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl TempDir {
    fn new() -> std::result::Result<Self, String> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("slidecraft-imagegen-{}-{n}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| format!("can't make a temporary folder: {e}"))?;
        Ok(Self(dir))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Run the generator for one picture and return its bytes, checked.
#[cfg(not(target_arch = "wasm32"))]
fn run_generator(g: &ImageGenerator, prompt: &str, w: u32, h: u32) -> std::result::Result<Vec<u8>, String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    let dir = TempDir::new()?;
    let output = dir.0.join("picture");
    let request = json!({"version": 1, "prompt": prompt, "width": w, "height": h, "output": output.to_string_lossy()}).to_string() + "\n";
    let mut child = Command::new(&g.program)
        .args(&g.args)
        .current_dir(&dir.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("can't start `{}`: {e}", g.program))?;
    if let Some(mut stdin) = child.stdin.take() {
        // A program that doesn't read its input may close it: that's its business.
        let _ = stdin.write_all(request.as_bytes());
    }
    let stderr = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = [0u8; 4096];
            while let Ok(n) = err.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let room = MAX_STDERR.saturating_sub(kept.len());
                kept.extend_from_slice(buf.get(..n.min(room)).unwrap_or_default());
            }
            String::from_utf8_lossy(&kept).trim().to_string()
        })
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(g.timeout_ms);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("`{}` took longer than {} s and was stopped", g.program, g.timeout_ms / 1000));
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(e) => return Err(format!("`{}`: {e}", g.program)),
        }
    };
    let said = stderr.and_then(|t| t.join().ok()).unwrap_or_default();
    if !status.success() {
        let said = if said.is_empty() { String::new() } else { format!(": {said}") };
        return Err(format!("`{}` failed ({status}){said}", g.program));
    }
    let size = std::fs::metadata(&output).map_err(|_| format!("`{}` wrote no picture", g.program))?.len();
    if size > MAX_IMAGE_BYTES {
        return Err(format!("the picture is larger than {} MB", MAX_IMAGE_BYTES >> 20));
    }
    let bytes = std::fs::read(&output).map_err(|e| format!("can't read the picture: {e}"))?;
    check_image(&bytes)?;
    Ok(bytes)
}
