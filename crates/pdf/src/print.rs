//! Print-grade PDF: PDF/X-4 (ISO 15930-7) and PDF/A-2b (ISO 19005-2, level B).
//!
//! The export draws the same pages either way; the standard decides the file around them:
//!
//! - **PDF/X-4** is PDF 1.6 with a CMYK output intent (craft-cms's Coated FOGRA39, a CC0 profile
//!   fitted to Fogra's data), transparency blended in CMYK, every colour ICC-based (the slide
//!   pictures are sRGB, which PDF/X-4 allows under a CMYK intent), a trim box on every page,
//!   `/GTS_PDFXVersion (PDF/X-4)` and `/Trapped /False`, and the XMP dates PDF/X-4 requires.
//!   Krilla writes all but the dates; [`make_pdfx4`] adds them as an incremental update.
//! - **PDF/A-2b** is PDF 1.7 with Krilla's PDF/A-2b validator on: fonts embedded, sRGB output
//!   intent, XMP identification. The validator refuses the export if anything breaks a rule.
//!
//! [`make_pdfx4`] and the byte helpers are adapted from DesignCraft's PDF export
//! (`crates/pdf/src/pdfx.rs`, `transitions.rs`; MIT OR Apache-2.0, see NOTICE). Conformance
//! checks that parse the result are development-only (`tests.rs`, veraPDF in the Phase 6
//! report), so production export stays a writer (see `xtask pdf-deps`).

use craft_pdf::write::backend as krilla;
use craft_pdf::write::backend::configure::{Archival, PdfVersion};
use craft_pdf::write::print::{self as shared, PrintColor};
use serde::{Deserialize, Serialize};

use crate::{PdfError, Result};

/// The standard a PDF is written to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Standard {
    /// A screen PDF (PDF 1.7, RGB), as before Phase 6.
    #[default]
    None,
    /// PDF/X-4 for print.
    PdfX4,
    /// PDF/A-2b for archiving.
    PdfA2b,
}

impl Standard {
    /// Read a standard as people and agents write it: `none`, `x4` / `pdfx4` / `PDF/X-4`,
    /// `a2b` / `pdfa2b` / `PDF/A-2b` (any case, punctuation ignored). `None` for anything else.
    pub fn parse(s: &str) -> Option<Self> {
        let key: String = s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
        match key.as_str() {
            "" | "none" | "screen" => Some(Self::None),
            "x4" | "pdfx4" | "pdfx42008" | "pdfx42010" => Some(Self::PdfX4),
            "a2b" | "pdfa2b" => Some(Self::PdfA2b),
            _ => None,
        }
    }

    /// How it is named in the file and to people.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "PDF",
            Self::PdfX4 => "PDF/X-4",
            Self::PdfA2b => "PDF/A-2b",
        }
    }
}

/// The serialization settings for `standard`.
pub(crate) fn settings(standard: Standard) -> Result<krilla::SerializeSettings> {
    match standard {
        Standard::None => Ok(krilla::SerializeSettings::default()),
        Standard::PdfA2b => {
            let configuration = craft_pdf::write::configuration(PdfVersion::Pdf17, Some(Archival::A2_B))?;
            Ok(krilla::SerializeSettings { configuration, ..Default::default() })
        }
        Standard::PdfX4 => {
            let configuration = craft_pdf::write::configuration(PdfVersion::Pdf16, None)?;
            let print = shared::settings(PrintColor::fogra39(craft_cms::builtin::COATED_FOGRA39_ICC))?;
            Ok(krilla::SerializeSettings {
                configuration,
                // Every colour ICC-based: the slide artwork stays sRGB, which PDF/X-4 allows.
                no_device_cs: true,
                pdfx_version: Some("PDF/X-4".into()),
                ..print
            })
        }
    }
}

/// Whether a font can go into a PDF/A text layer: not a CFF (`OTTO`) font whose units per em
/// differ from 1000. Their embedded widths and font dictionary widths disagree once embedded
/// (ISO 19005-2 6.2.11.5, found by veraPDF on decks whose symbols fell back to GNU Unifont).
pub fn archival_font(data: &[u8], upem: f64) -> bool {
    !(data.starts_with(b"OTTO") && (upem - 1000.0).abs() > 0.5)
}

/// The dates a PDF can hold, as Unix seconds (years 0..=9999 after the clamp below).
const PDF_DATES: std::ops::RangeInclusive<i64> = 0..=253_402_300_799;

/// Unix seconds (UTC) as a PDF date. Outside what a PDF can hold, the nearest date it can.
pub(crate) fn date_time(t: i64) -> krilla::metadata::DateTime {
    use chrono::{Datelike, Timelike};
    let t = t.clamp(*PDF_DATES.start(), *PDF_DATES.end());
    let d = chrono::DateTime::from_timestamp(t, 0).unwrap_or_default();
    krilla::metadata::DateTime::new(u16::try_from(d.year().clamp(0, 9999)).unwrap_or(0))
        .month(d.month() as u8)
        .day(d.day() as u8)
        .hour(d.hour() as u8)
        .minute(d.minute() as u8)
        .second(d.second() as u8)
        .utc_offset_hour(0)
        .utc_offset_minute(0)
}

/// The time an export records when the caller gave none: `SOURCE_DATE_EPOCH` when it holds a
/// date a PDF can hold (reproducible builds), else the clock. `None` on the web, which has no
/// `SystemTime`.
pub fn export_time() -> Option<i64> {
    let pinned = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|v| v.trim().parse::<i64>().ok()).filter(|t| PDF_DATES.contains(t));
    pinned.or_else(clock)
}

#[cfg(not(target_arch = "wasm32"))]
fn clock() -> Option<i64> {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_secs()).ok())
}

#[cfg(target_arch = "wasm32")]
fn clock() -> Option<i64> {
    None
}

/// Finish Krilla's PDF/X-4 output with the XMP entries PDF/X-4 requires and Krilla doesn't write,
/// `xmp:MetadataDate` and `xmpMM:VersionID`, as an incremental update. `date` (Unix seconds, UTC)
/// is the metadata date. `None` when the file isn't the simple kind this understands (a classic
/// cross-reference table and uncompressed XMP, as Krilla writes them).
pub fn make_pdfx4(pdf: &[u8], date: i64) -> Option<Vec<u8>> {
    let t_at = rfind(pdf, b"trailer")?;
    let trailer = String::from_utf8_lossy(pdf.get(t_at..)?).to_string();
    let size = int_after(&trailer, "/Size")?;
    let root = int_after(&trailer, "/Root")?;
    let prev = int_after(&trailer, "startxref")?;
    let info = int_after(&trailer, "/Info").map(|i| format!("/Info {i} 0 R")).unwrap_or_default();
    let id = trailer.find("/ID").and_then(|i| trailer.get(i..)?.find(']').and_then(|j| trailer.get(i..i + j + 1)).map(str::to_string));
    let cat = String::from_utf8_lossy(pdf.get(object(pdf, root)?)?).to_string();
    let meta = int_after(&cat, "/Metadata")?;
    let body = pdf.get(object(pdf, meta)?)?;
    let s0 = find(body, b"stream", 0)? + b"stream".len();
    let s0 = s0 + body.get(s0..)?.iter().take_while(|c| **c == b'\r' || **c == b'\n').count();
    let s1 = rfind(body, b"endstream")?;
    let xml = String::from_utf8_lossy(body.get(s0..s1)?).trim_end().to_string();
    let dict = String::from_utf8_lossy(body.get(..find(body, b"stream", 0)?)?).to_string();
    if dict.contains("/Filter") || !xml.contains("</rdf:RDF>") {
        return None;
    }
    let stamp = chrono::DateTime::from_timestamp(date.clamp(*PDF_DATES.start(), *PDF_DATES.end()), 0)?.format("%Y-%m-%dT%H:%M:%SZ");
    let dates = format!(
        "<rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmlns:xmpMM=\"http://ns.adobe.com/xap/1.0/mm/\">\
         <xmp:MetadataDate>{stamp}</xmp:MetadataDate><xmpMM:VersionID>1</xmpMM:VersionID></rdf:Description>"
    );
    let xml = xml.replacen("</rdf:RDF>", &format!("{dates}</rdf:RDF>"), 1);
    let dict = {
        let i = dict.find("/Length")?;
        let rest = dict.get(i + 7..)?.trim_start();
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        format!("{}/Length {}{}", dict.get(..i)?, xml.len(), rest.get(end..)?)
    };
    let mut out = pdf.to_vec();
    if !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    let at = out.len();
    out.extend_from_slice(format!("{meta} 0 obj\n").as_bytes());
    out.extend_from_slice(dict.trim().as_bytes());
    out.extend_from_slice(b"\nstream\n");
    out.extend_from_slice(xml.as_bytes());
    out.extend_from_slice(b"\nendstream\nendobj\n");
    let xref_at = out.len();
    let id = id.unwrap_or_default();
    out.extend_from_slice(
        format!("xref\n{meta} 1\n{at:010} 00000 n\r\ntrailer\n<</Size {size}/Root {root} 0 R{info}{id}/Prev {prev}>>\nstartxref\n{xref_at}\n%%EOF\n")
            .as_bytes(),
    );
    Some(out)
}

/// Finish an export for `standard`: PDF/X-4's XMP dates. Other standards are done by Krilla.
pub(crate) fn finish(bytes: Vec<u8>, standard: Standard, date: i64) -> Result<Vec<u8>> {
    match standard {
        Standard::PdfX4 => make_pdfx4(&bytes, date).ok_or_else(|| PdfError::Write("PDF/X-4: the XMP metadata date couldn't be added".into())),
        _ => Ok(bytes),
    }
}

pub(crate) fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|i| i + from)
}

pub(crate) fn rfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|w| w == needle)
}

/// The integer after `key` in `s` (e.g. `/Size 14`, `/Root 13 0 R`).
pub(crate) fn int_after(s: &str, key: &str) -> Option<usize> {
    let i = s.find(key)? + key.len();
    let rest = s.get(i..)?.trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest.get(..end)?.parse().ok()
}

/// Byte range of object `id`'s body (between `obj` and `endobj`), the latest copy.
pub(crate) fn object(pdf: &[u8], id: usize) -> Option<std::ops::Range<usize>> {
    let head = format!("\n{id} 0 obj");
    let start = rfind(pdf, head.as_bytes())? + head.len();
    let end = find(pdf, b"endobj", start)?;
    Some(start..end)
}
