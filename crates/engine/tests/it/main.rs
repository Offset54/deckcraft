// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md).
mod chart_native;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod contact_sheet;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod golden;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod image_hook;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod import_design;
mod insert_metafile;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod native_archive;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod pptx_roundtrip;
mod show_clicks;
