//! Phase 5 (presenting) data in `.pptx`: Smart Animate rides on PowerPoint's Morph, and a shape's
//! stable node id rides in its `sc:canvas` extension.

use std::sync::Arc;

use deckcraft_geom::Xfrm;
use deckcraft_model::anim::Transition;
use deckcraft_model::{Presentation, Shape, ShapeId, defaults};

fn slide_xml(bytes: &[u8], n: usize) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).expect("zip");
    let mut f = z.by_name(&format!("ppt/slides/slide{n}.xml")).expect("slide part");
    let mut s = String::new();
    std::io::Read::read_to_string(&mut f, &mut s).expect("read");
    s
}

fn deck() -> Presentation {
    let mut p = defaults::new_presentation(None);
    let layout = p.slides[0].layout;
    let id = p.alloc_id().expect("id");
    let first = Arc::make_mut(&mut p.slides[0]);
    first.shapes.push(Shape { id: ShapeId(id), name: "Card".into(), xfrm: Some(Xfrm::new(100.0, 100.0, 200.0, 100.0)), ..Default::default() });
    let mut second = defaults::new_slide(&mut p, layout).expect("slide");
    let copy = p.alloc_id().expect("id");
    second.shapes.push(Shape {
        id: ShapeId(copy),
        name: "Card moved".into(),
        node: Some(id),
        xfrm: Some(Xfrm::new(500.0, 200.0, 200.0, 100.0)),
        ..Default::default()
    });
    second.transition = Some(Transition { kind: "smartAnimate".into(), option: "bouncy".into(), duration_ms: 800, ..Default::default() });
    p.slides.push(Arc::new(second));
    p
}

#[test]
fn smart_animate_is_morph_in_powerpoint_and_comes_back() {
    let p = deck();
    let bytes = deckcraft_pptx::export(&p).expect("export");
    let xml = slide_xml(&bytes, 2);
    assert!(xml.contains(r#"<p159:morph option="byObject"/>"#), "{xml}");
    assert!(xml.contains(r#"kind="smartAnimate""#) && xml.contains(r#"option="bouncy""#), "{xml}");
    let q = deckcraft_pptx::import(&bytes).expect("import");
    let t = q.slides[1].transition.as_ref().expect("transition");
    assert_eq!((t.kind.as_str(), t.option.as_str(), t.duration_ms), ("smartAnimate", "bouncy", 800));
    // The extension is not kept twice.
    let again = deckcraft_pptx::export(&q).expect("export again");
    assert_eq!(slide_xml(&again, 2).matches("sc:transition").count(), 1);
    // The node survives, so the layers still match after the round trip.
    let card = q.slides[1].shapes.iter().find(|s| s.name == "Card moved").expect("card");
    let src = q.slides[0].shapes.iter().find(|s| s.name == "Card").expect("source");
    assert_eq!(card.node_id(), src.node_id());
}

#[test]
fn a_morph_powerpoint_changed_stays_powerpoints() {
    // A file whose Morph was replaced by a Fade in PowerPoint (which may keep our extension):
    // the slide keeps the Fade.
    let mut p = deck();
    let s = Arc::make_mut(&mut p.slides[1]);
    s.transition = Some(Transition { kind: "smartAnimate".into(), option: "linear".into(), ..Default::default() });
    let bytes = deckcraft_pptx::export(&p).expect("export");
    let xml = slide_xml(&bytes, 2);
    let changed = xml.replace(r#"<p159:morph option="byObject"/>"#, "<p:fade/>");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let mut f = z.by_index(i).expect("entry");
        let name = f.name().to_string();
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut data).expect("read");
        if name == "ppt/slides/slide2.xml" {
            data = changed.clone().into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default()).expect("start");
        std::io::Write::write_all(&mut out, &data).expect("write");
    }
    let q = deckcraft_pptx::import(&out.finish().expect("finish").into_inner()).expect("import");
    assert_eq!(q.slides[1].transition.as_ref().map(|t| t.kind.as_str()), Some("fade"));
}

#[test]
fn the_talk_target_rides_in_show_properties() {
    let mut p = deck();
    p.show.target_secs = Some(1200);
    p.show.show_media_controls = false;
    let bytes = deckcraft_pptx::export(&p).expect("export");
    let q = deckcraft_pptx::import(&bytes).expect("import");
    assert_eq!(q.show.target_secs, Some(1200));
    assert!(!q.show.show_media_controls, "PowerPoint's own extension is kept next to ours");
    p.show.target_secs = None;
    let q = deckcraft_pptx::import(&deckcraft_pptx::export(&p).expect("export")).expect("import");
    assert_eq!(q.show.target_secs, None);
}
