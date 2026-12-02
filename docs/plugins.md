# SlideCraft plugins

> **Status:** Phase 7 (2026-12-01). Plugin API version 1. Desktop app and command line only; the
> browser version lists plugins but runs none.

A plugin is a WebAssembly module with a manifest. It acts on the open presentation only by
running SlideCraft's commands, the same ones the menus, `deckcraft-cli run --cmd`, the control
channel and the MCP server use (`deckcraft-cli commands` lists them). Whatever one run does is
**one undo step**, and a run that fails or goes over a limit **changes nothing**.

The sandbox is ported from FigCraft's (`crates/plugin`, MIT OR Apache-2.0): a metered interpreter
(`wasmi`, no JIT) with no WASI, so a plugin has no file system, network, clock or randomness of
its own.

## 1. The manifest

`slidecraft-plugin.json`, next to the module:

```json
{
  "id": "io.github.offset54.slidecraft.examples.stamp",
  "name": "Stamp slides",
  "version": "1.0.0",
  "description": "Puts a DRAFT, CONFIDENTIAL or FOR REVIEW stamp on every slide.",
  "author": "SlideCraft contributors",
  "main": "stamp.wat",
  "api": 1,
  "permissions": {
    "access": "write",
    "commands": ["slide.go", "insert.textBox", "text.exit", "format.*", "shape.rename", "shape.fill"],
    "files": false
  },
  "commands": [
    {
      "id": "stamp",
      "label": "Stamp every slide…",
      "params": [
        { "name": "label", "label": "Stamp", "type": "select", "options": ["DRAFT", "CONFIDENTIAL", "FOR REVIEW"], "default": "DRAFT" }
      ]
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `id` | Stable id: 1–128 letters, digits, `.`, `-`, `_`. Importing a plugin with the same id replaces it |
| `name`, `version`, `description`, `author` | Shown to the user; nothing checks them |
| `main` | The module, next to the manifest: a WebAssembly binary (`.wasm`) or WebAssembly text (`.wat`), which SlideCraft compiles when it loads the plugin |
| `api` | The plugin API the plugin was written for (1). A newer one is refused |
| `permissions.access` | `read` (default): commands that leave the deck as it is. `write`: edits too |
| `permissions.commands` | The commands it may call: ids, or prefixes ending in `*`. Empty: any its access allows |
| `permissions.files` | It asks to run commands that read or write files. **Asking grants nothing**: the user must grant it |
| `commands` | What the plugin offers (default: one, `run`). Each has an `id`, a `label` and `params` |
| `params[]` | `name`, `label`, `type` (`text`, `number`, `boolean`, `select` with `options`), `default`. A run's params are checked against them and unknown keys are refused |

## 2. What a plugin may do

- **Commands only.** Reading the deck is commands too (`slide.inspect`, `shape.inspect`,
  `text.get`, `comment.threads`…).
- **Never**, whatever its permissions:
  - `file.*`, except `file.saveBytes` (the deck as bytes) and `file.export` (only with file
    access);
  - `plugin.*`;
  - `edit.undo`, `edit.redo`, `edit.repeat` (the run is the undo step);
  - `show.*`, `view.*`, `window.*` (the slide show, views, windows);
  - `labs.set` (an app preference);
  - `picture.generate*` (the image-generation hook runs a program);
  - `review.addToDictionary` (writes the user's dictionary).

  A command that would open a dialog is refused too.
- **Read access** can't edit: a command that changes the deck is refused, and anything it did
  is put back.
- **No files unless the user grants it.** Every command a plugin runs is confined to no folders,
  so any path it names is refused (the same check that confines MCP automation,
  `--automation-read-root`). The user lifts that per plugin with
  `plugin.grant {id, files: true}`, only for a plugin whose manifest asks. With the grant, the
  plugin's commands reach what the user's own commands reach, within any automation roots in
  force. A new version of a plugin loses the grant.
- **No network.** The sandbox has no import that reaches one, and no SlideCraft command makes a
  network call. There is nothing to grant.

## 3. Limits

| Limit | Default | Can be set (`plugin.run`) up to |
|---|---|---|
| Fuel (instructions; each host call costs 10,000 more, plus a fuel per byte copied) | 1,000,000,000 | 10,000,000,000 (`fuel`) |
| Wall-clock time, including the commands it runs | 10 s | 60 s (`timeMs`) |
| Memory | 64 MiB | — |
| Module size | 16 MiB | — |
| Host calls per run | 100,000 | — |
| String passed either way | 16 MiB | — |
| Log lines, line size, log bytes | 1,000; 8 KiB; 1 MiB | — |

An endless loop stops at its fuel or its time, whichever comes first (the clock is checked every
2,000,000 instructions and at every host call). A memory bomb stops at the memory cap. A module
whose start function never ends gets one slice of fuel.

## 4. The ABI

The module exports `memory` and `slidecraft_run(input_len: i32) -> i32`. It imports host
functions from the module `slidecraft`. Strings are UTF-8 `(ptr, len)` pairs in the plugin's
memory. Any other import, or a wrong signature, is refused when the plugin is imported.

| Import | Signature | Does |
|---|---|---|
| `call` | `(cmd_ptr, cmd_len, params_ptr, params_len) -> i32` | Runs a command with JSON params. 0: done, the reply holds the result JSON. 1: refused or failed, the reply holds why (and the command left nothing behind) |
| `selection` | `() -> i32` | The reply becomes `{"slide": index, "shapes": [ids]}`; returns its length |
| `reply_len` | `() -> i32` | The reply's length |
| `reply_read` | `(ptr, len) -> i32` | Copies up to `len` bytes of the reply to `ptr`; returns how many |
| `log` | `(ptr, len)` | A line for the run's log (`plugin.run` returns them) |
| `notify` | `(ptr, len)` | A short message for the user (200 characters at most) |
| `set_output` | `(ptr, len)` | The run's result (JSON or text), or its error message when it fails |

When `slidecraft_run` starts, the reply holds the input JSON (`input_len` bytes):

```json
{"api": 1, "command": "stamp", "params": {"label": "DRAFT"}, "selection": {"slide": 0, "shapes": [12]}}
```

Return 0 for success. Anything else fails the run: the deck is put back, and the output set with
`set_output` is the error message.

## 5. Commands

| Command | Does |
|---|---|
| `plugin.import {path}` | Installs the plugin whose manifest is `path` (or the folder holding `slidecraft-plugin.json`). Kept in the preferences |
| `plugin.import {manifest, wasm \| wat}` | Installs a plugin from its manifest (an object or JSON text) and its module (base64, or WebAssembly text), for this session (MCP, tests) |
| `plugin.list` | The installed plugins, their commands, permissions and grants; whether this build runs plugins |
| `plugin.run {id, command?, params?, fuel?, timeMs?}` | Runs one: `{plugin, command, output, logs, calls, fuel, ms}` |
| `plugin.grant {id, files}` | Gives or takes back file access |
| `plugin.remove {id}` | Uninstalls it |

All of them are reachable through MCP (`run_command`).

## 6. The sample plugin

[`plugins/examples/stamp/`](../plugins/examples/stamp/) stamps every slide. It's written in
WebAssembly text, so it needs no toolchain and every line can be read. It shows the pattern most
plugins follow:
1. read the input;
2. walk the slides with `slide.go` until it is refused;
3. on each, run a few commands (`insert.textBox`, `text.exit`, `format.size`, `format.bold`,
   `format.color`, `shape.rename`, `shape.fill`);
4. log each step;
5. set the output (`{"stamped": n}`) and a message.

```bash
deckcraft-cli run --sample --cmd 'plugin.import={"path":"plugins/examples/stamp"}' \
  --cmd 'plugin.run={"id":"io.github.offset54.slidecraft.examples.stamp","params":{"label":"FOR REVIEW"}}' \
  --export stamped.png
```

Plugins can be written in any language that compiles to `wasm32-unknown-unknown` with these
imports. FigCraft's Rust SDK (`figcraft/plugins/sdk`) shows how; SlideCraft has no Rust SDK yet
(the import module and entry point are named `slidecraft` and `slidecraft_run` here).
