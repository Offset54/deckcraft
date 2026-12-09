//! SlideCraft's Interactive section of the Format pane (Phase 5 Labs): edit a selected poll's or
//! alignment scale's words, and clear its votes. Each control runs `interactive.set` or
//! `interactive.reset`, the commands an agent uses through MCP. The section shows only while
//! Preferences ▸ Labs has interactive slides on, as the commands are disabled otherwise.

use deckcraft_model::Shape;
use deckcraft_model::interactive::Kind;

use super::{SlideApp, Ui, json, run};

/// A text field; its new text once it loses focus changed.
fn committed_field(ui: &mut Ui, key: egui::Id, current: &str, hint: &str, multiline: bool) -> Option<String> {
    let mut text: String = ui.data_mut(|d| d.get_temp(key)).unwrap_or_else(|| current.to_string());
    let edit = if multiline { egui::TextEdit::multiline(&mut text).desired_rows(3) } else { egui::TextEdit::singleline(&mut text) };
    let r = ui.add(edit.hint_text(hint).desired_width(f32::INFINITY));
    let changed = r.lost_focus() && text != current;
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(key, text.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(key));
    }
    changed.then_some(text)
}

/// The section, for the single selected shape `sh` when it is a poll or a scale.
pub(super) fn interactive_section(app: &mut SlideApp, ui: &mut Ui, sh: &Shape) {
    let Some(el) = sh.interactive.as_deref() else { return };
    if !app.session.prefs.labs_interactive {
        return;
    }
    let id = sh.id.0;
    ui.add_space(6.0);
    let heading = match el.kind {
        Kind::Poll => "Poll",
        Kind::Scale => "Alignment Scale",
    };
    ui.label(egui::RichText::new(heading).size(13.0).strong());
    ui.label("Question");
    if let Some(q) = committed_field(ui, egui::Id::unique(("interactive-question", id)), &el.question, "Question", false) {
        run(app, "interactive.set", json!({"id": id, "question": q}));
    }
    match el.kind {
        Kind::Poll => {
            ui.label("Options, one per line");
            let current = el.options.join("\n");
            if let Some(text) = committed_field(ui, egui::Id::unique(("interactive-options", id)), &current, "Option A", true) {
                let options: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
                run(app, "interactive.set", json!({"id": id, "options": options}));
            }
        }
        Kind::Scale => {
            let low = el.options.first().cloned().unwrap_or_default();
            let high = el.options.get(1).cloned().unwrap_or_default();
            ui.label("Low end");
            if let Some(t) = committed_field(ui, egui::Id::unique(("interactive-low", id)), &low, "Not at all", false) {
                run(app, "interactive.set", json!({"id": id, "low": t}));
            }
            ui.label("High end");
            if let Some(t) = committed_field(ui, egui::Id::unique(("interactive-high", id)), &high, "Completely", false) {
                run(app, "interactive.set", json!({"id": id, "high": t}));
            }
        }
    }
    let votes: u32 = el.votes.iter().sum();
    if ui.add_enabled(votes > 0, egui::Button::new("Clear Results")).on_hover_text(format!("{votes} votes so far")).clicked() {
        run(app, "interactive.reset", json!({"id": id}));
    }
}
