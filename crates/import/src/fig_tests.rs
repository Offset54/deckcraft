use deckcraft_model::style::Fill;
use deckcraft_model::{Background, Geom, Shape, ShapeKind};

use crate::fixtures::{FigLayer, fig, sample_fig};
use crate::{ImportError, fig::import};

fn find<'a>(shapes: &'a [Shape], name: &str) -> &'a Shape {
    fn go<'a>(shapes: &'a [Shape], name: &str) -> Option<&'a Shape> {
        shapes.iter().find_map(|s| if s.name == name { Some(s) } else { go(s.children(), name) })
    }
    go(shapes, name).unwrap_or_else(|| panic!("no layer {name}: {:?}", shapes.iter().map(|s| &s.name).collect::<Vec<_>>()))
}

fn solid(s: &Shape) -> Option<deckcraft_model::Rgba> {
    match &s.fill {
        Some(Fill::Solid { color }) => match color.base {
            deckcraft_model::ColorBase::Rgb { rgb } => Some(rgb),
            _ => None,
        },
        _ => None,
    }
}

#[test]
fn frames_become_slides_at_half_size() {
    let im = import(&sample_fig()).unwrap();
    let p = &im.presentation;
    assert_eq!(p.slides.len(), 2);
    assert_eq!((p.slide_size.width, p.slide_size.height), (960.0, 540.0), "1920 × 1080 frames make 16:9 slides at 960 pt");
    assert_eq!(p.props.title, "Phase 6 fixture");
    assert_eq!(p.slides[0].name, "Title card");
    // The frame's fill is the slide background.
    assert!(matches!(p.slides[0].background, Some(Background::Fill { .. })));
    // Positions and sizes halve.
    let band = find(&p.slides[0].shapes, "Band").xfrm.unwrap();
    assert_eq!((band.x, band.y, band.w, band.h), (0.0, 380.0, 960.0, 160.0));
    let dot = find(&p.slides[0].shapes, "Dot");
    assert!(matches!(&dot.geom, Geom::Preset { name, .. } if name == "ellipse"));
    assert_eq!(solid(dot), Some(crate::rgba(0.95, 0.42, 0.33, 1.0)));
}

#[test]
fn text_keeps_its_characters_size_and_alignment() {
    let im = import(&sample_fig()).unwrap();
    let title = find(&im.presentation.slides[0].shapes, "Title");
    let body = title.text.as_ref().unwrap();
    assert_eq!(body.text(), "Imported from a .fig file");
    let run = &body.paragraphs[0].runs[0];
    assert_eq!(run.props.size, Some(60.0), "120 px at half scale");
    let heading = find(&im.presentation.slides[1].shapes, "Heading").text.as_ref().unwrap();
    assert_eq!(heading.paragraphs.len(), 2, "a line break starts a paragraph");
    let label = find(&im.presentation.slides[1].shapes, "Label").text.as_ref().unwrap();
    assert_eq!(label.paragraphs[0].props.align, Some(deckcraft_model::text::Align::Center));
}

#[test]
fn cards_are_groups_with_their_pictures_corners_and_strokes() {
    let im = import(&sample_fig()).unwrap();
    let p = &im.presentation;
    let card = find(&p.slides[1].shapes, "Card A");
    let ShapeKind::Group { children, .. } = &card.kind else { panic!("a frame inside a frame is a group") };
    assert_eq!(children.len(), 3, "its fill, its picture, its label");
    let fill = find(children, "Card A fill");
    assert!(matches!(&fill.geom, Geom::Preset { name, adj } if name == "roundRect" && !adj.is_empty()));
    assert!(fill.line.as_ref().and_then(|l| l.width).is_some_and(|w| (w - 2.0).abs() < 1e-6), "a 4 px stroke is 2 pt");
    let pic = find(children, "Picture");
    let ShapeKind::Picture { fill } = &pic.kind else { panic!("an image fill is a picture") };
    // The three cards share one picture.
    assert_eq!(p.media.len(), 1);
    assert_eq!(p.media[0].id, fill.media);
    assert_eq!(p.media[0].content_type, "image/png");
}

#[test]
fn rotation_gradients_and_hidden_layers() {
    let im = import(&sample_fig()).unwrap();
    let s = &im.presentation.slides[1].shapes;
    let badge = find(s, "Badge");
    assert!((badge.xfrm.unwrap().rot - 20.0).abs() < 1e-3, "{:?}", badge.xfrm);
    assert!(matches!(&badge.geom, Geom::Preset { name, .. } if name == "star5"));
    // A gradient comes in as its first stop, with a warning.
    assert_eq!(solid(find(s, "Fade")), Some(crate::rgba(0.1, 0.55, 0.6, 1.0)));
    assert!(im.warnings.iter().any(|w| w.contains("gradient")), "{:?}", im.warnings);
    assert!(find(s, "Hidden note").hidden);
}

#[test]
fn a_small_frame_keeps_its_size_and_later_frames_fit() {
    let a = FigLayer::new("FRAME", "Small", (0.0, 0.0), (400.0, 300.0)).fill([1.0, 1.0, 1.0, 1.0]);
    let b = FigLayer::new("FRAME", "Tall", (500.0, 0.0), (400.0, 600.0))
        .with(vec![FigLayer::new("RECTANGLE", "Full", (0.0, 0.0), (400.0, 600.0)).fill([0.0, 0.0, 0.0, 1.0])]);
    let loose = FigLayer::new("RECTANGLE", "Loose", (0.0, 900.0), (10.0, 10.0));
    let p = import(&fig("small", &[a, loose, b])).unwrap().presentation;
    assert_eq!((p.slide_size.width, p.slide_size.height), (400.0, 300.0));
    assert_eq!(p.slides.len(), 2, "a loose layer is no slide");
    let full = find(&p.slides[1].shapes, "Full").xfrm.unwrap();
    // 400 × 600 fits a 400 × 300 slide at half size, centred.
    assert!((full.h - 300.0).abs() < 1e-6 && (full.x - 100.0).abs() < 1e-6, "{full:?}");
}

#[test]
fn a_file_without_frames_or_that_is_not_figma_is_refused() {
    let only_loose = fig("loose", &[FigLayer::new("RECTANGLE", "Loose", (0.0, 0.0), (10.0, 10.0))]);
    assert!(matches!(import(&only_loose), Err(ImportError::Empty(..))));
    assert!(matches!(import(b"not a fig"), Err(ImportError::NotOurs(_))));
    assert!(import(b"fig-kiwi\x14\0\0\0garbage").is_err());
}

#[test]
fn hostile_bytes_never_panic() {
    let good = sample_fig();
    // Every truncation point near the structures, and byte flips across the file.
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for i in 0..400 {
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
fn deep_nesting_is_bounded() {
    let mut l = FigLayer::new("RECTANGLE", "Leaf", (1.0, 1.0), (10.0, 10.0)).fill([0.0, 0.0, 0.0, 1.0]);
    for i in 0..60 {
        l = FigLayer::new("GROUP", &format!("G{i}"), (1.0, 1.0), (100.0, 100.0)).with(vec![l]);
    }
    let frame = FigLayer::new("FRAME", "Deep", (0.0, 0.0), (800.0, 600.0)).with(vec![l]);
    let im = import(&fig("deep", &[frame])).unwrap();
    assert!(im.warnings.iter().any(|w| w.contains("nested deeper")), "{:?}", im.warnings);
}
