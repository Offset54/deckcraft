//! The slide picture and editor controls share one canvas view and one input owner.

use craft::behavior::canvas::zoom;
use craft::behavior::kurbo::{Rect as DocRect, Size};
use craft::behavior::{Proposal, ZoomScheme};
use craft::ui::canvas::{
    Canvas, CanvasScrollbars, NavigationOptions, PageBorder, PageFrame, Pasteboard, ScrollBounds, ShownBars, ToolHost, ViewTarget, WheelScheme,
    canvas_space, tool_pass,
};
use craft::ui::contract::{Bind, Props, Show, ShowContainer, response_of};
use craft::ui::display::{Shade, Text};
use craft::ui::runtime::env::{Env, Word};
use craft::ui::style::TypeRole;
use deckcraft_engine::Target;
use egui::{Rect, Ui};

use crate::SlideApp;

pub(crate) mod access;
pub(crate) mod context_menu;
pub(crate) mod guides;
pub(crate) mod handles;
mod media;
pub(crate) mod picture;
pub(crate) mod previews;
mod rulers;
pub(crate) mod text_host;
pub(crate) mod tool;

pub(crate) use rulers::doc_unit;

fn navigation() -> NavigationOptions {
    let mut navigation = NavigationOptions::default();
    navigation.wheel = WheelScheme::Document;
    navigation.pinch_zooms = true;
    navigation.overscroll = false;
    navigation.trackpad_rotate = false;
    navigation
}

/// Shows the slide picture, its controls and the engine's canvas tool in paint order.
pub(crate) fn show(app: &mut SlideApp, ui: &mut Ui) {
    let Some(st) = app.session.active() else { return };
    let page = deckcraft_engine::page_size(st);
    let size = Size::new(page.width, page.height);
    let document = DocRect::from_origin_size((0.0, 0.0), size);
    let empty = st.selection.target == Target::Slides && st.doc.slides.is_empty();
    let room = ui.available_rect_before_wrap();
    // Pictures and controls must stay inside the editor's room beside the notes and side panes.
    ui.set_clip_rect(ui.clip_rect().intersect(room));
    let env = Env::of(ui);
    let scheme = env.get::<ZoomScheme>();
    let ppp = ui.ctx().pixels_per_point();
    let mut view = app.canvas_view;
    let mut jumped = false;
    if let Some(zoom) = app.ui.zoom {
        let device = f64::from(zoom) * scheme.hundred;
        if (zoom::device(&view, ppp) / scheme.hundred) as f32 != zoom {
            view = zoom::with_device(&view, device, size, ppp, &scheme);
            jumped = true;
        }
    } else {
        // Fit to Window: a view without a rect opens fitted on this pass's rect before the pass's input, so a pinch or
        // wheel zoom made at the fit still applies (a queued Fit on Screen would run after it and undo it).
        view.rect = Rect::NOTHING;
    }
    let strips = (app.ui.ruler && !app.anim_preview_active()).then(|| rulers::rulers(app)).flatten();
    let canvas_id = ui.scope_id().with("slide_canvas");
    let strips_clip = ui.clip_rect().intersect(room);
    let mut canvas = Canvas::new(Word::plain("Slide canvas"))
        .id(canvas_id)
        .document(ViewTarget::new(size).fit_ceiling(scheme.max_device()).scroll(ScrollBounds::FitMargin))
        .view(Bind::given(view))
        .navigation(navigation())
        .keys_to_body(true)
        .with_rulers(strips)
        .rulers(rulers::ruler_text(app.session.prefs.units), rulers::ruler_text(app.session.prefs.units));
    if jumped {
        canvas = canvas.jumped();
    }
    let mut body_view = None;
    let shown = canvas.show_at(ui, room, |ui, body| {
        let Some(space) = canvas_space(&body.env) else { return };
        let mut ask = None;
        let mut view = space.target();
        let pages = if empty { Vec::new() } else { vec![PageFrame::new(document)] };
        Pasteboard::new(Word::plain("Slide pasteboard"), &pages).border(PageBorder::Line).show_at(ui, body.rect);
        if empty {
            let mut prompt = Text::new(Word::plain("Click to add first slide")).role(TypeRole::Heading).shade(Shade::Muted);
            let extent = prompt.measure_in(ui, Proposal::Width(body.rect.width()));
            prompt.show_at(ui, Rect::from_center_size(body.rect.center(), extent));
        }
        picture::show(app, ui, &space);
        access::publish(app, ui, &space);
        app.perf.render_ms = app.picture.last_render_ms;
        media::show_frames(app, ui, &space);
        if !app.anim_preview_active() {
            guides::show_grid(app, ui, &space);
            show_layout_grids(app, ui, &space);
            app.session.tool.guides_visible = app.ui.guides;
            guides::show_guides(app, ui, &space, canvas_id);
            handles::show(app, ui, &space);
            ask = text_host::show_editor(app, ui, &space).and_then(|output| output.context);
            text_host::show_selection_ime(app, ui, &space);
            rulers::show_text_ruler(app, ui, &space, room, strips_clip);
            squiggles::show_marks(app, ui, &space);
            media::show_controls(app, ui, &space);
            // PLAN: assumed pub(super) fn slide_gifs(app: &mut SlideApp, now: f64) -> Vec<crate::media::Gif> (canvas-w7)
            let gifs = picture::slide_gifs(app, ui.input(|input| input.time));
            media::gif_buttons(app, ui, &space, &gifs);
            crate::panels::comments::canvas_pins(app, ui, &space);
        }
        if let Some(pass) = tool_pass(&body.env) {
            let result = if !app.anim_preview_active()
                && let Some(mut dropper) = crate::eyedropper::tool(app)
            {
                let result = ToolHost::new().run(ui, &pass, &mut dropper);
                crate::eyedropper::after_pass(app, ui.ctx(), dropper, space.view.rect);
                result
            } else {
                let env = Env::of(ui);
                let mut engine = tool::EngineTool::new(app, ui.ctx(), &env);
                ToolHost::new().run(ui, &pass, &mut engine)
            };
            ask = result.context.map(|request| request.at).or(ask);
            if let Some(next) = result.view {
                view = next;
            }
        }
        app.canvas_view = view;
        if let Some(response) = response_of(ui, body.resolved.id) {
            context_menu::show(app, ui, &response, ask);
        }
        let bars = CanvasScrollbars::new(Word::plain("Canvas scroll bars"), Bind::given(view), document)
            .bars(ShownBars::Overflowing)
            .show_at(ui, space.view.rect);
        if let Some(next) = bars.view.value() {
            view = *next;
        }
        body_view = Some(view);
    });
    if let Some(view) = body_view.or(shown.output.view) {
        app.canvas_view = view;
    }
    if shown.output.zoomed {
        app.ui.zoom = Some((zoom::device(&app.canvas_view, ppp) / scheme.hundred) as f32);
    }
}

/// SlideCraft grid styles (Phase 4.2): the columns and rows of the slide's grid style, and of
/// frames that use one, drawn as translucent bands while editing (never in output).
fn show_layout_grids(app: &SlideApp, ui: &Ui, space: &craft::ui::canvas::CanvasSpace) {
    use craft::behavior::kurbo::Point;
    use deckcraft_model::design_styles::{LayoutGrid, StyleKind};
    let Some(st) = app.session.active().filter(|d| d.selection.target == Target::Slides) else { return };
    let Some(ds) = st.doc.design_system() else { return };
    let Some(slide) = st.doc.slides.get(st.selection.slide) else { return };
    let grid = |id: u32| ds.styles.iter().find(|s| s.id == id).and_then(|s| if let StyleKind::Grid { grid } = &s.kind { Some(*grid) } else { None });
    let mut boxes: Vec<(LayoutGrid, deckcraft_geom::Xfrm)> = vec![];
    if let Some(g) = slide.grid_style.and_then(grid) {
        boxes.push((g, deckcraft_geom::Xfrm::new(0.0, 0.0, st.doc.slide_size.width, st.doc.slide_size.height)));
    }
    deckcraft_model::walk(&slide.shapes, &mut |sh, _| {
        if let (Some(g), Some(x)) = (sh.styles.and_then(|r| r.grid).and_then(grid), sh.xfrm) {
            boxes.push((g, x));
        }
    });
    if boxes.is_empty() {
        return;
    }
    let painter = ui.painter_at(space.view.rect);
    let fill = egui::Color32::from_rgba_unmultiplied(255, 80, 80, 28);
    let band =
        |x0: f64, y0: f64, x1: f64, y1: f64| Rect::from_two_pos(space.view.to_screen(Point::new(x0, y0)), space.view.to_screen(Point::new(x1, y1)));
    for (g, b) in boxes.into_iter().take(64) {
        for (x0, x1) in g.columns_in(b.x, b.w) {
            painter.rect_filled(band(x0, b.y, x1, b.y + b.h), egui::CornerRadius::ZERO, fill);
        }
        for (y0, y1) in g.rows_in(b.y, b.h) {
            painter.rect_filled(band(b.x, y0, b.x + b.w, y1), egui::CornerRadius::ZERO, fill);
        }
    }
}

pub(super) mod preview;
pub mod squiggles;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod ruler_tests;

#[cfg(test)]
mod guides_tests;

#[cfg(test)]
#[path = "media_bar_tests.rs"]
mod media_bar_tests;
