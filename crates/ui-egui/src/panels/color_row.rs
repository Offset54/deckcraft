//! Colour rows share the same conversion and delayed eyedropper route as ribbon menus.

use craft::color_ui::ui::{ColorPick, ThemeColorMenu};
use craft::theme::Srgba;
use craft::ui::buttons::Button;
use craft::ui::choice::{SwatchSpacing, SwatchTable};
use craft::ui::contract::{Bind, BodyCx, FieldLayout, Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::controls::disclosure::DisclosureGlyph;
use craft::ui::display::Text;
use craft::ui::form::Field;
use craft::ui::popover::Popover;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::{Env, Label, Word};
use craft::ui::style::TypeRole;
use deckcraft_model::ColorRef;
use egui::Ui;

use crate::SlideApp;
use crate::eyedropper::{self, Target};

craft::ui::words! {
    /// The accessible name of a colour opener beside its property label.
    struct ColorRowWords {
        /// `{label}` identifies the property whose colour will be edited.
        named: template "formatShape.namedColor" = "{label} color";
    }
}

fn color_ref(pick: ColorPick) -> Option<Option<ColorRef>> {
    match pick {
        ColorPick::Scheme { slot, mods, .. } => Some(Some(mods.into_iter().fold(ColorRef::scheme(slot), ColorRef::with))),
        ColorPick::Rgb(color) => Some(Some(ColorRef::rgb(color))),
        ColorPick::None => Some(None),
        _ => None,
    }
}

/// Shows the shared menu body and arms its keyed eyedropper request. SlideCraft adds the
/// presentation's Recent Colors above it, and remembers a colour typed into More Colors there.
pub(crate) fn color_menu(app: &mut SlideApp, ui: &mut Ui, cx: &mut BodyCx<'_>, key: &str, none: Option<&str>) -> Option<Option<ColorRef>> {
    let recent_pick = recent_colors_row(app, ui, cx);
    let scheme = app.color_scheme();
    let mut menu = ThemeColorMenu::new(Word::plain("Color"), &scheme).key(key);
    if let Some(label) = none {
        menu = menu.none(label.to_owned());
    }
    let output = menu.show(ui, cx);
    if output.eyedropper.is_some() {
        eyedropper::arm(app, Target::Menu(key.to_owned()));
    }
    if let Some(ColorPick::Rgb(color)) = &output.pick {
        note_custom(ui.ctx(), *color);
    }
    recent_pick.or_else(|| output.pick.and_then(color_ref))
}

/// Recent Colors: the presentation's custom colours, newest first, as one row of swatches. A pick
/// applies it without moving it in the list.
fn recent_colors_row(app: &SlideApp, ui: &mut Ui, cx: &mut BodyCx<'_>) -> Option<Option<ColorRef>> {
    let recent = app.session.active().map(|d| d.doc.recent_colors.clone()).unwrap_or_default();
    if recent.is_empty() {
        return None;
    }
    let swatches: Vec<(Label, Srgba)> = recent
        .iter()
        .map(|c| (Label::from(format!("{} #{}", tl!("Recent color"), c.hex())), Srgba::from(craft::theme::Rgba([c.r, c.g, c.b, c.a]))))
        .collect();
    Text::new(tl!("Recent Colors")).role(TypeRole::BodyStrong).show(ui);
    let table = SwatchTable::new(tl!("Recent Colors"), &swatches)
        .per_row(10)
        .selection(Bind::given(craft::behavior::Selection::default()))
        .tips(true)
        .spacing(SwatchSpacing::Spaced)
        .show_all(ui);
    let picked = table.selected.and_then(|at| recent.get(at)).map(|c| Some(ColorRef::rgb(*c)));
    if picked.is_some() {
        cx.request_close();
    }
    picked
}

/// A colour from More Colors or the Eyedropper (any RGB pick that is not one of the menu's
/// standard colours) joins Recent Colors at the next frame (`recent_colors::tick`).
fn note_custom(ctx: &egui::Context, color: deckcraft_model::Rgba) {
    if !deckcraft_color::STANDARD_COLORS.iter().any(|(standard, _)| *standard == color) {
        crate::recent_colors::note(ctx, color);
    }
}

/// Takes one answer for this opener after its popover has closed.
pub(crate) fn take_color_answer(app: &mut SlideApp, key: &str) -> Option<Option<ColorRef>> {
    let pick = ThemeColorMenu::take_answer(&mut app.host_answers, key)?;
    if let ColorPick::Rgb(color) = &pick {
        // An Eyedropper colour is a custom one, even when it matches a standard colour.
        let _ = app.session.execute("format.recentColor", &serde_json::json!({"color": format!("#{}", color.hex())}));
    }
    color_ref(pick)
}

/// Shows a labelled colour opener for a semantic target/property key scoped to the active document.
pub(crate) fn color_row(
    app: &mut SlideApp,
    ui: &mut Ui,
    key: &str,
    label: &str,
    none: Option<&str>,
    on_pick: impl FnOnce(&mut SlideApp, Option<ColorRef>),
) {
    color_row_named(app, ui, key, label, label == "Color", none, on_pick);
}

/// Like [`color_row`], with the opener showing `current` as a chip in place of its word: a colour that is always set
/// (a pattern's foreground and background).
pub(crate) fn color_row_showing(
    app: &mut SlideApp,
    ui: &mut Ui,
    key: &str,
    label: &str,
    current: Srgba,
    on_pick: impl FnOnce(&mut SlideApp, Option<ColorRef>),
) {
    color_opener(app, ui, key, label, Face::Chip(current), on_pick);
}

/// Like [`color_row`], with the opener named by its label alone (`plain`) or as "{label} color".
pub(crate) fn color_row_named(
    app: &mut SlideApp,
    ui: &mut Ui,
    key: &str,
    label: &str,
    plain: bool,
    none: Option<&str>,
    on_pick: impl FnOnce(&mut SlideApp, Option<ColorRef>),
) {
    color_opener(app, ui, key, label, Face::Word { plain, none }, on_pick);
}

/// What a colour opener shows.
#[derive(Clone, Copy)]
enum Face<'a> {
    /// The word "Color", the opener named by its label alone (`plain`) or as "{label} color"; the menu offers `none`.
    Word { plain: bool, none: Option<&'a str> },
    /// The current colour as a chip, the opener named "{label} color".
    Chip(Srgba),
}

fn color_opener(app: &mut SlideApp, ui: &mut Ui, key: &str, label: &str, face: Face<'_>, on_pick: impl FnOnce(&mut SlideApp, Option<ColorRef>)) {
    let Some(uid) = app.session.active().map(|st| st.uid) else { return };
    let key = format!("fmt-color:{uid}:{key}");
    let (plain, none) = match face {
        Face::Word { plain, none } => (plain, none),
        Face::Chip(_) => (false, None),
    };
    let name = if plain {
        Label::from(Word::plain(tl!("Color")))
    } else {
        Label::from(Env::of(ui).words::<ColorRowWords>().named.fill(&[("label", label)]))
    };
    let mut field = Field::new(crate::i18n::t(label).to_owned()).layout(FieldLayout::Beside).id_salt(&key).show(ui, |ui, _| {
        let button = Button::new(name.clone()).keeps_name(true).trailing_icon(DisclosureGlyph::dropdown());
        match face {
            Face::Chip(color) => button.icon(IconSpec::swatch(color)).painted(Label::Empty),
            Face::Word { .. } => button.painted(Word::plain(tl!("Color"))),
        }
        .show(ui)
    });
    field.settle(|_, output| {
        let mut popup = Popover::new(Word::plain("Color"), Bind::kept().reset(false))
            .id_salt(format!("{key}:menu"))
            .overlay(|overlay| overlay.opened_by(&output.response, Trigger::Click))
            .show(ui, |ui, cx| color_menu(app, ui, cx, &key, none));
        let picked = popup.settle(|_, pick| pick.take()).flatten();
        let answer = take_color_answer(app, &key);
        if let Some(pick) = picked.or(answer) {
            on_pick(app, pick);
        }
    });
}
