# Attribution

Every asset DeckCraft includes, bundles, embeds at build time or shows in its documentation, with
its author, source and licence. The policy is in [AGENTS.md](AGENTS.md) §1. `cargo xtask assets`
fails if a file under `assets/`, `docs/images/` or `docs/brand/` is missing from this table.

DeckCraft contains **no Microsoft, Adobe, Avid or Autodesk iconography, images, fonts, themes,
templates or other assets**. Its themes, colour schemes, layouts, preset-shape geometry, sample
deck and UI icons are original work of the DeckCraft contributors (drawn or generated in code).
Icons placed from Insert › Icons are Lucide paths (ISC; Feather-derived icons MIT), not Microsoft
artwork. The ribbon and menu icons stay original drawings.

## In this repository

| Asset | Author | Source | Licence | Used for |
|---|---|---|---|---|
| `docs/brand/LICENSE-brand.txt` | ArtCraft Team | ArtCraft brand kit | — (licence text) | Terms for the ArtCraft marks |
| `assets/app-icon/deckcraft-1024.png`, `assets/app-icon/hicolor/*/apps/ai.storyteller.deckcraft.png` | DeckCraft contributors | rendered by DeckCraft from `assets/app-icon/icon-source.deckcraft` (shapes only) | MIT OR Apache-2.0 | Placeholder app icon (presentation board) until the mascot icon is drawn |
| `assets/app-icon/deckcraft-mark.svg` | DeckCraft contributors | Original drawing of the app icon’s card and play triangle | MIT OR Apache-2.0 | About and the Backstage mark |
| `assets/app-icon/slidecraft-mark.svg`, `assets/app-icon/slidecraft-1024.png`, `assets/app-icon/slidecraft.ico`, `assets/app-icon/slidecraft.icns`, `assets/app-icon/hicolor/*/apps/io.github.offset54.slidecraft.png`, `assets/app-icon/hicolor/scalable/apps/io.github.offset54.slidecraft.svg` | SlideCraft contributors | Original drawing (2026-12-09): two stacked slides with a title bar and a small rising chart on an indigo tile; takes nothing from the DeckCraft or ArtCraft marks. Sizes rendered from the SVG by `packaging/slidecraft-icons.sh` (rsvg-convert, `cargo xtask ico`) | MIT OR Apache-2.0 | **Provisional** SlideCraft mark: About and Backstage now, and the top of `README.md` and `docs/user-guide.md`, each captioned as provisional; the app icons once the installer identity patch is applied (owner decision pending) |
| `packaging/macos/dmg/background.svg` | @XusBadia | DeckCraft macOS DMG window background, original work for this repository (2026-10-08), derived from the DeckCraft app icon `assets/app-icon/deckcraft-1024.png` (referenced via `<image>`, not copied); text is outlined Inter / JetBrains Mono glyph paths | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | Finder window of the macOS DMG; `packaging/macos/dmg/generate.py` renders it to `background.tiff` |
| `packaging/macos/dmg/background.tiff` | @XusBadia | Rendered from `packaging/macos/dmg/background.svg` by `packaging/macos/dmg/generate.py` | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | 1x + 2x HiDPI TIFF for the macOS DMG window; includes the app icon (see its row) and LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `assets/app-icon/deckcraft.icns`, `assets/app-icon/deckcraft.ico` | DeckCraft contributors | generated from the PNGs above by `packaging/icons.sh` (sips/iconutil, `cargo xtask ico`) | MIT OR Apache-2.0 | macOS and Windows app icons |
| `assets/app-icon/deckcraft-nightly*` (`deckcraft-nightly.png`, `deckcraft-nightly-1024.png`, `deckcraft-nightly.ico`, `deckcraft-nightly.icns`) | @skylartaylor | derivative of `assets/app-icon/deckcraft-1024.png` and `assets/app-icon/icon-source.deckcraft`, recoloured in code (background `#f26b1d` → `#a6420c`; foreground, padding and accent bars unchanged; native-size frames area-averaged from the 1024 master); recorded in `assets/app-icon/nightly-provenance.json` | MIT OR Apache-2.0 | DeckCraft Nightly app icon: window/desktop icon, macOS `CFBundleIconFile`, Windows resources and `.ico` |
| `assets/app-icon/nightly-provenance.json` | @skylartaylor | written alongside the nightly icons above; names their inputs, the recolour method and every output SHA-256 | MIT OR Apache-2.0 | Provenance of the DeckCraft Nightly icons |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.deckcraft.svg` | DeckCraft contributors | the shapes of `assets/app-icon/icon-source.deckcraft` written out as SVG (same coordinates, colours and corner radii) | MIT OR Apache-2.0 | Scalable app icon for Linux desktops (hicolor theme) |
| `assets/app-icon/icon-source.deckcraft` | DeckCraft contributors | made with `deckcraft-cli run` (see git history) | MIT OR Apache-2.0 | Source of the placeholder icon |
| `docs/images/editor.png`, `docs/images/shape-format.png`, `docs/images/format-pane.png`, `docs/images/slide-sorter.png`, `docs/images/dark-mode.png`, `docs/images/sample-deck.png` | DeckCraft contributors | Screenshots of DeckCraft and slides rendered by `deckcraft-cli` from the built-in sample deck (original content; Inter font, OFL-1.1) | MIT OR Apache-2.0 | README screenshots |
| `crates/media/tests/fixtures/tone*` (`tone.mp3`, `.m4a`, `.aac`, `.ogg`, `.opus`, `.flac`, `.wma`, `tone-alac.m4a`) | DeckCraft contributors | synthesised 0.5 s 440 Hz sine, encoded by `crates/media/tests/fixtures/make.sh` (ffmpeg as the encoder only) | CC0-1.0 | Audio decoding tests |
| `crates/media/tests/fixtures/clip-*` (`clip-h264.mp4`, `clip-h264.mov`, `clip-hevc.mp4`, `clip-vp8.webm`, `clip-vp9.webm`, `clip-av1.mkv`) | DeckCraft contributors | 6 frames of a colour gradient generated by `make.sh` (python3), encoded by ffmpeg (x264 / x265 / libvpx / libvpx-vp9 / SVT-AV1 as encoders only) | CC0-1.0 | Video decoding tests |
| `crates/media/tests/fixtures/damaged/*` (`ebml-header.mkv`, `ebml-position.webm`, `demux-loop.mp4`, `demux-loop.m4a`) | DeckCraft contributors | the `clip-*` and `tone*` fixtures above with bytes changed by a mutation fuzzer | CC0-1.0 | Damaged media must not panic or hang |
| `crates/media/tests/fixtures/damaged/*` (`stsc-count.m4a`, `stsz-size.m4a`) | DeckCraft contributors | `tone.m4a` above with bytes changed by a mutation fuzzer | CC0-1.0 | Damaged MP4 sample tables must not abort |
| `crates/media/tests/fixtures/make.sh` | DeckCraft contributors | this repository | MIT OR Apache-2.0 | Regenerates the media fixtures |
| `crates/render/tests/fixtures/colr-squares.ttf` | DeckCraft contributors | two squares as a COLRv0/CPAL test font, built by `make_colr_font.py` (fontTools as the builder only) | CC0-1.0 | Colour glyph rendering tests |
| `crates/fonts/tests/fixtures/legacy-semibold.ttf` | DeckCraft contributors | a one-glyph Semibold face named like Segoe UI Semibold (its Windows family differs from the typographic one), built by `make_legacy_font.py` (fontTools as the builder only) | CC0-1.0 | Font lookup by Windows family name tests |
| `crates/fonts/tests/fixtures/legacy-regular.ttf` | DeckCraft contributors | the same family's one-glyph Regular face, built by `make_legacy_font.py` (fontTools as the builder only) | CC0-1.0 | Font lookup by Windows family name tests |
| `crates/ppt/tests/fixtures/old-talk.pps` | DeckCraft contributors | a one-slide PowerPoint 97–2003 show built from records by `crates/ppt/src/tests.rs` (`the_pps_fixture_is_a_built_presentation`, with `DECKCRAFT_WRITE_PPT_FIXTURE=1`); no PowerPoint involved | CC0-1.0 | A legacy `.pps` from the system starts the show (`crates/ui-egui/src/opening.rs`) |
| `crates/render/tests/fixtures/make_colr_font.py` | DeckCraft contributors | this repository | MIT OR Apache-2.0 | Regenerates the COLR test font |
| `crates/format/tests/golden/deck.deckcraft` | DeckCraft contributors | a synthetic deck (placeholder bytes, no images or text from elsewhere) written by `crates/format/src/golden_tests.rs` with `DECKCRAFT_BLESS_GOLDEN=1` | CC0-1.0 | Native format golden bytes |
| `samples/phase-1.deckcraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase1_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`); its one picture is a 96 × 64 gradient drawn by that test's author for it; fonts Inter (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 1 sample deck: golden-image and `.pptx` round-trip tests |
| `samples/golden/builtin/slide-*.png` | DeckCraft contributors | renders of the built-in sample deck (`crates/engine/src/sample.rs`) by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Inter (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `samples/golden/phase-1/slide-*.png` | DeckCraft contributors | renders of `samples/phase-1.deckcraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Inter (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `docs/images/phase-1-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-1/slide-*.png` (the eight golden pictures scaled to half size on one sheet) | CC0-1.0 | Phase 1 report |
| `samples/phase-2.deckcraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase2_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`); text written for it; fonts Inter (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 2 sample deck: golden-image and `.pptx` round-trip tests |
| `samples/golden/phase-2/slide-*.png` | DeckCraft contributors | renders of `samples/phase-2.deckcraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Inter (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `docs/images/phase-2-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-2/slide-*.png` (the seven golden pictures at half size) | CC0-1.0 | Phase 2 report |
| `docs/images/phase-2-themes.png` | DeckCraft contributors | slides 3 and 7 of `samples/phase-2.deckcraft` rendered by `deckcraft-cli` in each built-in theme (`design.theme`), at half size; theme fonts from craft-fonts (OFL-1.1) | CC0-1.0 | Phase 2 report: styles follow the theme |
| `samples/phase-3.deckcraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase3_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`); text written for it; fonts Inter (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 3 sample deck: golden-image and `.pptx` round-trip tests |
| `samples/golden/phase-3/slide-*.png` | DeckCraft contributors | renders of `samples/phase-3.deckcraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Inter (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `docs/images/phase-3-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-3/slide-*.png` (the six golden pictures at half size) | CC0-1.0 | Phase 3 report |
| `samples/phase-4.deckcraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase4_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`); text and colours written for it; the Harbor theme and the layout library are this repository's own; fonts Merriweather and Open Sans (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 4 sample deck: golden-image and `.pptx` round-trip tests |
| `samples/golden/phase-4/slide-*.png` | DeckCraft contributors | renders of `samples/phase-4.deckcraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Merriweather and Open Sans (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `docs/images/phase-4-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-4/slide-*.png` (the eight golden pictures at half size) | CC0-1.0 | Phase 4 report |
| `docs/images/phase-4-contact-sheet.png` | DeckCraft contributors | renders by `crates/engine/tests/it/contact_sheet.rs` (`SLIDECRAFT_CONTACT_SHEET`) of the 34 library layouts in the 8 built-in themes, Light and Dark, at 0.12×; the library's text, colours and image stand-ins (gradients) are this repository's own; fonts from craft-fonts (OFL-1.1) | CC0-1.0 | Phase 4 report: the brief's design check |
| `samples/phase-5.deckcraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase5_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`); text and colours written for it; the Harbor theme is this repository's own; fonts Merriweather and Open Sans (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 5 sample deck: golden-image and `.pptx` round-trip tests |
| `samples/golden/phase-5/slide-*.png` | DeckCraft contributors | renders of `samples/phase-5.deckcraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Merriweather and Open Sans (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `samples/golden/phase-5-transitions/slide-*-mid.png` | DeckCraft contributors | Smart Animate frames halfway into slides of `samples/phase-5.deckcraft`, by `crates/engine/tests/it/golden.rs`; text in Merriweather and Open Sans (OFL-1.1) | CC0-1.0 | Golden pictures of Smart Animate frames |
| `docs/images/phase-5-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-5/slide-*.png` (the eight golden pictures at half size) | CC0-1.0 | Phase 5 report |
| `docs/images/phase-5-smart-animate.png` | DeckCraft contributors | `deckcraft-cli render-transition` frames (t = 0.25, 0.5, 0.75) of the two Smart Animate transitions of `samples/phase-5.deckcraft`, between their slides' golden pictures | CC0-1.0 | Phase 5 report |
| `samples/phase-6.slidecraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase6_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`): a `.fig` file and an IDML package built in code by `crates/import/src/fixtures.rs` (no Figma- or InDesign-made file), imported, plus a closing slide; text, colours and the 4 × 4 checker picture written for it; font Inter (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 6 sample deck (the SlideCraft archive): golden-image, archive and `.pptx` round-trip tests |
| `samples/golden/phase-6/slide-*.png` | DeckCraft contributors | renders of `samples/phase-6.slidecraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Inter (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `samples/golden/phase-6-transitions/slide-*-mid.png` | DeckCraft contributors | the Smart Animate frame halfway into slide 4 of `samples/phase-6.slidecraft`, by `crates/engine/tests/it/golden.rs`; text in Inter (OFL-1.1) | CC0-1.0 | Golden picture of a Smart Animate frame |
| `docs/images/phase-6-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-6/slide-*.png` (the four golden pictures at half size) | CC0-1.0 | Phase 6 report |
| `samples/phase-7.slidecraft` | DeckCraft contributors | written by `crates/mcp/tests/it/phase7_sample.rs` through MCP tool calls (`DECKCRAFT_BLESS_GOLDEN=1`): a Markdown outline written for it, made into a deck by `make_deck` on the layout library and the Harbor theme (this repository's own); its pictures are gradients drawn by a stub program in that test; the stamp is from `plugins/examples/stamp`; fonts Merriweather and Open Sans (OFL-1.1, from craft-fonts, not embedded in the file) | CC0-1.0 | Phase 7 sample deck: golden-image, archive and `.pptx` round-trip tests |
| `samples/golden/phase-7/slide-*.png` | DeckCraft contributors | renders of `samples/phase-7.slidecraft` by `crates/engine/tests/it/golden.rs` (`DECKCRAFT_BLESS_GOLDEN=1`); text in Merriweather and Open Sans (OFL-1.1) | CC0-1.0 | Golden pictures the renderer is compared with |
| `docs/images/phase-7-sample.png` | DeckCraft contributors | contact sheet of `samples/golden/phase-7/slide-*.png` (the eight golden pictures at half size) | CC0-1.0 | Phase 7 report |
| `docs/images/phase-7-comments.png` | DeckCraft contributors | a render of SlideCraft's window by `crates/ui-egui/src/comment_pins_tests.rs` (`SLIDECRAFT_UI_SHOTS`): comment pins on the canvas and the Comments pane; this repository's UI, Lucide-derived icons (ISC), fonts from craft-fonts (OFL-1.1) | CC0-1.0 | Phase 7 report |
| `docs/images/phase-7-plugins.png` | DeckCraft contributors | a render of SlideCraft's window by `crates/ui-egui/src/plugins_menu_tests.rs` (`SLIDECRAFT_UI_SHOTS`): Insert ▸ Plugins with the sample plugin; this repository's UI, Lucide-derived icons (ISC), fonts from craft-fonts (OFL-1.1) | CC0-1.0 | Phase 7 report |
| Lucide icon paths in `crates/engine/src/icon_data.rs` (Insert › Icons) | Lucide Contributors; Feather icons by Cole Bemis | https://github.com/lucide-icons/lucide/tree/440a1e1dfb1e712505308da46bead3c28b1f1398/icons (release 1.56.0, 2026-10-13) | ISC; MIT for the Feather-derived icons named in that commit's LICENSE | Stroke icons inserted as shapes |

## Bundled through dependencies

| Asset | Author | Source | Licence | Used for |
|---|---|---|---|---|
| Ubuntu Light (`Ubuntu-Light.ttf`, via the `epaint_default_fonts` crate 0.37) | Dalton Maag Ltd for Canonical | https://crates.io/crates/epaint_default_fonts | Ubuntu Font Licence 1.0 | Last-resort text face when no other font is available; UI fallback |
| US English hyphenation dictionary (`crates/text/assets/hyphen/en-us.dic` in craft-libs, via the `craft-text` crate) | Grady Ward (Moby Hyphenator II), converted by DesignCraft | [Project Gutenberg eBook #3204](https://www.gutenberg.org/ebooks/3204); [craft-libs 63196e6](https://github.com/storytold/craft-libs/tree/63196e66f3033a6623eb629af95a104d26986725/crates/text/assets/hyphen) | Public domain | Hyphenation points for the paragraph composer (`format.typography`) |
| US English hyphenation patterns (`crates/text/assets/hyphen/en-us.pat` in craft-libs, via the `craft-text` crate) | DesignCraft contributors, trained from the Moby Hyphenator II list | [craft-libs 63196e6](https://github.com/storytold/craft-libs/tree/63196e66f3033a6623eb629af95a104d26986725/crates/text/assets/hyphen) | CC0-1.0 | Hyphenation of words the dictionary lacks |
| Hack Regular, Noto Emoji (via `epaint_default_fonts` / egui) | Source Foundry; Google | https://crates.io/crates/epaint_default_fonts | MIT / Bitstream-Vera, OFL-1.1 | egui UI fallback glyphs |
| `epaint_default_fonts::EGUI_ICONS`, `epaint_default_fonts::EMOJI_ICON` (dependency font inputs) | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [emoji-icon-font](https://github.com/jslegers/emoji-icon-font) | MIT (Copyright (c) 2014 John Slegers; full upstream text in `NOTICE`) | egui-icons.ttf is the five-glyph subset, included by default_fonts independently of monochrome_emoji_fonts; emoji-icon-font.ttf is the full monochrome fallback. Dependency assets unmodified here; no font file copied into this repository. |

## Embedded at build time from craft-fonts (`CRAFT_FONTS_DIR`)

Release builds (and local builds with a craft-fonts checkout) embed the fonts listed in
[craft-fonts](https://github.com/storytold/craft-fonts) `fonts/latin-manifest.txt` and
`fonts/manifest.txt` (per-file authors, sources, SHA-256 and licences in its
[ATTRIBUTION.md](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md)), except the
families excluded by `crates/fonts/build.rs`:

| Families | Licence | Notes |
|---|---|---|
| Inter | OFL-1.1 | Default theme font |
| Carlito, Caladea | OFL-1.1 | Metric-compatible stand-ins for documents that ask for Calibri / Cambria |
| Liberation Sans, Serif, Mono | OFL-1.1 | Metric-compatible stand-ins for Arial, Times New Roman, Courier New |
| Montserrat, Lato, Open Sans, Roboto, Merriweather, Playfair Display, Poppins, Nunito Sans | OFL-1.1 | Theme fonts |
| BIZ UDPGothic, BIZ UDMincho, Shippori Mincho | OFL-1.1 | Japanese text |
| Noto Sans Arabic, Noto Sans Hebrew | OFL-1.1 | Arabic and Hebrew text |
| Noto Sans Thai, Noto Sans Georgian | OFL-1.1 | Thai and Georgian text |
| NanumGothic | OFL-1.1 | Korean text and interface fallback |
| Noto Sans Symbols, Noto Sans Symbols 2 | OFL-1.1 | Interface symbol fallback |

Web (wasm32) builds embed only Inter Regular/Bold (and a Variable face where the Latin manifest
provides one) and BIZ UDPGothic Regular.

## Embedded at build time from craft-i18n (`CRAFT_I18N_DIR`)

Builds with a craft-i18n checkout (at the commit in `craft-i18n.rev`) embed its interface
catalogs for the languages DeckCraft offers (`locales/<locale>/common.tsv` and `deckcraft.tsv`).
They are text, not files in this repository; without the checkout the interface is English only.

| Asset | Author | Source | Licence | Use |
|---|---|---|---|---|
| craft-i18n interface catalogs | craft-i18n translators, credited in its [ATTRIBUTION.md](https://github.com/storytold/craft-i18n/blob/main/ATTRIBUTION.md) | https://github.com/storytold/craft-i18n at `craft-i18n.rev` | MIT OR Apache-2.0 | Interface languages other than English (German first); clean-room translations from the English interface labels |

## PDF writer colour profiles

`craft-pdf` is used with only its `write` feature and default features disabled. Krilla
0.8.2 embeds the following profiles; these were already reachable through the direct Krilla
exporter. No interpreter fallback fonts or CMaps are enabled, and no profile or font binary
is copied into this repository. The licence text is in `licenses/pdf-writer/LICENSE-ICC.txt`.

| Asset | Author | Source | Licence | SHA-256 | Used for |
|---|---|---|---|---|---|
| `krilla 0.8.2 / icc/sGrey-v2-magic.icc` | Clinton Ingram (Compact ICC Profiles) | https://github.com/LaurenzV/krilla/blob/3ffdf0588cf98050aad6edba51ca70162e1fb5b5/crates/krilla/icc/sGrey-v2-magic.icc | CC0-1.0 | `4110169287e5f1b5149ca9f1da1814d32943905bba8030e849d1a3b729a19481` | PDF export colour profiles |
| `krilla 0.8.2 / icc/sGrey-v4.icc` | Clinton Ingram (Compact ICC Profiles) | https://github.com/LaurenzV/krilla/blob/3ffdf0588cf98050aad6edba51ca70162e1fb5b5/crates/krilla/icc/sGrey-v4.icc | CC0-1.0 | `00c0f94e09127520a17dc0e1d9264b5702081d96dbdb1549ee88e3631ce42a9d` | PDF export colour profiles |
| `krilla 0.8.2 / icc/sRGB-v2-magic.icc` | Clinton Ingram (Compact ICC Profiles) | https://github.com/LaurenzV/krilla/blob/3ffdf0588cf98050aad6edba51ca70162e1fb5b5/crates/krilla/icc/sRGB-v2-magic.icc | CC0-1.0 | `af4efe28f6d311799865f325ba39184a2e978b113ca74124d60af7de22b105f4` | PDF export colour profiles |
| `krilla 0.8.2 / icc/sRGB-v4.icc` | Clinton Ingram (Compact ICC Profiles) | https://github.com/LaurenzV/krilla/blob/3ffdf0588cf98050aad6edba51ca70162e1fb5b5/crates/krilla/icc/sRGB-v4.icc | CC0-1.0 | `c56e1685d888f5edb92fe07f2750f387f8fe8e91b32ff8fb0b56bfbbb9458353` | PDF export colour profiles |

PDF/X-4 export (Phase 6) also embeds this CMYK profile from `craft-cms`, used as the output
intent. It is generated by craft-cms from published colorimetric definitions and fitted to Fogra's
FOGRA39 characterisation data, and craft-cms dedicates it to the public domain (its
`src/builtin.rs` and README). Nothing is copied into this repository.

| Asset | Author | Source | Licence | SHA-256 | Used for |
|---|---|---|---|---|---|
| `craft-cms 0.1.0 / profiles/craft-coated-fogra39.icc` | craft-libs contributors (craft-cms) | https://github.com/storytold/craft-libs/blob/63196e66f3033a6623eb629af95a104d26986725/crates/cms/profiles/craft-coated-fogra39.icc | CC0-1.0 | `be2d6bdad6e0508f3a486659893748eebc7063933e53dbb917da8cfa8028f20e` | PDF/X-4 output intent (Coated FOGRA39) |

### Optional native Chinese fallback

Native builds also read craft-fonts' `fonts/simplified-chinese-manifest.txt` when present.
This opt-in does not enter the wasm font allowlist. Font bytes and the full licence remain
in craft-fonts, including the LXGW Reserved Font Names and original Klee notice.

| Family | Author | Source | Licence | Use |
|---|---|---|---|---|
| LXGW WenKai Lite Regular 1.530 | LXGW; original Klee Project Authors / Fontworks | https://github.com/lxgw/LxgwWenKai-Lite/tree/b712c83d98acf977bacfb7fb010207802808bda9 | OFL-1.1, unmodified upstream font | Native Chinese glyph fallback after existing UI faces; font SHA256 `f799a538a3355877e597a0ae04050e897932c9ae7689eb9227c2953c5dd549ea`, OFL SHA256 `0333a85fe077b6849f8e417acc44e8bd879442ceb681e271acf93e2d57fd4e2e` |
