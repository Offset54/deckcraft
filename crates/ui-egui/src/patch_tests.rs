//! Tests of this fork's patches (see CUSTOM-BUILD.md), one module per patch. The custom build
//! runs every test whose path contains `patch_tests` before it packages anything.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use egui_kittest::Harness;

use crate::{Services, SlideApp};
use deckcraft_engine::Session;

mod crop_fit;
mod ink_replay;
mod kerning;
mod number_from;
mod reading_order;
mod recent_colors;
mod reverse_path;
mod save_picture;

/// The whole app in a test window, on `session`.
fn harness(session: Session, services: Services) -> Harness<'static, SlideApp> {
    crate::test_harness::harness(session, services)
}

/// The app on a new presentation.
fn new_app() -> Harness<'static, SlideApp> {
    harness(Session::with_new(), Services::default())
}

/// Sends one control request to the window, lets it draw, and returns the answer.
fn request(h: &mut Harness<'static, SlideApp>, method: &str, params: serde_json::Value) -> serde_json::Value {
    use craft::automation::control::{ControlRequest, Reply};
    let (request, _reply) = ControlRequest::new(method, params);
    let ctx = h.ctx.clone();
    let Reply::Done(answer) = crate::control::handle(h.state_mut(), &ctx, &request) else { panic!("{method} must reply") };
    h.run_steps(2);
    answer
}

/// The fields of the open dialog `key`, `None` while it is closed.
fn dialog_fields(h: &Harness<'static, SlideApp>, key: &str) -> Option<serde_json::Value> {
    crate::dialogs::inspect(&h.ctx).as_array()?.iter().find(|dialog| dialog["key"] == key).map(|dialog| dialog["fields"].clone())
}
