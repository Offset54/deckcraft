use super::galleries::{Fl, kurbo_flatten, layout_gallery, shapes_gallery};
use super::view::zoom_menu;
use super::{Icon, SlideApp, states};
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::pages::ui::TableSizePicker;
use craft::ui::buttons::{Arrangement, Button, SplitButton, SplitMenu};
use craft::ui::contract::{Bind, BodyCx, Entry, MemoKey, MemoProps, Props as _, Show as _, ShowContainer as _, TooltipSpec, Trigger};
use craft::ui::display::Divider;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::pickers::{IconPicker, IconPickerGroup, IconPickerGroups, IconPickerItem, IconPickerSearch};
use craft::ui::popover::Popover;
use craft::ui::primitives::{Glyph, IconSpec};
use craft::ui::runtime::access::PopupKind;
use craft::ui::runtime::commands;
use craft::ui::style::UiTokens;
use deckcraft_engine::ToolKind;
use egui::{Color32, Rect, Ui, pos2};
use serde_json::json;
use std::sync::OnceLock;

fn photo_album_button(app: &mut SlideApp, ui: &mut Ui) {
    let entries = [
        Entry::new("insert.photoAlbum", tl!("New Photo Album…")).enabled(commands::resolve(ui.ctx(), "insert.photoAlbum").enabled),
        Entry::new("insert.photoAlbumEdit", tl!("Edit Photo Album…")).enabled(commands::resolve(ui.ctx(), "insert.photoAlbumEdit").enabled),
    ];
    let picked = SplitButton::command("insert.photoAlbum", SplitMenu::Entries(&entries))
        .label(tl!("Photo Album"))
        .icon(Icon::Picture.id())
        .arrangement(Arrangement::Stacked)
        .arrow_label(tl!("Photo Album options"))
        .show(ui);
    if let Some(id) = picked.chosen {
        let _ = app.run(id, json!({}));
    }
}

/// Opens the groups for inserting slide content.
pub(crate) fn insert(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("slides", tl!("Slides"), Icon::NewSlide.id().into()), |ui| {
        SplitButton::<()>::command("slide.new", SplitMenu::Body(Box::new(|ui, cx| layout_gallery(app, ui, cx, "slide.new"))))
            .icon(Icon::NewSlide.id())
            .arrangement(Arrangement::Stacked)
            .arrow_label(crate::i18n::fmt(tl!("{name} options"), &[("name", crate::i18n::t_flat("New Slide").as_str())]))
            .show(ui);
    });
    row.group(RibbonGroup::new("tables", tl!("Tables"), Icon::Table.id().into()), |ui| {
        let button = Button::new(tl!("Table"))
            .icon(Icon::Table.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.table").enabled)
            .show(ui);
        Menu::new(crate::i18n::fmt(tl!("{name} options"), &[("name", tl!("Table"))])).opened_by(&button.response, Trigger::Click).show(
            ui,
            |ui, cx| {
                if let Some((rows, columns)) = TableSizePicker::new(tl!("Insert Table")).show(ui).picked {
                    let _ = app.run("insert.table", json!({"rows": rows, "cols": columns}));
                    cx.request_close();
                }
                Divider::horizontal().show(ui);
                if MenuItem::new(tl!("Insert Table…")).show(ui).ran {
                    app.open_dialog("table", json!({}));
                    cx.request_close();
                }
                MenuItem::command(states::tool_ref(&ToolKind::Shape { preset: deckcraft_engine::tools::DRAW_TABLE.into() }, false))
                    .label(tl!("Draw Table"))
                    .show(ui);
            },
        );
    });
    row.group(RibbonGroup::new("pictures", tl!("Images"), Icon::Picture.id().into()), |ui| {
        Button::command("app.insertPictureDialog").label(tl!("Pictures")).icon(Icon::Picture.id()).arrangement(Arrangement::Stacked).show(ui);
        photo_album_button(app, ui);
        Button::new(tl!("Screenshot"))
            .icon(Icon::Screenshot.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Screenshot")).disabled_text(tl!("Screenshot (not available yet)")))
            .show(ui);
    });
    row.group(RibbonGroup::new("illustrations", "Illustrations", Icon::Shapes.id().into()), |ui| {
        let shapes = Button::new(tl!("Shapes"))
            .icon(Icon::Shapes.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "shape.insert").enabled)
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(tl!("Shapes")).opened_by(&shapes.response, Trigger::Click).show(ui, |ui, cx| {
            if let Some(preset) = shapes_gallery(ui, cx) {
                let tool = states::tool_ref(&ToolKind::Shape { preset: preset.into() }, false);
                let _ = app.run(&tool.id, tool.params);
                cx.request_close();
            }
        });
        let icons = Button::new(tl!("Icons"))
            .icon(Icon::Icons.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.icon").enabled)
            .popup(PopupKind::Dialog)
            .show(ui);
        Popover::new(tl!("Icons"), Bind::kept()).overlay(|overlay| overlay.opened_by(&icons.response, Trigger::Click)).show(ui, |ui, cx| {
            icons_popup(app, ui, cx);
        });
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "smartart"})))
            .label(tl!("Diagram"))
            .icon(Icon::SmartArt.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
        let chart = Button::new(tl!("Chart"))
            .icon(Icon::Chart.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.chart").enabled)
            .popup(PopupKind::Menu)
            .show(ui);
        let entries: Vec<_> = chart_menu_types()
            .into_iter()
            .map(|kind| match kind {
                Some(kind) => Entry::new(format!("{kind:?}"), kind.label()),
                None => Entry::separator(),
            })
            .collect();
        if let Some(kind) = Menu::new("Chart types").opened_by(&chart.response, Trigger::Click).pick(ui, &entries).picked {
            let _ = app.run("insert.chart", json!({"type": kind}));
        }
    });
    row.group(RibbonGroup::new("links", tl!("Links"), Icon::Link.id().into()), |ui| {
        let zoom = Button::new(tl!("Zoom"))
            .icon(Icon::Zoom.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.zoom").enabled)
            .popup(PopupKind::Dialog)
            .show(ui);
        Popover::new("Zoom destinations", Bind::kept()).overlay(|overlay| overlay.opened_by(&zoom.response, Trigger::Click)).show(ui, |ui, cx| {
            zoom_menu(app, ui, cx);
        });
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "hyperlink"})))
            .label(tl!("Link"))
            .icon(Icon::Link.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
        let action = Button::new(tl!("Action"))
            .icon(Icon::Action.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.actionButton").enabled)
            .popup(PopupKind::Menu)
            .show(ui);
        Menu::new(crate::i18n::fmt(tl!("{name} options"), &[("name", tl!("Action"))])).opened_by(&action.response, Trigger::Click).show(
            ui,
            |ui, cx| {
                for kind in ["back", "forward", "beginning", "end", "home", "information", "return", "movie", "document", "sound", "help", "custom"] {
                    MenuItem::command(CommandRef::with_params("insert.actionButton", json!({"kind": kind})))
                        .label(crate::i18n::fmt(tl!("Action Button: {kind}"), &[("kind", kind)]))
                        .show(ui);
                }
                Divider::horizontal().show(ui);
                let has_selection = app.session.active().is_some_and(|s| !s.selection.shapes.is_empty());
                if MenuItem::new(tl!("Action Settings…")).enabled(has_selection).show(ui).ran {
                    app.open_dialog("action", json!({}));
                    cx.request_close();
                }
            },
        );
    });
    row.group(RibbonGroup::new("comments", tl!("Comments"), Icon::Comment.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "comment"})))
            .label(tl!("Comment"))
            .icon(Icon::Comment.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("text", tl!("Text"), Icon::TextBox.id().into()), |ui| {
        Button::command("insert.textBox").icon(Icon::TextBox.id()).arrangement(Arrangement::Stacked).show(ui);
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "headerFooter"})))
            .label(crate::i18n::t_flat("Header & Footer"))
            .icon(Icon::HeaderFooter.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
        let decorative = Button::new(tl!("Decorative Text"))
            .icon(Icon::WordArt.id())
            .arrangement(Arrangement::Stacked)
            .enabled(commands::resolve(ui.ctx(), "insert.wordArt").enabled)
            .show(ui);
        Menu::new("Decorative Text styles").opened_by(&decorative.response, Trigger::Click).show(ui, |ui, _| {
            for style in 0..6 {
                MenuItem::command(CommandRef::with_params("insert.wordArt", json!({"style": style})))
                    .label(crate::i18n::fmt(tl!("Decorative Text style {n}"), &[("n", (style + 1).to_string().as_str())]))
                    .show(ui);
            }
        });
        Button::command("insert.dateTime").icon(Icon::DateTime.id()).arrangement(Arrangement::Stacked).show(ui);
        Button::command("insert.slideNumber").icon(Icon::SlideNumber.id()).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("symbols", tl!("Symbols"), Icon::Symbol.id().into()), |ui| {
        for (id, icon, label) in [("equation", Icon::Equation, "Equation"), ("symbol", Icon::Symbol, "Symbol")] {
            Button::command(CommandRef::with_params("app.dialog", json!({"id": id})))
                .label(tl!(label))
                .icon(icon.id())
                .arrangement(Arrangement::Stacked)
                .show(ui);
        }
    });
    row.group(RibbonGroup::new("media", tl!("Media"), Icon::Video.id().into()), |ui| {
        Button::command("app.insertVideoDialog").label(tl!("Video")).icon(Icon::Video.id()).arrangement(Arrangement::Stacked).show(ui);
        Button::command("app.insertAudioDialog").label(tl!("Audio")).icon(Icon::Audio.id()).arrangement(Arrangement::Stacked).show(ui);
    });
    // Phase 7: plugins, where PowerPoint keeps its Add-ins.
    row.group(RibbonGroup::new("insert.plugins", tl!("Plugins"), Icon::Link.id().into()), |ui| {
        plugins_menu(app, ui);
        // The image-generation hook, once the user has set up a program (Preferences).
        if app.session.prefs.image_generator.is_some()
            && Button::new(tl!("Generate Picture…"))
                .icon(Icon::Picture.id())
                .arrangement(Arrangement::Stacked)
                .enabled(commands::resolve(ui.ctx(), "picture.generateFill").enabled)
                .show(ui)
                .clicked()
        {
            app.open_dialog("generateFill", json!({}));
        }
    });
    // Labs: interactive slides (Preferences ▸ Labs).
    if app.session.prefs.labs_interactive {
        let next = app.session.active().map(|d| (d.selection.slide + 1).min(d.doc.slides.len().saturating_sub(1))).unwrap_or(0);
        row.group(RibbonGroup::new("insert.labs", tl!("Interactive"), Icon::Chart.id().into()), |ui| {
            for (icon, label, id, params) in [
                (Icon::Chart, "Poll", "interactive.poll", json!({"question": "What do you think?", "options": ["Option A", "Option B", "Option C"]})),
                (
                    Icon::ChartStyles,
                    "Alignment\nScale",
                    "interactive.scale",
                    json!({"question": "How sure are we?", "low": "Not at all", "high": "Completely"}),
                ),
                (Icon::Link, "Prototype\nLink", "interactive.link", json!({"slide": next, "animation": "smartAnimate"})),
            ] {
                Button::command(CommandRef::with_params(id, params)).label(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).show(ui);
            }
        });
    }
}

fn icons_popup(app: &mut SlideApp, ui: &mut Ui, cx: &mut BodyCx<'_>) {
    static GLYPHS: OnceLock<Vec<IconGlyph>> = OnceLock::new();
    let glyphs = GLYPHS.get_or_init(|| deckcraft_engine::icons::icons().iter().map(|icon| IconGlyph { name: icon.name }).collect());
    let mut groups: Vec<IconPickerGroup<&'static str>> = Vec::new();
    for (icon, glyph) in deckcraft_engine::icons::icons().iter().zip(glyphs) {
        let at = match groups.iter().position(|group| group.name == icon.category) {
            Some(at) => at,
            None => {
                groups.push(IconPickerGroup::new(icon.category, Vec::new()));
                groups.len() - 1
            }
        };
        groups[at].items.push(IconPickerItem::new(icon.name, icon.label).keywords(vec![icon.label.to_lowercase()]).icon(IconSpec::glyph(glyph)));
    }
    // The library scrolls its own rows under the search field, showing as many rows as production's 420-point list.
    if let Some(name) = IconPicker::new(tl!("Icons"), Bind::given(None), &groups)
        .group_display(IconPickerGroups::FlatWhileSearching)
        .search(IconPickerSearch::KeepsQuery)
        .empty(tl!("No icons match."))
        .max_rows(12)
        .columns(9)
        .show(ui)
        .picked
    {
        let _ = app.run("insert.icon", json!({"name": name}));
        cx.request_close();
    }
}

struct IconGlyph {
    name: &'static str,
}

impl MemoProps for IconGlyph {
    fn key(&self, key: &mut MemoKey) {
        key.feed_hash(&self.name);
    }
}

impl Glyph for IconGlyph {
    fn paint(&self, painter: &egui::Painter, _tokens: &UiTokens, rect: Rect, color: Color32, _mirrored: bool) {
        let Some(icon) = deckcraft_engine::icons::find(self.name) else { return };
        let Some(outline) = deckcraft_engine::icons::outline(self.name) else { return };
        let mut path = outline.clone();
        let view = deckcraft_engine::icons::VIEW;
        path.apply_affine(deckcraft_geom::Affine::scale_non_uniform(rect.width().max(1.0) as f64 / view, rect.height().max(1.0) as f64 / view));
        let width = (rect.width() * icon.stroke as f32 / view as f32).clamp(1.0, 3.5);
        let stroke_path = |points: Vec<egui::Pos2>, closed: bool| {
            if points.len() > 1 {
                if !closed {
                    painter.circle_filled(points[0], width / 2.0, color);
                    painter.circle_filled(points[points.len() - 1], width / 2.0, color);
                }
                painter.add(egui::Shape::Path(egui::epaint::PathShape {
                    points,
                    closed,
                    fill: Color32::TRANSPARENT,
                    stroke: egui::epaint::PathStroke::new(width, color),
                }));
            }
        };
        let mut points = Vec::new();
        kurbo_flatten(&path, |element| match element {
            Fl::Move(x, y) => {
                stroke_path(std::mem::take(&mut points), false);
                points.push(pos2(rect.min.x + x as f32, rect.min.y + y as f32));
            }
            Fl::Line(x, y) => points.push(pos2(rect.min.x + x as f32, rect.min.y + y as f32)),
            Fl::Close => stroke_path(std::mem::take(&mut points), true),
        });
        stroke_path(points, false);
    }
}

/// The chart types in the Insert Chart and Change Chart Type menus: the main ones, a separator
/// (`None`), then the Office 2016 types not already listed.
pub(super) fn chart_menu_types() -> Vec<Option<deckcraft_model::chart::ChartType>> {
    use deckcraft_model::chart::ChartType;
    let mut v: Vec<Option<ChartType>> = ChartType::MAIN.iter().copied().map(Some).collect();
    v.push(None);
    v.extend(ChartType::OFFICE_2016.iter().copied().filter(|k| !ChartType::MAIN.contains(k)).map(Some));
    v
}

/// Phase 7: the installed plugins' commands (each run is one undo step), file access for those
/// that ask, and Import Plugin…. A command runs with its parameters' defaults.
pub(super) fn plugins_menu(app: &mut SlideApp, ui: &mut Ui) {
    let plugins = app.session.prefs.plugins.clone();
    let opener = Button::new(tl!("Plugins")).icon(Icon::Link.id()).arrangement(Arrangement::Stacked).popup(PopupKind::Menu).show(ui);
    Menu::new(tl!("Plugins")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, _| {
        if plugins.is_empty() {
            MenuItem::heading(tl!("No plugins installed")).show(ui);
        }
        for p in &plugins {
            let m = &p.manifest;
            MenuItem::heading(m.name.clone()).show(ui);
            for c in &m.commands {
                MenuItem::command(CommandRef::with_params("plugin.run", json!({"id": m.id, "command": c.id}))).label(c.label.clone()).show(ui);
            }
            if m.permissions.files {
                let rows = [Entry::new(true, tl!("Allow it to read and write files")).checked(p.files_granted)];
                if Menu::inline(tl!("File access")).pick(ui, &rows).picked.is_some() {
                    let _ = app.run("plugin.grant", json!({"id": m.id, "files": !p.files_granted}));
                }
            }
            MenuItem::command(CommandRef::with_params("plugin.remove", json!({"id": m.id}))).label(tl!("Remove")).show(ui);
            Divider::horizontal().show(ui);
        }
        MenuItem::command("app.importPluginDialog").label(tl!("Import Plugin…")).show(ui);
    });
}
