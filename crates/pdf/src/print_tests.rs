//! PDF/X-4 and PDF/A-2b exports. What a validator checks of each standard that this exporter is
//! responsible for, read back with a parser (development-only, as `xtask pdf-deps` requires).
//! veraPDF's PDF/A-2b run is in the Phase 6 report.
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use deckcraft_model::text::TextBody;

use super::print::{Standard, make_pdfx4};
use super::{PageLayout, PdfOptions, Presentation, export};

fn deck(n: usize) -> Presentation {
    let mut p = deckcraft_model::defaults::new_presentation(None);
    let layout = p.slides[0].layout;
    while p.slides.len() < n {
        let s = deckcraft_model::defaults::new_slide(&mut p, layout).expect("slide");
        p.slides.push(Arc::new(s));
    }
    for (i, s) in p.slides.iter_mut().enumerate() {
        let s = Arc::make_mut(s);
        if let Some(sh) = s.shapes.first_mut() {
            sh.text = Some(TextBody::from_text(&format!("Slide title {i}")));
        }
        s.notes = TextBody::from_text("Notes.");
    }
    p
}

fn with(standard: Standard) -> PdfOptions {
    PdfOptions { dpi: 48.0, standard, created: Some(1_796_000_000), ..Default::default() }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

/// The document title, read by the parser (through the incremental update).
fn title(bytes: &[u8]) -> Option<String> {
    let pdf = hayro_syntax::Pdf::new(bytes.to_vec()).ok()?;
    pdf.metadata().title.as_deref().map(|t| String::from_utf8_lossy(t).into_owned())
}

#[test]
fn pdfx4_has_what_the_standard_asks_of_the_writer() {
    for layout in [PageLayout::Slides, PageLayout::Notes, PageLayout::Handouts { per_page: 6 }] {
        let bytes = export(&deck(4), &PdfOptions { layout, ..with(Standard::PdfX4) }).unwrap();
        let t = text(&bytes);
        assert!(bytes.starts_with(b"%PDF-1.6") || bytes.starts_with(b"%PDF-1.5") || bytes.starts_with(b"%PDF-1.4"), "PDF 1.6 or lower");
        let pdf = hayro_syntax::Pdf::new(bytes.clone()).expect("the parser reads it, incremental update included");
        let pages = pdf.pages().len();
        assert!(pages > 0);
        // Identification, in the info dictionary and in XMP.
        assert!(t.contains("/GTS_PDFXVersion(PDF/X-4)") || t.contains("/GTS_PDFXVersion (PDF/X-4)"), "info names PDF/X-4");
        assert!(t.contains("pdfxid:GTS_PDFXVersion>PDF/X-4<"), "XMP names PDF/X-4");
        assert!(t.contains("<xmp:MetadataDate>2026-11-30T") && t.contains("<xmpMM:VersionID>1<"), "the XMP dates PDF/X-4 requires");
        assert!(t.contains("/Trapped/False") || t.contains("/Trapped /False"));
        // A CMYK output intent with its profile.
        assert!(t.contains("/S/GTS_PDFX"), "a PDF/X output intent");
        assert!(t.contains("/DestOutputProfile"));
        assert!(t.contains("FOGRA39"));
        // A trim box on every page; no device RGB, interpolation, Type 3 fonts or encryption.
        assert_eq!(count(&t, "/TrimBox"), pages, "{layout:?}");
        assert!(!t.contains("/DeviceRGB"), "RGB is ICC-based under a CMYK intent");
        assert!(!t.contains("/Interpolate true") && !t.contains("/Type3") && !t.contains("/Encrypt"));
        // A title and both dates.
        assert!(title(&bytes).is_some_and(|t| !t.is_empty()), "PDF/X-4 needs a title");
        assert!(t.contains("/CreationDate") && t.contains("/ModDate"));
    }
}

#[test]
fn pdfa2b_identifies_itself_and_carries_an_srgb_intent() {
    let bytes = export(&deck(3), &with(Standard::PdfA2b)).unwrap();
    let t = text(&bytes);
    assert!(bytes.starts_with(b"%PDF-1.7"));
    assert!(t.contains("<pdfaid:part>2</pdfaid:part>") && t.contains("<pdfaid:conformance>B</pdfaid:conformance>"), "PDF/A-2b identification");
    assert!(t.contains("/S/GTS_PDFA1"), "an output intent");
    assert!(!t.contains("/Encrypt"));
    assert!(hayro_syntax::Pdf::new(bytes).is_ok());
}

#[test]
fn a_screen_pdf_is_as_before() {
    // No standard: no print markers, so earlier exports don't change.
    let bytes = export(&deck(2), &PdfOptions { dpi: 48.0, ..Default::default() }).unwrap();
    let t = text(&bytes);
    for marker in ["GTS_PDFX", "GTS_PDFA1", "pdfaid:", "/TrimBox", "xmp:MetadataDate"] {
        assert!(!t.contains(marker), "{marker}");
    }
    assert!(bytes.starts_with(b"%PDF-1.7"));
}

#[test]
fn print_exports_are_reproducible_for_a_given_date() {
    for s in [Standard::PdfX4, Standard::PdfA2b] {
        assert_eq!(export(&deck(2), &with(s)).unwrap(), export(&deck(2), &with(s)).unwrap(), "{s:?}");
    }
}

#[test]
fn a_deck_without_a_title_gets_one_for_pdfx() {
    let mut p = deck(1);
    p.props.title.clear();
    let bytes = export(&p, &with(Standard::PdfX4)).unwrap();
    assert_eq!(title(&bytes).as_deref(), Some("Slide title 0"));
}

#[test]
fn standards_are_read_as_people_write_them() {
    for (s, want) in [
        ("PDF/X-4", Some(Standard::PdfX4)),
        ("x4", Some(Standard::PdfX4)),
        ("pdfa-2b", Some(Standard::PdfA2b)),
        ("PDF/A-2b", Some(Standard::PdfA2b)),
        ("none", Some(Standard::None)),
        ("", Some(Standard::None)),
        ("PDF/X-1a", None),
        ("pdfa1b", None),
    ] {
        assert_eq!(Standard::parse(s), want, "{s}");
    }
}

#[test]
fn the_pdfx4_update_refuses_what_it_does_not_understand() {
    for bad in [
        &b""[..],
        b"%PDF-1.6\n",
        b"trailer <</Size 3/Root 1 0 R>> startxref 0",
        b"\n1 0 obj << /Metadata 2 0 R >> endobj trailer <</Root 1 0 R/Size 3>>",
    ] {
        assert!(make_pdfx4(bad, 0).is_none());
    }
    // Hostile dates are clamped, not a panic.
    let bytes = export(&deck(1), &PdfOptions { created: Some(i64::MIN), ..with(Standard::PdfX4) }).unwrap();
    assert!(text(&bytes).contains("<xmp:MetadataDate>1970-01-01T00:00:00Z<"));
    assert!(export(&deck(1), &PdfOptions { created: Some(i64::MAX), ..with(Standard::PdfX4) }).is_ok());
}

#[test]
fn cff_fonts_off_1000_units_stay_out_of_a_pdfa_text_layer() {
    use super::print::archival_font;
    assert!(!archival_font(b"OTTO\0\x0b", 64.0), "a CFF font at 64 units per em (GNU Unifont)");
    assert!(archival_font(b"OTTO\0\x0b", 1000.0), "CFF at 1000 units");
    assert!(archival_font(b"\0\x01\0\0", 2048.0), "TrueType outlines at any size");
    assert!(archival_font(b"\0\x01\0\0", 64.0));
}

/// Corpus deck 06's private-use bullets have no glyph in any installed font; shaped as `.notdef`,
/// they made PDF/A-2b export fail. A character no font can have must not stop the export.
#[test]
fn a_character_no_font_has_does_not_stop_a_pdfa_export() {
    let mut p = deck(1);
    if let Some(sh) = Arc::make_mut(&mut p.slides[0]).shapes.first_mut() {
        sh.text = Some(TextBody::from_text("Bullet \u{10FFFD} here"));
    }
    let bytes = export(&p, &with(Standard::PdfA2b)).expect("PDF/A-2b export");
    assert!(text(&bytes).contains("pdfaid:part"), "a PDF/A file");
}
