//! Interactive slides (SlideCraft Phase 5): polls, alignment scales and prototype links, behind
//! the Labs flag (`labs.set {interactive: true}`, the app's Preferences ▸ Labs). With the flag
//! off these commands are disabled; decks that hold interactive elements still open, draw and
//! save them, and the show treats them as ordinary shapes.

use std::sync::Arc;

use deckcraft_model::interactive::{self, Interactive, Kind, PROTO_ANIMATIONS, ProtoLink};
use deckcraft_model::text::{Action, Hyperlink};
use deckcraft_model::{Presentation, Shape, ShapeId, ShapeKind, Xfrm, walk};
use serde_json::{Value, json};

use super::{CommandSpec, NO_ID_SPACE, bad, bool_param, cmd, has_slide, id_param, opt_usize_param, rect_param, str_param, targets};
use crate::{Result, Session, Target};

/// Commands of this module are enabled only with the Labs flag on.
fn labs(s: &Session) -> std::result::Result<(), String> {
    if !s.prefs.labs_interactive {
        return Err("interactive slides are a Labs feature: turn them on with labs.set {interactive: true}".into());
    }
    has_slide(s)?;
    if s.active().is_some_and(|d| d.selection.target != Target::Slides) {
        return Err("interactive elements go on slides".into());
    }
    Ok(())
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(noundo "labs.set", "Labs", ["File", "Options", "Labs"], None, "{interactive?: bool} → {interactive}: turn Labs features on or off for this session", super::always, labs_set),
        cmd!(query "labs.get", "Labs Features", [], None, "{} → {interactive}", super::always, labs_get),
        cmd!(
            "interactive.poll",
            "Poll",
            ["Insert", "Interactive"],
            None,
            "{question, options: [text] (2–10), rect?: [x,y,w,h]} → {id}: a live poll; in the show a click on an option votes for it",
            labs,
            poll
        ),
        cmd!(
            "interactive.scale",
            "Alignment Scale",
            ["Insert", "Interactive"],
            None,
            "{question, low, high, steps?: 2–10 (5), rect?: [x,y,w,h]} → {id}: a live scale from one statement to another",
            labs,
            scale
        ),
        cmd!(
            "interactive.set",
            "Edit Interactive",
            ["Insert", "Interactive"],
            None,
            "{id, question?, options?: [text] (a poll: votes kept by position), low?, high?} → {id}",
            labs,
            set
        ),
        cmd!("interactive.vote", "Vote", [], None, "{id, choice: 1-based option or step} → {votes, total}: one vote, stored in the deck", labs, vote),
        cmd!("interactive.reset", "Clear Results", ["Insert", "Interactive"], None, "{id} → {}: clear the votes", labs, reset),
        cmd!(query "interactive.results", "Results", [], None, "{id} → {kind, question, options, steps?, votes, shares, total, average?}", labs, results),
        cmd!(
            "interactive.link",
            "Prototype Link",
            ["Insert", "Interactive"],
            None,
            "{ids?, slide: index | none: true, animation?: instant|dissolve|smartAnimate (smartAnimate), duration?: ms (600)} → {}: clicking the shape in the show goes to the slide with this animation (PowerPoint follows it as a plain slide link)",
            labs,
            link
        ),
    ]
}

fn labs_set(s: &mut Session, p: &Value) -> Result<Value> {
    if let Some(v) = bool_param(p, "interactive") {
        s.prefs.labs_interactive = v;
    }
    labs_get(s, p)
}

fn labs_get(s: &mut Session, _p: &Value) -> Result<Value> {
    Ok(json!({"interactive": s.prefs.labs_interactive}))
}

fn texts(p: &Value, key: &str, cmd: &str) -> Result<Vec<String>> {
    let a = p.get(key).and_then(Value::as_array).ok_or_else(|| bad(cmd, format!("`{key}` must be a list of texts")))?;
    if a.len() > interactive::MAX_OPTIONS {
        return Err(bad(cmd, format!("at most {} options", interactive::MAX_OPTIONS)));
    }
    a.iter().map(|v| v.as_str().map(String::from).ok_or_else(|| bad(cmd, format!("`{key}` must be a list of texts")))).collect()
}

/// Make the members of interactive frame `sh` from its data, keeping the ids it had.
fn rebuild(doc: &mut Presentation, sh: &mut Shape, cmd: &str) -> Result<()> {
    let Some(i) = sh.interactive.as_deref().cloned() else { return Ok(()) };
    let mut old: Vec<ShapeId> = vec![];
    walk(sh.children(), &mut |x, _| old.push(x.id));
    let mut old = old.into_iter();
    let b = sh.xfrm.unwrap_or_else(|| Xfrm::new(100.0, 100.0, 480.0, 300.0));
    let mut next = || old.next().or_else(|| doc.alloc_id().map(ShapeId));
    let kids = interactive::build(&i, b, &mut next).ok_or_else(|| bad(cmd, NO_ID_SPACE))?;
    sh.kind = ShapeKind::Group { children: kids, child: b };
    Ok(())
}

fn insert(s: &mut Session, p: &Value, cmd: &str, data: Interactive) -> Result<Value> {
    let rect = rect_param(p, "rect");
    if let Some(r) = rect
        && (r.w < 120.0 || r.h < 90.0 || r.w > 20_000.0 || r.h > 20_000.0)
    {
        return Err(bad(cmd, "`rect` must be at least 120 × 90 pt and at most 20000 pt a side"));
    }
    let name = if data.kind == Kind::Poll { "Poll" } else { "Scale" };
    s.edit(|doc, sel| {
        let size = doc.slide_size;
        let b = rect.unwrap_or_else(|| Xfrm::new(size.width * 0.15, size.height * 0.22, size.width * 0.7, size.height * 0.66));
        let id = ShapeId(doc.alloc_id().ok_or_else(|| bad(cmd, NO_ID_SPACE))?);
        let mut sh = Shape {
            id,
            name: name.into(),
            xfrm: Some(b),
            kind: ShapeKind::Group { children: vec![], child: b },
            fill: Some(deckcraft_model::Fill::None),
            frame: Some(Default::default()),
            interactive: Some(Box::new(data)),
            ..Default::default()
        };
        rebuild(doc, &mut sh, cmd)?;
        let list = crate::shapes_mut(doc, sel).ok_or_else(|| bad(cmd, "no slide"))?;
        list.push(sh);
        sel.shapes = vec![id];
        sel.text = None;
        sel.cells = None;
        Ok(json!({"id": id}))
    })
}

fn poll(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.poll";
    let q = str_param(p, "question").unwrap_or("");
    let data = Interactive::poll(q, &texts(p, "options", CMD)?).map_err(|e| bad(CMD, e))?;
    insert(s, p, CMD, data)
}

fn scale(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.scale";
    let steps = match p.get("steps") {
        None | Some(Value::Null) => 5,
        Some(v) => v.as_u64().and_then(|v| u8::try_from(v).ok()).ok_or_else(|| bad(CMD, "`steps` must be 2 to 10"))?,
    };
    let data =
        Interactive::scale(str_param(p, "question").unwrap_or(""), str_param(p, "low").unwrap_or(""), str_param(p, "high").unwrap_or(""), steps)
            .map_err(|e| bad(CMD, e))?;
    insert(s, p, CMD, data)
}

/// The interactive frame `id` (on any slide): edit its data, then make its members again.
fn edit_element(s: &mut Session, p: &Value, cmd: &str, f: &dyn Fn(&mut Interactive) -> Result<()>) -> Result<Value> {
    let id = id_param(p, "id", cmd)?.ok_or_else(|| bad(cmd, "missing `id`"))?;
    s.edit(|doc, _| {
        let at = doc.slides.iter().position(|sl| sl.shape(id).is_some_and(|x| x.interactive.is_some()));
        let i = at.ok_or_else(|| bad(cmd, format!("no poll or scale with id {id}")))?;
        let mut sh = doc.slides.get(i).and_then(|sl| sl.shape(id)).cloned().ok_or_else(|| bad(cmd, "no shape"))?;
        if let Some(data) = sh.interactive.as_deref_mut() {
            f(data)?;
        }
        rebuild(doc, &mut sh, cmd)?;
        let out = sh.interactive.as_deref().map(|d| json!({"votes": d.votes, "total": d.total()})).unwrap_or(Value::Null);
        if let Some(sl) = doc.slides.get_mut(i)
            && let Some(slot) = Arc::make_mut(sl).shape_mut(id)
        {
            *slot = sh;
        }
        Ok(out)
    })
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.set";
    let options = match p.get("options") {
        Some(_) => Some(texts(p, "options", CMD)?),
        None => None,
    };
    edit_element(s, p, CMD, &|d| {
        if let Some(q) = str_param(p, "question") {
            d.question = q.to_string();
        }
        match d.kind {
            Kind::Poll => {
                if let Some(o) = &options {
                    if o.len() < 2 {
                        return Err(bad(CMD, "a poll takes 2 to 10 options"));
                    }
                    d.options = o.clone();
                }
            }
            Kind::Scale => {
                if options.is_some() {
                    return Err(bad(CMD, "a scale has `low` and `high`, not `options`"));
                }
                if let Some(l) = str_param(p, "low") {
                    d.options.resize(2, String::new());
                    if let Some(x) = d.options.first_mut() {
                        *x = l.to_string();
                    }
                }
                if let Some(h) = str_param(p, "high") {
                    d.options.resize(2, String::new());
                    if let Some(x) = d.options.get_mut(1) {
                        *x = h.to_string();
                    }
                }
            }
        }
        *d = std::mem::take(d).sanitized();
        Ok(())
    })?;
    Ok(json!({"id": p.get("id")}))
}

fn vote(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.vote";
    let choice = opt_usize_param(p, "choice", CMD)?.ok_or_else(|| bad(CMD, "missing `choice` (1-based)"))?;
    let k = choice.checked_sub(1).ok_or_else(|| bad(CMD, "`choice` is 1-based"))?;
    edit_element(s, p, CMD, &|d| d.vote(k).map_err(|e| bad(CMD, e)))
}

fn reset(s: &mut Session, p: &Value) -> Result<Value> {
    edit_element(s, p, "interactive.reset", &|d| {
        d.votes = vec![0; d.choices()];
        Ok(())
    })
}

fn results(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.results";
    let id = id_param(p, "id", CMD)?.ok_or_else(|| bad(CMD, "missing `id`"))?;
    let st = s.doc()?;
    let d = st
        .doc
        .slides
        .iter()
        .find_map(|sl| sl.shape(id).and_then(|x| x.interactive.as_deref()))
        .ok_or_else(|| bad(CMD, format!("no poll or scale with id {id}")))?;
    let mut v = json!({
        "kind": if d.kind == Kind::Poll { "poll" } else { "scale" },
        "question": d.question,
        "options": d.options,
        "votes": d.votes,
        "shares": d.shares(),
        "total": d.total(),
    });
    if d.kind == Kind::Scale {
        v["steps"] = json!(d.steps);
        v["average"] = json!(d.average());
    }
    Ok(v)
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "interactive.link";
    let ids = targets(s, p)?;
    if ids.is_empty() {
        return Err(bad(CMD, "select the shapes to link, or give `ids`"));
    }
    let remove = bool_param(p, "none") == Some(true);
    let target = if remove {
        None
    } else {
        let i = opt_usize_param(p, "slide", CMD)?.ok_or_else(|| bad(CMD, "missing `slide` (index), or `none: true`"))?;
        Some(s.doc()?.doc.slides.get(i).map(|x| x.id).ok_or_else(|| bad(CMD, format!("no slide {i}")))?)
    };
    let animation = str_param(p, "animation").unwrap_or("smartAnimate");
    if !PROTO_ANIMATIONS.contains(&animation) {
        return Err(bad(CMD, format!("`animation` is one of {}", PROTO_ANIMATIONS.join(", "))));
    }
    let duration = match p.get("duration") {
        None | Some(Value::Null) => 600,
        Some(v) => v.as_u64().filter(|d| *d <= 10_000).ok_or_else(|| bad(CMD, "`duration` is 0 to 10000 ms"))? as u32,
    };
    s.edit(|doc, sel| {
        let list = crate::shapes_mut(doc, sel).ok_or_else(|| bad(CMD, "no slide"))?;
        let mut found = 0;
        super::edit::walk_mut(list, &mut |x| {
            if !ids.contains(&x.id) {
                return;
            }
            found += 1;
            match target {
                Some(slide) => {
                    x.click = Some(Hyperlink {
                        action: Action::Slide { slide },
                        tooltip: String::new(),
                        highlight_click: false,
                        sound: None,
                        stop_sound: false,
                        zoom_return: None,
                    });
                    x.proto = Some(ProtoLink { animation: animation.to_string(), duration_ms: duration });
                }
                None => {
                    if x.proto.take().is_some() {
                        x.click = None;
                    }
                }
            }
        });
        if found == 0 {
            return Err(bad(CMD, "none of `ids` is on this slide"));
        }
        Ok(json!({}))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn session() -> Session {
        let mut s = Session::with_new();
        s.execute("slide.new", &json!({"layout": "blank"})).expect("slide");
        s
    }

    #[test]
    fn interactive_commands_wait_for_the_labs_flag() {
        let mut s = session();
        assert!(s.execute("interactive.poll", &json!({"question": "Q", "options": ["a", "b"]})).is_err());
        assert_eq!(s.execute("labs.set", &json!({"interactive": true})).expect("labs")["interactive"], true);
        assert!(s.execute("interactive.poll", &json!({"question": "Q", "options": ["a", "b"]})).is_ok());
        s.execute("labs.set", &json!({"interactive": false})).expect("off");
        assert!(s.execute("interactive.results", &json!({"id": 1})).is_err());
    }

    #[test]
    fn a_poll_counts_votes_in_the_deck_and_redraws_its_bars() {
        let mut s = session();
        s.execute("labs.set", &json!({"interactive": true})).expect("labs");
        let id = s.execute("interactive.poll", &json!({"question": "Lunch?", "options": ["Pizza", "Salad", "Soup"]})).expect("poll")["id"]
            .as_u64()
            .expect("id");
        for c in [1, 1, 3] {
            s.execute("interactive.vote", &json!({"id": id, "choice": c})).expect("vote");
        }
        let r = s.execute("interactive.results", &json!({"id": id})).expect("results");
        assert_eq!(r["votes"], json!([2, 0, 1]));
        assert_eq!(r["total"], 3);
        let sh = crate::cmd::shape_of(&s, deckcraft_model::ShapeId(id as u32)).expect("shape");
        let rows: Vec<_> = sh.children().iter().filter(|c| c.name.starts_with("Option ")).collect();
        assert_eq!(rows.len(), 3);
        // Option 2 has no votes, so no bar; the others have one.
        let bars = |n: usize| rows.get(n).map_or(0, |r| r.children().iter().filter(|c| c.name == "Bar").count());
        assert_eq!((bars(0), bars(1), bars(2)), (1, 0, 1));
        // Each vote is one undo step.
        s.execute("edit.undo", &json!({})).expect("undo");
        assert_eq!(s.execute("interactive.results", &json!({"id": id})).expect("r")["votes"], json!([2, 0, 0]));
        // Bad choices are refused and change nothing.
        for c in [json!(0), json!(4), json!(-1), json!("x")] {
            assert!(s.execute("interactive.vote", &json!({"id": id, "choice": c})).is_err(), "{c}");
        }
        s.execute("interactive.reset", &json!({"id": id})).expect("reset");
        assert_eq!(s.execute("interactive.results", &json!({"id": id})).expect("r")["total"], 0);
        assert!(s.execute("interactive.poll", &json!({"question": "Q", "options": ["only one"]})).is_err());
        let many: Vec<String> = (0..11).map(|i| i.to_string()).collect();
        assert!(s.execute("interactive.poll", &json!({"question": "Q", "options": many})).is_err());
    }

    #[test]
    fn a_scale_averages_its_votes() {
        let mut s = session();
        s.execute("labs.set", &json!({"interactive": true})).expect("labs");
        let id =
            s.execute("interactive.scale", &json!({"question": "Ready?", "low": "Not yet", "high": "Ship it", "steps": 5})).expect("scale")["id"]
                .as_u64()
                .expect("id");
        for c in [4, 5, 5, 2] {
            s.execute("interactive.vote", &json!({"id": id, "choice": c})).expect("vote");
        }
        let r = s.execute("interactive.results", &json!({"id": id})).expect("results");
        assert_eq!(r["average"], json!(4.0));
        assert_eq!(r["steps"], 5);
        s.execute("interactive.set", &json!({"id": id, "high": "Shipped"})).expect("set");
        assert_eq!(s.execute("interactive.results", &json!({"id": id})).expect("r")["options"], json!(["Not yet", "Shipped"]));
        assert!(s.execute("interactive.set", &json!({"id": id, "options": ["a", "b"]})).is_err());
        assert!(s.execute("interactive.scale", &json!({"question": "Q", "steps": 1})).is_err());
        assert!(s.execute("interactive.scale", &json!({"question": "Q", "steps": 300})).is_err());
    }

    #[test]
    fn a_prototype_link_is_a_slide_link_with_an_animation() {
        let mut s = session();
        s.execute("slide.new", &json!({"layout": "blank"})).expect("third");
        s.execute("slide.go", &json!({"index": 1})).expect("go");
        s.execute("labs.set", &json!({"interactive": true})).expect("labs");
        let id = s.execute("shape.insert", &json!({"preset": "rect", "rect": [100, 100, 100, 50]})).expect("rect")["id"].as_u64().expect("id");
        s.execute("interactive.link", &json!({"ids": [id], "slide": 2, "animation": "dissolve", "duration": 400})).expect("link");
        let sh = crate::cmd::shape_of(&s, deckcraft_model::ShapeId(id as u32)).expect("shape");
        let third = s.doc().expect("doc").doc.slides[2].id;
        assert!(matches!(sh.click.as_ref().map(|c| &c.action), Some(deckcraft_model::text::Action::Slide { slide }) if *slide == third));
        assert_eq!(sh.proto.as_ref().map(|p| p.transition()), Some(("fade", "smoothly", 0.4)));
        assert!(s.execute("interactive.link", &json!({"ids": [id], "slide": 9})).is_err());
        assert!(s.execute("interactive.link", &json!({"ids": [id], "slide": 0, "animation": "explode"})).is_err());
        s.execute("interactive.link", &json!({"ids": [id], "none": true})).expect("unlink");
        let sh = crate::cmd::shape_of(&s, deckcraft_model::ShapeId(id as u32)).expect("shape");
        assert!(sh.click.is_none() && sh.proto.is_none());
    }
}
