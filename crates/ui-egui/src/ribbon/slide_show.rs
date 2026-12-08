use super::{Icon, SlideApp, json};
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _, TooltipSpec};
use craft::ui::form::Field;
use craft::ui::layout_components::Stack;
use craft::ui::text::{NumberField, StepArrows};

/// Opens the slide show's start, setup, rehearsal and playback controls.
pub(crate) fn slide_show(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("slideShow.start", "Start", Icon::PlayFromStart.id().into()), |ui| {
        Button::command("show.start")
            .icon(Icon::PlayFromStart.id())
            .label(crate::i18n::t_flat("Play from Start"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command("show.fromCurrent")
            .icon(Icon::PlayFromCurrent.id())
            .label(crate::i18n::t_flat("Play from Current Slide"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        ToggleButton::command("show.presenter")
            .icon(Icon::PresenterView.id())
            .label(tl!("Presenter View"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "customShow"})))
            .icon(Icon::CustomShow.id())
            .label(crate::i18n::t_flat("Custom Show"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("slideShow.setup", "Set Up", Icon::SetUpShow.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "setupShow"})))
            .icon(Icon::SetUpShow.id())
            .label(tl!("Set Up Slide Show"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        ToggleButton::command("slide.hide").icon(Icon::HideSlide.id()).label(tl!("Hide Slide")).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("slideShow.rehearse", "Rehearse", Icon::RehearseTimings.id().into()), |ui| {
        Button::command(CommandRef::with_params("show.start", json!({"rehearse": true})))
            .icon(Icon::RehearseTimings.id())
            .label(crate::i18n::t_flat("Rehearse Timings"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::new(tl!("Record"))
            .icon(Icon::Record.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Record")).disabled_text(tl!("Recording narration needs audio capture (coming soon)")))
            .show(ui);
    });
    // SlideCraft (Phase 5): the talk's target length, which the presenter view paces the talk against.
    row.group(RibbonGroup::new("slideShow.talk", "Talk", Icon::RehearseTimings.id().into()), |ui| {
        let minutes = app.session.active().and_then(|d| d.doc.show.target_secs).map_or(0.0, |s| s as f64 / 60.0);
        let label = tl!("Talk Length");
        let mut field = Field::new(label).id_salt("talkLength").show(ui, |ui, _| {
            NumberField::new(label, Bind::given(Some(minutes)))
                .range(0.0..=1440.0)
                .step(0.5)
                .unit("min")
                .step_arrows(StepArrows::Trailing)
                .tooltip(TooltipSpec::new(tl!(
                    "How long the talk should take (0: no target). The Presenter View shows whether you are ahead or behind."
                )))
                .show(ui)
                .events
                .committed()
                .copied()
                .flatten()
        });
        if let Some(minutes) = field.settle(|_, value| value.take()).flatten() {
            let p = if minutes > 0.0 { json!({"minutes": minutes}) } else { json!({"none": true}) };
            if let Err(e) = app.run("show.target", p) {
                app.set_status(e);
            }
        }
    });
    row.group(RibbonGroup::new("slideShow.options", "Show Options", Icon::SetUpShow.id().into()), |ui| {
        Stack::new().show(ui, |ui, _| {
            let timings = app.session.active().is_none_or(|d| d.doc.show.use_timings);
            let output = Checkbox::new(Bind::given(timings)).label(tl!("Use Timings")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"useTimings": value}));
            }
            let narration = app.session.active().is_none_or(|d| !d.doc.show.without_narration);
            let output = Checkbox::new(Bind::given(narration)).label(tl!("Play Narrations")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"noNarration": !value}));
            }
            let media = app.session.active().is_none_or(|d| d.doc.show.show_media_controls);
            let output = Checkbox::new(Bind::given(media)).label(tl!("Show Media Controls")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"showMediaControls": value}));
            }
        });
    });
}

/// Opens rehearsal recording and its help link.
pub(crate) fn record(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("record.start", "Start", Icon::Record.id().into()), |ui| {
        Button::new(tl!("Cameo"))
            .icon(Icon::Cameo.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Cameo")).disabled_text(tl!("Camera capture is not available yet")))
            .show(ui);
        Button::command(CommandRef::with_params("show.start", json!({"rehearse": true})))
            .icon(Icon::PlayFromStart.id())
            .label(crate::i18n::t_flat("From Beginning"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        let from = app.session.active().map_or(0, |d| d.selection.slide);
        Button::command(CommandRef::with_params("show.start", json!({"from": from, "rehearse": true})))
            .icon(Icon::PlayFromCurrent.id())
            .label(crate::i18n::t_flat("From Current Slide"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("record.help", "Learn More", Icon::Help.id().into()), |ui| {
        if Button::new(crate::i18n::t_flat("Learn More")).icon(Icon::Help.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            app.open_url(deckcraft_engine::links::APP_PAGE);
        }
    });
}
