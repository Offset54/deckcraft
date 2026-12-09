//! The image-generation hook (Phase 7, decision 006) with a stub program built in the test: this
//! test binary itself, run with only `image_hook::stub_generator`, which reads the request on its
//! standard input and does what the prompt says (draw, fail, hang, write junk, write nothing,
//! write a picture that is too large).

use deckcraft_engine::Session;
use deckcraft_engine::imagegen::ImageGenerator;
use serde_json::{Value, json};

/// The stub generator. Run by the hook, never by the normal test run (ignored), and harmless
/// when run by hand (no request on its input: it does nothing).
#[test]
#[ignore = "the image hook's stub program; the hook tests run it"]
fn stub_generator() {
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
    let Ok(req) = serde_json::from_str::<Value>(&input) else { return };
    let (w, h) = (req["width"].as_u64().unwrap_or(16) as u32, req["height"].as_u64().unwrap_or(16) as u32);
    let out = std::path::PathBuf::from(req["output"].as_str().unwrap_or_default());
    let prompt = req["prompt"].as_str().unwrap_or_default();
    match prompt {
        "fail" => {
            eprintln!("the model isn't installed");
            std::process::exit(3);
        }
        "hang" => std::thread::sleep(std::time::Duration::from_secs(60)),
        "junk" => std::fs::write(&out, b"not a picture").unwrap(),
        "nothing" => {}
        "huge" => image::RgbaImage::new(9000, 2).save_with_format(&out, image::ImageFormat::Png).unwrap(),
        "jpeg" => image::RgbImage::from_pixel(w, h, image::Rgb([20, 120, 200])).save_with_format(&out, image::ImageFormat::Jpeg).unwrap(),
        _ => {
            // A diagonal gradient, so a look at the slide shows the fill's orientation.
            let img = image::RgbaImage::from_fn(w, h, |x, y| {
                let t = (x + y) as f32 / (w + h).max(1) as f32;
                image::Rgba([(30.0 + 200.0 * t) as u8, 90, (220.0 - 150.0 * t) as u8, 255])
            });
            img.save_with_format(&out, image::ImageFormat::Png).unwrap();
        }
    }
}

fn stub(timeout_ms: u64) -> ImageGenerator {
    let exe = std::env::current_exe().unwrap().to_string_lossy().into_owned();
    let args = ["image_hook::stub_generator", "--exact", "--ignored", "--nocapture", "--test-threads=1", "-q"];
    ImageGenerator { program: exe, args: args.iter().map(|a| (*a).to_string()).collect(), timeout_ms }
}

fn session_with_box() -> (Session, u64) {
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let id = s.execute("shape.insert", &json!({"preset": "roundRect", "rect": [120, 90, 360, 180]})).unwrap()["id"].as_u64().unwrap();
    (s, id)
}

/// The hook tests count this process's temporary folders, so they run one at a time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn leftover_folders() -> usize {
    let mine = format!("slidecraft-imagegen-{}-", std::process::id());
    std::fs::read_dir(std::env::temp_dir()).map(|d| d.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&mine)).count()).unwrap_or(0)
}

#[test]
fn the_hook_is_off_until_the_user_sets_up_a_program() {
    let (mut s, id) = session_with_box();
    let e = s.execute("picture.generateFill", &json!({"prompt": "a lighthouse", "id": id})).unwrap_err().to_string();
    assert!(e.contains("no image generator is set up"), "{e}");
    assert_eq!(s.execute("picture.generatorInfo", &json!({})).unwrap()["configured"], false);
    // No command sets it: the only way in is the preferences.
    assert!(deckcraft_engine::command_specs().iter().all(|c| !c.id.starts_with("picture.generator") || c.id == "picture.generatorInfo"));
    let prefs: deckcraft_engine::Prefs = serde_json::from_value(json!({"imageGenerator": {"program": "  ", "timeoutMs": 5}})).unwrap();
    assert_eq!(prefs.sanitized().image_generator, None, "an empty program is off");
}

#[test]
fn a_configured_program_fills_the_shape_in_one_undo_step() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut s, id) = session_with_box();
    s.prefs.image_generator = Some(stub(30_000));
    let info = s.execute("picture.generatorInfo", &json!({})).unwrap();
    assert_eq!(info["configured"], true);
    let undo = s.active().unwrap().history.undo.len();
    let r = s.execute("picture.generateFill", &json!({"prompt": "a lighthouse at dusk", "id": id})).unwrap();
    // 360×180 pt at 192 dpi.
    assert_eq!((r["width"].as_u64(), r["height"].as_u64()), (Some(960), Some(480)), "{r}");
    let st = s.active().unwrap();
    assert_eq!(st.history.undo.len(), undo + 1, "one undo step");
    let shape = st.doc.slides[st.selection.slide].shapes.iter().find(|x| u64::from(x.id.0) == id).unwrap().clone();
    let Some(deckcraft_model::Fill::Picture(pf)) = &shape.fill else { panic!("not a picture fill: {:?}", shape.fill) };
    let media = st.doc.media.iter().find(|m| m.id == pf.media).unwrap();
    let img = deckcraft_render::decode_image(&media.data).unwrap();
    assert_eq!((img.width(), img.height()), (960, 480));
    assert_eq!(leftover_folders(), 0, "the temporary folder is removed");
    // Sizes can be asked for, and a JPEG works too.
    let r = s.execute("picture.generateFill", &json!({"prompt": "jpeg", "id": id, "width": 300, "height": 200})).unwrap();
    assert_eq!((r["width"].as_u64(), r["height"].as_u64()), (Some(300), Some(200)));
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(s.active().unwrap().doc.slides[1].shapes.iter().all(|x| !matches!(x.fill, Some(deckcraft_model::Fill::Picture(_)))));
}

#[test]
fn a_misbehaving_program_changes_nothing() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut s, id) = session_with_box();
    s.prefs.image_generator = Some(stub(1_000));
    let before = s.active().unwrap().doc.clone();
    let undo = s.active().unwrap().history.undo.len();
    for (prompt, expect) in [
        ("fail", "the model isn't installed"),
        ("junk", "isn't a PNG or JPEG"),
        ("nothing", "wrote no picture"),
        ("huge", "at most 8192 a side"),
        ("hang", "was stopped"),
    ] {
        let t = std::time::Instant::now();
        let e = s.execute("picture.generateFill", &json!({"prompt": prompt, "id": id})).unwrap_err().to_string();
        assert!(e.contains(expect), "{prompt}: {e}");
        assert!(t.elapsed() < std::time::Duration::from_secs(15), "{prompt} took {:?}", t.elapsed());
        assert!(*s.active().unwrap().doc == *before, "{prompt}: the deck changed");
        assert_eq!(s.active().unwrap().history.undo.len(), undo);
    }
    assert_eq!(leftover_folders(), 0, "every temporary folder is removed");
    // Bad requests.
    for p in
        [json!({"id": id}), json!({"prompt": "", "id": id}), json!({"prompt": "x".repeat(5000), "id": id}), json!({"prompt": "x", "id": 999_999})]
    {
        assert!(s.execute("picture.generateFill", &p).is_err(), "{p}");
    }
    // A program that can't start.
    s.prefs.image_generator = Some(ImageGenerator { program: "/no/such/program-here".into(), ..stub(1_000) });
    let e = s.execute("picture.generateFill", &json!({"prompt": "x", "id": id})).unwrap_err().to_string();
    assert!(e.contains("can't start"), "{e}");
}
