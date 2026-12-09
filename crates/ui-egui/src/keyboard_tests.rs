//! SlideCraft Phase 8: every command can be reached without a mouse, and `docs/shortcuts.md`
//! lists the keys.
//!
//! A command has a keyboard path when one of these holds:
//! - it has a default key binding (the engine's shortcut, an app chord, a text-editing chord);
//! - the command palette (Cmd/Ctrl+Shift+P) runs it, which is every command that needs no value;
//! - a ribbon control runs it, which the key tips reach (Alt or F10, the tab's letter, the
//!   control's letters);
//! - its place is a ribbon tab or ribbon menu ([`RIBBON_PLACES`]), which a key tip opens, or a task
//!   pane ([`PANE_PLACES`]), which F6 and Tab reach;
//! - other keys reach it ([`OTHER_KEYS`]: typing, the thumbnails' keys, a dialog);
//! - it is an agent's query or step ([`AGENT_ONLY`]);
//! - it is a known gap, a pointer-only gesture listed in the Phase 8 report ([`KNOWN_GAPS`]).
//!
//! A new command with none of these fails [`every_command_has_a_keyboard_path`].
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};

use egui_kittest::Harness;
use serde_json::{Value, json};

use crate::app::catalog::UI_COMMANDS;
use crate::{Services, SlideApp};
use deckcraft_engine::Session;
use deckcraft_engine::cmd::needs_arguments;

/// Where the registry files a command (its `menu`'s first segment) when that place is a ribbon
/// tab, or a ribbon menu, or the File view: a key tip opens the tab (Alt+F the File view), and the
/// tab's controls, their menus and galleries take the arrow keys and Enter.
const RIBBON_PLACES: &[&str] = &[
    "Home",
    "Insert",
    "Draw",
    "Design",
    "Transitions",
    "Animations",
    "Slide Show",
    "Record",
    "Review",
    "View",
    "Shape Format",
    "Picture Format",
    "Table Design",
    "Table Layout",
    "Chart Design",
    "Diagram Design",
    "Slide Master",
    "Arrange",
    "Plugins",
    "File",
];

/// Places that are task panes: F6 reaches the pane and Tab its controls.
const PANE_PLACES: &[&str] = &["Format Shape", "Format", "Selection Pane", "Animation Pane", "Comments"];

/// Commands filed under no place that the keyboard still reaches, with how.
const OTHER_KEYS: &[(&str, &str)] = &[
    ("edit.select", "Tab and Shift+Tab on the slide"),
    ("text.insert", "typing in a text box"),
    ("text.compose", "an input method's composition"),
    ("text.commit", "an input method's commit"),
    ("text.deleteSurrounding", "an input method's edit"),
    ("text.move", "the arrow keys in a text box"),
    ("text.select", "Shift with the arrow keys in a text box"),
    ("text.set", "typing in Outline view"),
    ("slide.go", "Page Up and Page Down, and the arrows in the thumbnails"),
    ("slide.move", "the thumbnails' keys"),
    ("slide.selectRange", "Shift with the arrows in the thumbnails"),
    ("section.move", "a section's menu in the thumbnails"),
    ("format.recentColor", "the Recent Colors row of the ribbon's colour menus"),
    ("review.replaceWord", "the Thesaurus pane (Shift+F7)"),
    ("app.forgetRecent", "Remove from Recent in the File view's Open list"),
    ("view.zoom", "the Zoom dialog (View ▸ Zoom, or the palette)"),
    ("view.handoutPerPage", "the Handout Master tab"),
    ("view.tab", "the key tips themselves"),
    ("app.language", "Preferences ▸ Language"),
    ("shape.setBounds", "the Format pane's Size fields"),
];

/// Commands an agent runs that a person has no use for: queries and steps the window takes
/// itself, with why.
const AGENT_ONLY: &[(&str, &str)] = &[
    ("file.adopt", "the window's own step when a file opens in the background"),
    ("file.openBytes", "an agent's open of bytes it holds; people use File ▸ Open"),
    ("file.inspectNative", "a query: what an archive holds"),
    ("shape.inspect", "a query"),
    ("shape.sites", "a query: a shape's connection sites"),
    ("slide.colorAt", "a query: the colour under a point"),
    ("slide.reuseList", "a query; people use Reuse Slides"),
    ("show.pace", "a query; the presenter view shows the pace"),
    ("interactive.results", "a query; the poll shows its results"),
];

/// Commands with no keyboard path yet: pointer-only gestures. Each is a known gap in the Phase 8
/// report; agents reach them through MCP. Remove an entry when its keyboard path lands.
const KNOWN_GAPS: &[(&str, &str)] = &[
    ("shape.movePoint", "Edit Points: dragging a point"),
    ("shape.addPoint", "Edit Points: the outline's right-click menu"),
    ("shape.deletePoint", "Edit Points: a point's right-click menu"),
    ("shape.deleteSegment", "Edit Points: a segment's right-click menu"),
    ("shape.closePath", "Edit Points: a point's right-click menu"),
    ("shape.openPath", "Edit Points: a point's right-click menu"),
    ("shape.pointType", "Edit Points: a point's right-click menu"),
    ("shape.segmentType", "Edit Points: a segment's right-click menu"),
    ("vector.moveVertex", "dragging a vector network's point"),
    ("shape.moveHandle", "dragging an adjust handle"),
    ("shape.adjust", "dragging an adjust handle"),
    ("shape.connect", "drawing a connector between two shapes"),
    ("arrange.nudge", "the arrow keys move a shape through shape.move; this is the agent's form"),
    ("guide.move", "dragging a guide"),
    ("guide.set", "dragging a guide"),
    ("guide.delete", "dragging a guide off the slide"),
    ("table.selectCells", "dragging across table cells"),
    ("media.seek", "the media bar's scrubber"),
    ("interactive.vote", "clicking a poll in the slide show (Labs)"),
    ("app.qat", "the ribbon's right-click Add to Quick Access Toolbar"),
    ("slide.rename", "no control in the window"),
    ("format.caps", "no control in the window"),
    ("font.add", "no control in the window"),
];

/// The ribbon tabs and what has to be selected for each to show.
fn ribbon_setups() -> Vec<(&'static str, Option<(&'static str, Value)>)> {
    let png = deckcraft_render::Image { width: 2, height: 2, pixels: [255, 0, 0, 255].repeat(4) }.to_png();
    let mut v: Vec<(&'static str, Option<(&'static str, Value)>)> =
        ["Home", "Insert", "Draw", "Design", "Transitions", "Animations", "Slide Show", "Record", "Review", "View"]
            .into_iter()
            .map(|t| (t, None))
            .collect();
    v.push(("Shape Format", Some(("shape.insert", json!({"preset": "rect", "rect": [100.0, 100.0, 200.0, 120.0], "text": "Text"})))));
    v.push((
        "Picture Format",
        Some(("insert.picture", json!({"data": deckcraft_engine::cmd::base64_encode(&png), "name": "a.png", "rect": [100, 100, 400, 200]}))),
    ));
    v.push(("Table Design", Some(("insert.table", json!({"rows": 2, "cols": 2, "rect": [80, 80, 600, 160]})))));
    v.push(("Layout", Some(("insert.table", json!({"rows": 2, "cols": 2, "rect": [80, 80, 600, 160]})))));
    v.push((crate::ribbon::DIAGRAM_TAB_ID, Some(("insert.smartArt", json!({"kind": "process", "items": ["Plan", "Build", "Ship"]})))));
    v.push(("Chart Design", Some(("insert.chart", json!({})))));
    v.push(("Slide Master", Some(("view.slideMaster", json!({})))));
    v.push(("Handout Master", Some(("view.handoutMaster", json!({})))));
    v.push(("Notes Master", Some(("view.notesMaster", json!({})))));
    v
}

fn harness(session: Session) -> Harness<'static, SlideApp> {
    let builder = Harness::builder().with_size(egui::vec2(1920.0, 1000.0)).with_step_dt(1.0 / 60.0);
    let h = crate::test_harness::harness_with(session, Services::default(), builder, |_| {});
    h.ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    h
}

/// Every command a ribbon key tip reaches, over every tab.
fn ribbon_commands() -> BTreeSet<String> {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut all = BTreeSet::new();
    for (tab, setup) in ribbon_setups() {
        let mut s = Session::new();
        deckcraft_engine::sample::open_sample(&mut s).unwrap();
        if let Some((cmd, params)) = setup {
            if !cmd.starts_with("view.") {
                s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
            }
            s.execute(cmd, &params).unwrap_or_else(|e| panic!("{tab}: {cmd}: {e}"));
            let _ = s.execute("text.exit", &json!({}));
        }
        let mut h = harness(s);
        h.run_steps(2);
        h.state_mut().ui.tab = tab.into();
        h.state_mut().ui.ribbon_collapsed = false;
        h.run_steps(4);
        let keyed = crate::ribbon::keyed_commands(&h.ctx);
        assert!(!keyed.is_empty(), "{tab}: the key tips reach no control, so the tab didn't show");
        all.extend(keyed.iter().map(|(id, _)| id.clone()));
    }
    all
}

/// The commands with a default key binding.
fn bound() -> BTreeSet<String> {
    let session = Session::with_new();
    let catalog = crate::app::catalog::build(&session, 0).unwrap();
    catalog
        .defs()
        .iter()
        .filter(|def| !def.defaults.is_empty())
        .map(|def| crate::app::catalog::edit_command_of(&def.command.id).to_string())
        .collect()
}

/// Every command (engine and window) with its parameter documentation.
fn all_commands() -> BTreeMap<String, &'static str> {
    let session = Session::with_new();
    let mut all: BTreeMap<String, &'static str> = session.commands().into_iter().map(|row| (row.id.to_string(), row.params)).collect();
    for row in UI_COMMANDS {
        all.insert(row.id.to_string(), row.params);
    }
    all
}

/// How each command is reached from the keyboard, or `None`.
fn paths() -> BTreeMap<String, Option<&'static str>> {
    let ribbon = ribbon_commands();
    let bound = bound();
    let hidden = ["app.language"];
    let session = Session::with_new();
    let places: BTreeMap<&str, &str> = session.commands().into_iter().filter_map(|row| row.menu.first().map(|m| (row.id, *m))).collect();
    let listed = |list: &[(&str, &str)], id: &str| list.iter().any(|(i, _)| *i == id);
    all_commands()
        .into_iter()
        .map(|(id, params)| {
            let place = places.get(id.as_str()).copied().unwrap_or("");
            let path = if bound.contains(&id) {
                Some("key")
            } else if ribbon.contains(&id) {
                Some("ribbon key tip")
            } else if !needs_arguments(params) && !hidden.contains(&id.as_str()) {
                Some("command palette")
            } else if RIBBON_PLACES.contains(&place) {
                Some("ribbon tab's menu")
            } else if PANE_PLACES.contains(&place) {
                Some("pane")
            } else if listed(OTHER_KEYS, &id) {
                Some("other keys")
            } else if listed(AGENT_ONLY, &id) {
                Some("agent only")
            } else if listed(KNOWN_GAPS, &id) {
                Some("KNOWN GAP")
            } else {
                None
            };
            (id, path)
        })
        .collect()
}

/// SlideCraft Phase 8: a command no key, palette row, key tip or pane control reaches fails here.
/// `SLIDECRAFT_KEYBOARD_REPORT=<file>` writes each command's path.
#[test]
fn every_command_has_a_keyboard_path() {
    let paths = paths();
    if let Ok(file) = std::env::var("SLIDECRAFT_KEYBOARD_REPORT") {
        let session = Session::with_new();
        let menus: BTreeMap<&str, Vec<&str>> = session.commands().into_iter().map(|row| (row.id, row.menu)).collect();
        let text: String = paths
            .iter()
            .map(|(id, path)| format!("{id}\t{}\t{}\n", path.unwrap_or("NONE"), menus.get(id.as_str()).map(|m| m.join(" > ")).unwrap_or_default()))
            .collect();
        let _ = std::fs::write(file, text);
    }
    let missing: Vec<&String> = paths.iter().filter(|(_, path)| path.is_none()).map(|(id, _)| id).collect();
    assert!(missing.is_empty(), "{} commands have no keyboard path: {missing:?}", missing.len());
    // The lists name real commands only, so they can't go stale.
    let known = all_commands();
    for (id, _) in OTHER_KEYS.iter().chain(AGENT_ONLY).chain(KNOWN_GAPS) {
        assert!(known.contains_key(*id), "{id} is listed but isn't a command");
    }
}

fn key(h: &mut Harness<'static, SlideApp>, key: egui::Key) {
    h.key_press(key);
    h.run_steps(2);
}

fn letter(c: char) -> egui::Key {
    egui::Key::from_name(&c.to_ascii_uppercase().to_string()).unwrap_or_else(|| panic!("no key for {c:?}"))
}

/// F10, a tab's letter and a control's letters run the control's command: here Insert ▸ New
/// Slide adds a slide without the pointer.
#[test]
fn the_key_tips_open_a_tab_and_run_a_control() {
    let _gpu = crate::gpu_lock::gpu_lock();
    let mut s = Session::new();
    deckcraft_engine::sample::open_sample(&mut s).unwrap();
    let mut h = harness(s);
    h.run_steps(3);
    let before = h.state().session.active().unwrap().doc.slides.len();
    let folder = craft::i18n::Folder::new("en");
    // The tab badges, as the ribbon assigns them: the File tab keeps F.
    let tabs: Vec<(&str, Option<&str>)> = std::iter::once(("File", Some("F")))
        .chain(["Home", "Insert", "Draw", "Design", "Transitions", "Animations", "Slide Show", "Record", "Review", "View"].map(|t| (t, None)))
        .collect();
    let tab_letters = craft::keymap::mnemonic::assign_keytips(&tabs, &[], &folder);
    key(&mut h, egui::Key::F10);
    for c in tab_letters[2].chars() {
        key(&mut h, letter(c));
    }
    h.run_steps(2);
    assert_eq!(h.state().ui.tab, "Insert", "the Insert tab's letter opens it");
    let keyed = crate::ribbon::keyed_commands(&h.ctx);
    let labels: Vec<(&str, Option<&str>)> = keyed.iter().map(|(_, label)| (label.as_str(), None)).collect();
    let letters = craft::keymap::mnemonic::assign_keytips(&labels, &[], &folder);
    let at = keyed.iter().position(|(id, _)| id == "slide.new").expect("Insert has New Slide");
    for c in letters[at].chars() {
        key(&mut h, letter(c));
    }
    h.run_steps(3);
    assert_eq!(h.state().session.active().unwrap().doc.slides.len(), before + 1, "New Slide ran from its key tip");
}

/// `docs/shortcuts.md`, built from the command catalogue and the slide show's keys.
fn shortcut_reference() -> String {
    use craft::keymap::Platform;
    use craft::ui::runtime::commands::CommandSet as _;
    let session = Session::with_new();
    let catalog = crate::app::catalog::build(&session, 0).unwrap();
    let mut rows: BTreeMap<String, Vec<(String, String, String, String)>> = BTreeMap::new();
    let menus: BTreeMap<&str, Vec<&str>> = session.commands().into_iter().map(|row| (row.id, row.menu)).collect();
    for def in catalog.defs() {
        if def.defaults.is_empty() {
            continue;
        }
        let id = crate::app::catalog::edit_command_of(&def.command.id).to_string();
        let place = menus.get(id.as_str()).and_then(|m| m.first().copied()).unwrap_or("Window");
        let place = if place.is_empty() { "Window" } else { place };
        let keys = |p: Platform| def.defaults.iter().map(|b| format!("`{}`", b.trigger.display(p))).collect::<Vec<_>>().join(", ");
        rows.entry(place.to_string()).or_default().push((def.label.replace('\n', " "), keys(Platform::Windows), keys(Platform::Mac), id));
    }
    let mut out = String::from(
        "# Keyboard shortcuts\n\n\
         > Generated from the command catalogue by `cargo test -p deckcraft-ui-egui keyboard_tests` \
         (`SLIDECRAFT_BLESS=1` rewrites it). Don't edit by hand.\n\n\
         SlideCraft can be used without a mouse:\n\n\
         - **Key tips.** Press and release **Alt** (Windows, Linux) or press **F10** (all systems) to put a letter on \
         each ribbon tab. Type a tab's letter to open it; its controls then show their letters, and typing them runs \
         the control. **Alt+letter** opens a tab at once. **Escape** steps back.\n\
         - **Command palette.** **Ctrl+Shift+P** (⌘⇧P on macOS) finds and runs any command that needs no value.\n\
         - **Panes and dialogs.** **F6** and **Shift+F6** move between the ribbon, the thumbnails, the slide and the \
         open pane; **Tab** and **Shift+Tab** move through a pane's or dialog's controls; **Enter** or **Space** \
         presses the focused control; **Escape** closes a menu or dialog.\n\
         - **The slide.** **Tab** and **Shift+Tab** select the next and previous object, the arrow keys nudge it, \
         and **Enter** edits its text or goes into a group.\n\n\
         Every command an agent can run is listed in [`mcp.md`](mcp.md); the test \
         `every_command_has_a_keyboard_path` fails when one has no keyboard path.\n",
    );
    for (place, mut list) in rows {
        list.sort();
        out.push_str(&format!("\n## {place}\n\n| Command | Windows and Linux | macOS | Id |\n|---|---|---|---|\n"));
        for (label, win, mac, id) in list {
            out.push_str(&format!("| {label} | {win} | {mac} | `{id}` |\n"));
        }
    }
    out.push_str("\n## Slide show and presenter view\n\n| Action | Keys |\n|---|---|\n");
    for def in crate::show::commands::ShowCommands::defs().unwrap() {
        if def.defaults.is_empty() {
            continue;
        }
        let keys: Vec<String> = def.defaults.iter().map(|b| format!("`{}`", b.trigger.display(Platform::Windows))).collect();
        out.push_str(&format!("| {} | {} |\n", def.label, keys.join(", ")));
    }
    out
}

#[test]
fn the_shortcut_reference_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/shortcuts.md");
    let made = shortcut_reference();
    if std::env::var_os("SLIDECRAFT_BLESS").is_some() {
        std::fs::write(&path, &made).unwrap();
    }
    let held = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(held == made, "docs/shortcuts.md is out of date: run with SLIDECRAFT_BLESS=1 and review the diff");
}
