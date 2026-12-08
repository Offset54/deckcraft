use craft::ui::dialog::{DialogHost, DialogId};
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLayout, AboutLink, AboutTab, HostedAbout};
use deckcraft_engine::links;
use serde_json::Value;

use crate::SlideApp;

/// Product information shared by every opening of About.
fn about_info() -> AboutInfo {
    // A published modified version must not present itself as an ArtCraft product
    // (docs/brand/LICENSE-brand.txt, "Forks and modified versions"): SlideCraft always says what it
    // is based on, and a custom build says so as well.
    let mut description = format!(
        "{}\n{}\n{}",
        tl!("Presentations and slide shows, rebuilt from scratch in pure Rust."),
        tl!("An open-source, clean-room project. Not affiliated with Microsoft."),
        deckcraft_model::brand::BASED_ON
    );
    if let Some(notice) = custom_build_notice(option_env!("CRAFT_CUSTOM_BUILD")) {
        description.push('\n');
        description.push_str(notice);
    }
    AboutInfo::new(crate::flavor::app_name(), description, build_version())
        .mark(AboutImage::svg(crate::flavor::app_name(), include_bytes!("../../../../assets/app-icon/deckcraft-mark.svg")))
        .community(AboutLink::new(tl!("Report a problem"), links::ISSUES))
        .links([AboutLink::new("Source on GitHub", links::GITHUB), AboutLink::new("DeckCraft, the app it is based on", links::UPSTREAM)])
        .built_with(deckcraft_model::brand::UPSTREAM_COPYRIGHT)
}

/// What the About window says in a custom build (built with `CRAFT_CUSTOM_BUILD` set to its
/// label): that it is unofficial and whose app it is based on. An official build (`None`, or an
/// empty label) says nothing. The brand licence requires this of a published modified version;
/// removing it makes a patched build read as an ArtCraft release.
pub(crate) fn custom_build_notice(custom_build: Option<&str>) -> Option<&'static str> {
    custom_build.is_some_and(|v| !v.is_empty()).then_some("Unofficial build with custom patches.")
}

/// "Version X.Y.Z", with the build of [`build_version`].
pub fn version_line() -> String {
    format!("Version {}", build_version())
}

/// "X.Y.Z" plus, for release builds, the short commit and build date. The version comes from
/// `[workspace.package] version` (the single source of truth, `cargo xtask version`); the release
/// workflow sets `DECKCRAFT_BUILD_SHA` / `DECKCRAFT_BUILD_DATE` at build time.
fn build_version() -> String {
    let mut s = crate::flavor::version().to_string();
    let sha = option_env!("DECKCRAFT_BUILD_SHA").map(|s| s.get(..9).unwrap_or(s)).filter(|s| !s.is_empty());
    let date = option_env!("DECKCRAFT_BUILD_DATE").filter(|s| !s.is_empty());
    match (sha, date) {
        (Some(sha), Some(date)) => s.push_str(&format!(" ({sha}, {date})")),
        (Some(x), None) | (None, Some(x)) => s.push_str(&format!(" ({x})")),
        (None, None) => {}
    }
    s
}

/// Opens the product information or the requested credits tab.
pub(crate) fn open(_app: &mut SlideApp, _ctx: &egui::Context, host: &mut DialogHost, params: &Value) -> Result<Option<DialogId>, String> {
    let tab = match params.get("tab").and_then(Value::as_str) {
        Some("contributors") => AboutTab::Contributors,
        Some("models") => AboutTab::Models,
        _ => AboutTab::About,
    };
    Ok(Some(host.open(HostedAbout::new(about_info(), super::credits::credits()).layout(AboutLayout::Column).tab(tab))))
}

/// Opens each activated product or contributor link once, including across passes of a frame.
pub(crate) fn pump(app: &mut SlideApp, _ctx: &egui::Context, host: &mut DialogHost) {
    if let Some(url) = host.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) {
        app.open_url(&url);
    }
}

#[cfg(test)]
mod patch_tests {
    use super::custom_build_notice;

    #[test]
    fn a_custom_build_says_it_is_unofficial_and_an_official_one_says_nothing() {
        assert_eq!(custom_build_notice(None), None);
        assert_eq!(custom_build_notice(Some("")), None, "an empty label is an official build");
        let notice = custom_build_notice(Some("0.18.2-custom.3")).unwrap_or_default();
        assert!(notice.starts_with("Unofficial build"), "{notice}");
    }
}
