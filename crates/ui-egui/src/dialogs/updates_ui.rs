//! One background check at start-up (and on demand from Help) for a newer release, and the modal
//! prompt that offers to update and restart. The flow itself is `craft_update::updater::Updater`.

use craft_update::updater::{Action, Status, Updater};
use craft_update::{CheckResultDialog, CheckResultResponse};

use crate::SlideApp;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whether SlideCraft looks for updates at all (decision 018). Off: `UPDATE_APP` still names
/// DeckCraft's release feed (`storytold/deckcraft`), and installing one of those releases would
/// replace SlideCraft with upstream DeckCraft. Turn it on only once `UPDATE_APP` points at
/// SlideCraft's own published releases.
pub(crate) const SELF_UPDATE: bool = false;

/// What Help > Check for Updates says while [`SELF_UPDATE`] is off.
pub(crate) const NO_SELF_UPDATE: &str = "SlideCraft doesn't update itself yet: new versions are published at github.com/Offset54/deckcraft";

pub(crate) struct Runtime {
    updater: Updater,
    /// The desktop host turns the check at start on; tests and the web build leave it off.
    enabled: bool,
    check_requested: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            updater: custom_build_updater(Updater::new(&crate::UPDATE_APP, VERSION), option_env!("CRAFT_CUSTOM_BUILD")),
            enabled: false,
            check_requested: false,
        }
    }
}

/// A custom build (built with `CRAFT_CUSTOM_BUILD` set to its label) never installs an official
/// release from its own update check, which would drop the custom patches: it reads a
/// version-choice file of its own that keeps this app on the launcher's track, so Help > Check
/// for Updates says updates come from the launcher. An official build (`None`) is unchanged.
pub(crate) fn custom_build_updater(updater: Updater, custom_build: Option<&str>) -> Updater {
    let Some(label) = custom_build else { return updater };
    let id = crate::UPDATE_APP.id;
    let path = std::env::temp_dir().join(format!("craft-custom-build-{id}-versions.json"));
    let body = serde_json::json!({ "apps": { id: { "Pinned": label } } }).to_string();
    if let Err(e) = std::fs::write(&path, body) {
        log::warn!("couldn't write {} ({e}); the update check stays off", path.display());
    }
    // A missing or damaged file would read as "follow stable releases", so a custom build never
    // turns the check at start on either (`enable`).
    updater.with_pins_path(path)
}

pub(crate) fn enable(app: &mut SlideApp) {
    app.updates_rt.enabled = SELF_UPDATE && option_env!("CRAFT_CUSTOM_BUILD").is_none();
}

/// Help > Check for Updates…: runs a check and reports the outcome either way. While
/// [`SELF_UPDATE`] is off it checks nothing and says where new versions are.
pub(crate) fn request_check(app: &mut SlideApp) -> Result<(), String> {
    if !SELF_UPDATE {
        return Err(NO_SELF_UPDATE.into());
    }
    if !matches!(app.updates_rt.updater.status(), Status::Checking) {
        app.updates_rt.check_requested = true;
    }
    Ok(())
}

/// Starts the helper of an update that is ready, so that it installs once the process has exited.
/// Later calls do nothing.
pub(crate) fn start_pending_update(app: &mut SlideApp) {
    app.updates_rt.updater.start_pending_update();
}

pub(crate) fn tick(app: &mut SlideApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    if std::mem::take(&mut rt.check_requested) {
        rt.updater.check_now(ctx);
    } else if rt.enabled {
        rt.updater.check_at_start(ctx);
    }
    rt.updater.tick(ctx);
}

pub(crate) fn show(app: &mut SlideApp, ctx: &egui::Context) {
    // An installation starts, and a ready update asks the app to close, only while nothing is unsaved.
    let clean = !app.session.documents().iter().any(|d| d.is_dirty());
    match app.updates_rt.updater.show_if(ctx, clean) {
        Action::OpenUrl(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
        // The app's close path asks about unsaved work; `on_exit` starts the restart helper.
        Action::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        Action::None => {}
    }
    // The result window reports a requested check, and at the first start after an update what
    // that update came to (installed, or why it failed).
    let rt = &mut app.updates_rt;
    if !matches!(rt.updater.status(), Status::Idle) {
        let response = CheckResultDialog::new(&crate::UPDATE_APP, VERSION).show(ctx, rt.updater.status());
        answer(rt, response);
    }
}

/// Acts on the result window's answer.
fn answer(rt: &mut Runtime, response: CheckResultResponse) {
    match response {
        CheckResultResponse::Close => rt.updater.dismiss_status(),
        CheckResultResponse::CheckAgain => rt.check_requested = true,
        // The next frame's `show_if` asks the window to close once nothing is unsaved.
        CheckResultResponse::RestartToUpdate => rt.updater.restart_to_update(),
        CheckResultResponse::None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_custom_build_leaves_updates_to_its_launcher() {
        use craft_update::pins::{Choice, Pins, VersionTrack};
        let id = crate::UPDATE_APP.id;
        let path = std::env::temp_dir().join(format!("craft-custom-build-{id}-versions.json"));
        let _ = std::fs::remove_file(&path);
        let official = custom_build_updater(Updater::new(&crate::UPDATE_APP, VERSION), None);
        assert!(official.managed().is_none());
        assert!(!path.exists(), "an official build writes no version choice");
        let _ = custom_build_updater(Updater::new(&crate::UPDATE_APP, VERSION), Some("0.18.1-custom"));
        assert_eq!(Pins::load(&path).choice(id), Choice::Managed(VersionTrack::Pinned("0.18.1-custom".into())));
    }

    /// Decision 018: the feed `UPDATE_APP` names is upstream DeckCraft's, so neither the check at
    /// start nor Help > Check for Updates may ask it.
    #[test]
    fn slidecraft_never_asks_deckcraft_releases_for_updates() {
        let mut app = SlideApp::new(deckcraft_engine::Session::new(), crate::Services::default());
        enable(&mut app);
        assert!(!app.updates_rt.enabled, "the check at start stays off");
        assert_eq!(request_check(&mut app), Err(NO_SELF_UPDATE.to_string()));
        assert!(!app.updates_rt.check_requested, "Help > Check for Updates checks nothing");
    }

    #[test]
    fn an_offered_release_opens_the_prompt() {
        let mut app = SlideApp::new(deckcraft_engine::Session::new(), crate::Services::default());
        let ctx = egui::Context::default();
        assert!(!app.updates_rt.updater.prompt_open());
        app.updates_rt.updater.offer(craft_update::Release { tag: "v99.0.0".into(), ..Default::default() });
        ctx.run_ui(egui::RawInput::default(), |ui| show(&mut app, ui.ctx())).textures_delta.clear();
        assert!(app.updates_rt.updater.prompt_open());
    }

    /// An app whose updater keeps its outcome records under `root`, reads no launcher choice and
    /// asks no server, with the check at start turned on.
    fn app_with_records(root: &std::path::Path) -> SlideApp {
        let mut app = SlideApp::new(deckcraft_engine::Session::new(), crate::Services::default());
        app.updates_rt.updater = Updater::new(&crate::UPDATE_APP, VERSION)
            .with_paths(craft_update::Paths::under(root))
            .with_pins_path(root.join("pins.json"))
            .with_source(std::sync::Arc::new(|| Ok(None)));
        app.updates_rt.enabled = true;
        app
    }

    fn records_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("deckcraft-updates-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// The first start after an update reports it; OK dismisses the report.
    #[test]
    fn the_start_after_an_update_reports_it_until_dismissed() {
        let root = records_dir("installed");
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::write(root.join("data").join("self-update-done.txt"), VERSION).unwrap();
        let mut app = app_with_records(&root);
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            tick(&mut app, ui.ctx());
            show(&mut app, ui.ctx());
        })
        .textures_delta
        .clear();
        assert!(matches!(app.updates_rt.updater.status(), Status::Updated(_)), "{:?}", app.updates_rt.updater.status());
        answer(&mut app.updates_rt, CheckResultResponse::Close);
        assert_eq!(app.updates_rt.updater.status(), &Status::Idle);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The first start after a failed update says why; Check Again asks for a new check.
    #[test]
    fn the_start_after_a_failed_update_reports_why_and_offers_a_new_check() {
        let root = records_dir("failed");
        std::fs::create_dir_all(root.join("data").join("logs")).unwrap();
        std::fs::write(root.join("data").join("logs").join("self-update-error.txt"), "the disk is full").unwrap();
        let mut app = app_with_records(&root);
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            tick(&mut app, ui.ctx());
            show(&mut app, ui.ctx());
        })
        .textures_delta
        .clear();
        assert_eq!(app.updates_rt.updater.status(), &Status::InstallFailed("the disk is full".into()));
        answer(&mut app.updates_rt, CheckResultResponse::CheckAgain);
        assert!(app.updates_rt.check_requested);
        let _ = std::fs::remove_dir_all(&root);
    }
}
