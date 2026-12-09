//! SlideCraft Phase 8: the slide's objects as AccessKit nodes inside the slide canvas, so a screen
//! reader can list what is on the slide and a magnifier can follow the selection
//! (standards/accessibility.md rule 5, drawn surfaces). Each visible, non-decorative object on the
//! current slide gets a node in slide order: its layer name, a description (its alt text, else its
//! text), whether it is selected, and its box on screen. Pictures, charts and media are images;
//! the rest are groups. Nodes are only built while a screen reader asks for the tree.

use craft::behavior::kurbo::Point;
use craft::ui::canvas::CanvasSpace;
use deckcraft_model::{Shape, ShapeKind};
use egui::accesskit::{self, Role};
use egui::{Id, Ui};

use crate::SlideApp;

/// The longest text a node's description carries.
const MAX_TEXT: usize = 300;

/// What kind of object `shape` is, in words, and its role.
fn kind(shape: &Shape) -> (&'static str, Role) {
    match &shape.kind {
        ShapeKind::Picture { .. } => ("Picture", Role::Image),
        ShapeKind::Chart(_) => ("Chart", Role::Image),
        ShapeKind::Media(_) => ("Media", Role::Image),
        ShapeKind::Table(_) => ("Table", Role::Group),
        ShapeKind::Group { .. } if shape.frame.is_some() => ("Frame", Role::Group),
        ShapeKind::Group { .. } => ("Group", Role::Group),
        ShapeKind::Connector { .. } => ("Connector", Role::Group),
        _ if shape.text_box => ("Text box", Role::Group),
        _ => ("Shape", Role::Group),
    }
}

/// The description a screen reader reads after the name: alt text first, else the object's text.
fn describe(shape: &Shape) -> String {
    let alt = [shape.title.trim(), shape.descr.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(": ");
    if !alt.is_empty() {
        return alt;
    }
    let text = shape.text.as_ref().map(|t| t.text().replace('\n', " ")).unwrap_or_default();
    text.chars().take(MAX_TEXT).collect()
}

/// The node's id for `shape`.
pub(crate) fn node_id(shape: &Shape) -> Id {
    Id::unique(("slidecraft.canvas.object", shape.id.0))
}

/// Publishes the current slide's objects under the canvas body `ui`.
pub(super) fn publish(app: &SlideApp, ui: &Ui, space: &CanvasSpace) {
    let ctx = ui.ctx();
    // No tree is being built (no screen reader asked): nothing to do.
    if ctx.with_accesskit_parents(|_| ()).is_none() {
        return;
    }
    let Some(st) = app.session.active() else { return };
    let Some(slide) = st.current_slide() else { return };
    let selected: Vec<_> = st.selected_shapes().iter().map(|s| s.id).collect();
    let parent = ui.unique_id();
    let count = slide.shapes.iter().filter(|s| !s.hidden && !s.decorative).count();
    for (n, shape) in slide.shapes.iter().filter(|s| !s.hidden && !s.decorative).enumerate() {
        let Some(x) = shape.xfrm else { continue };
        let a = space.view.to_screen(Point::new(x.x, x.y));
        let b = space.view.to_screen(Point::new(x.x + x.w, x.y + x.h));
        let rect = egui::Rect::from_two_pos(a, b);
        let (what, role) = kind(shape);
        let name = if shape.name.trim().is_empty() { crate::i18n::t(what).to_string() } else { shape.name.clone() };
        let description = describe(shape);
        let id = node_id(shape);
        ctx.register_accesskit_parent(id, parent);
        let is_selected = selected.contains(&shape.id);
        ctx.accesskit_node_builder(id, |node| {
            node.set_role(role);
            node.set_label(name);
            node.set_role_description(crate::i18n::t(what).to_string());
            if !description.is_empty() {
                node.set_description(description);
            }
            node.set_selected(is_selected);
            node.set_position_in_set(n + 1);
            node.set_size_of_set(count);
            node.set_bounds(accesskit::Rect { x0: rect.min.x.into(), y0: rect.min.y.into(), x1: rect.max.x.into(), y1: rect.max.y.into() });
        });
    }
}
