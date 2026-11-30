use deckcraft_model::style::Fill;
use deckcraft_model::{Geom, Shape, ShapeKind};

use crate::fixtures::sample_idml;
use crate::{ImportError, idml::import};

fn find<'a>(shapes: &'a [Shape], name: &str) -> &'a Shape {
    shapes.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no item {name}: {:?}", shapes.iter().map(|s| &s.name).collect::<Vec<_>>()))
}

fn rgb(s: &Shape) -> Option<deckcraft_model::Rgba> {
    match &s.fill {
        Some(Fill::Solid { color }) => match color.base {
            deckcraft_model::ColorBase::Rgb { rgb } => Some(rgb),
            _ => None,
        },
        _ => None,
    }
}

#[test]
fn pages_become_slides_of_the_page_size() {
    let im = import(&sample_idml()).unwrap();
    let p = &im.presentation;
    assert_eq!(p.slides.len(), 2);
    assert_eq!((p.slide_size.width, p.slide_size.height), (612.0, 792.0));
    assert_eq!(p.props.title, "Phase 6 fixture");
    let band = find(&p.slides[0].shapes, "Band");
    let x = band.xfrm.unwrap();
    assert_eq!((x.x, x.y, x.w, x.h), (0.0, 0.0, 612.0, 260.0), "spread coordinates become page coordinates");
    assert_eq!(rgb(band), Some(deckcraft_model::Rgba::rgb(26, 140, 153)));
}

#[test]
fn pasteboard_items_are_left_out() {
    let im = import(&sample_idml()).unwrap();
    assert!(im.presentation.slides.iter().all(|s| s.shapes.iter().all(|sh| sh.name != "Pasteboard note")));
}

#[test]
fn stories_fill_their_frames() {
    let im = import(&sample_idml()).unwrap();
    let head = find(&im.presentation.slides[0].shapes, "Headline").text.as_ref().unwrap();
    assert_eq!(head.text(), "Pages become slides");
    let run = &head.paragraphs[0].runs[0].props;
    assert_eq!((run.size, run.bold), (Some(36.0), Some(true)));
    assert_eq!(head.paragraphs[0].props.align, Some(deckcraft_model::text::Align::Center));
    let body = find(&im.presentation.slides[1].shapes, "Body").text.as_ref().unwrap();
    assert_eq!(body.paragraphs.len(), 2);
    assert_eq!(body.paragraphs[1].props.align, Some(deckcraft_model::text::Align::Right));
    assert_eq!(body.paragraphs[1].runs[0].props.italic, Some(true));
}

#[test]
fn shapes_paths_tints_cmyk_and_pictures() {
    let im = import(&sample_idml()).unwrap();
    let p = &im.presentation;
    let wave = find(&p.slides[0].shapes, "Wave");
    let Geom::Custom { paths } = &wave.geom else { panic!("a polygon is custom geometry") };
    assert!(paths[0].d.contains(" C "), "its Bézier handles are kept: {}", paths[0].d);
    // Coral is CMYK 0 60 70 0 at an 80 % tint.
    let c = rgb(wave).unwrap();
    assert_eq!((c.r, c.g, c.b), (255, 133, 113));
    let sun = find(&p.slides[1].shapes, "Sun");
    assert!(matches!(&sun.geom, Geom::Preset { name, .. } if name == "ellipse"));
    let rule = find(&p.slides[1].shapes, "Rule");
    assert!(rule.line.as_ref().and_then(|l| l.width) == Some(4.0));
    let photo = p.slides[1].shapes.iter().find(|s| s.name == "Photo" && matches!(s.kind, ShapeKind::Picture { .. }));
    assert!(photo.is_some(), "the embedded picture");
    assert_eq!(p.media.len(), 1);
}

#[test]
fn not_idml_and_damaged_packages_are_refused_without_panicking() {
    assert!(matches!(import(b"PK\x03\x04nothing"), Err(ImportError::NotOurs(_))));
    let good = sample_idml();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for i in 0..300 {
        let mut b = good.clone();
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let at = (seed as usize) % b.len();
        if i % 2 == 0 {
            b.truncate(at);
        } else {
            b[at] ^= (seed >> 32) as u8 | 1;
        }
        let _ = import(&b);
    }
}

#[test]
fn a_wide_page_makes_a_16_9_slide() {
    let p = import(&crate::fixtures::wide_idml()).unwrap().presentation;
    assert_eq!((p.slide_size.width, p.slide_size.height, p.slides.len()), (960.0, 540.0, 1));
    // A 20 % tint of teal.
    let band = rgb(find(&p.slides[0].shapes, "Band")).unwrap();
    assert_eq!((band.r, band.g, band.b), (209, 232, 235));
}

#[test]
fn either_format_is_recognised() {
    assert_eq!(crate::sniff(&sample_idml()), Some(crate::Format::Idml));
    assert_eq!(crate::sniff(&crate::fixtures::sample_fig()), Some(crate::Format::Fig));
    assert_eq!(crate::sniff(b"%PDF-1.7"), None);
    assert_eq!(crate::import(&sample_idml()).unwrap().presentation.slides.len(), 2);
}

/// `SLIDECRAFT_IMPORT_FIXTURES=<dir>` writes the fixtures there, to render or inspect by hand.
#[test]
fn write_the_fixtures_when_asked() {
    if let Ok(dir) = std::env::var("SLIDECRAFT_IMPORT_FIXTURES") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("fixture.fig"), crate::fixtures::sample_fig()).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("fixture.idml"), sample_idml()).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("wide.idml"), crate::fixtures::wide_idml()).unwrap();
    }
}

/// Import time of 100 frames and 100 pages (`cargo test --release -p deckcraft-import
/// import_timing -- --ignored --nocapture`); the Phase 6 report records it against its budget.
#[test]
#[ignore]
fn import_timing() {
    fn median(mut f: impl FnMut()) -> f64 {
        let mut v: Vec<f64> = (0..9)
            .map(|_| {
                let t = std::time::Instant::now();
                f();
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        v.sort_by(f64::total_cmp);
        v[4]
    }
    let fig = crate::fixtures::fig_frames(100);
    let idml = crate::fixtures::idml_pages(100);
    assert_eq!(crate::fig::import(&fig).unwrap().presentation.slides.len(), 100);
    assert_eq!(import(&idml).unwrap().presentation.slides.len(), 100);
    println!("fig: {} KiB, 100 frames: {:.1} ms", fig.len() / 1024, median(|| drop(crate::fig::import(&fig).unwrap())));
    println!("idml: {} KiB, 100 pages: {:.1} ms", idml.len() / 1024, median(|| drop(import(&idml).unwrap())));
}
