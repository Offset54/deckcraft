//! Presenting (SlideCraft Phase 5): Rehearse Timings' result as one undo step, the talk's
//! target length, and how a talk keeps to its plan (the presenter view's pace).

use std::sync::Arc;

use deckcraft_model::{ShowSettings, Transition};
use serde_json::{Value, json};

use super::{CommandSpec, bad, bool_param, cmd, f64_param, has_doc, has_slide, opt_usize_param};
use crate::{Result, Session};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "show.rehearsal",
            "Keep Slide Timings",
            ["Slide Show", "Set Up"],
            None,
            "{timings: [{index, after: ms}], useTimings?: bool (true)} → {slides}: Rehearse Timings' result, one undo step: each slide advances after its rehearsed time",
            has_slide,
            rehearsal
        ),
        cmd!(
            "show.target",
            "Talk Length",
            ["Slide Show", "Set Up"],
            None,
            "{minutes?: number, seconds?: number, none?: true} → {targetSecs}: how long the talk should take; the presenter view paces the talk against it",
            has_doc,
            target
        ),
        cmd!(
            query "show.pace",
            "Pace",
            [],
            None,
            "{index?: slide shown (the current one), elapsed: s into the talk, slideElapsed?: s on this slide (0)} → {status: ahead|onTrack|behind|none, behind: s (negative: ahead), planned, expected, remaining}",
            has_slide,
            pace
        ),
    ]
}

fn rehearsal(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "show.rehearsal";
    let list = p.get("timings").and_then(Value::as_array).ok_or_else(|| bad(CMD, "`timings` must be a list of {index, after}"))?;
    let n = s.doc()?.doc.slides.len();
    let mut timings = Vec::with_capacity(list.len().min(n));
    for t in list {
        let i = opt_usize_param(t, "index", CMD)?.ok_or_else(|| bad(CMD, "each timing needs `index`"))?;
        if i >= n {
            return Err(bad(CMD, format!("no slide {i} (the deck has {n})")));
        }
        let ms = t.get("after").and_then(Value::as_u64).ok_or_else(|| bad(CMD, "each timing needs `after` in ms"))?;
        timings.push((i, ms.min(86_400_000) as u32));
    }
    let use_timings = bool_param(p, "useTimings").unwrap_or(true);
    let count = timings.len();
    s.edit(|doc, _| {
        for (i, ms) in &timings {
            if let Some(sl) = doc.slides.get_mut(*i) {
                Arc::make_mut(sl).transition.get_or_insert_with(Transition::default).advance_after_ms = Some(*ms);
            }
        }
        doc.show.use_timings = use_timings;
        Ok(())
    })?;
    Ok(json!({"slides": count}))
}

fn target(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "show.target";
    let secs = if bool_param(p, "none") == Some(true) {
        None
    } else {
        let m = f64_param(p, "minutes").map(|m| m * 60.0);
        let v = f64_param(p, "seconds").or(m).ok_or_else(|| bad(CMD, "give `minutes`, `seconds` or `none: true`"))?;
        if !(1.0..=ShowSettings::MAX_TARGET_SECS as f64).contains(&v) {
            return Err(bad(CMD, "the talk length is 1 second to 24 hours"));
        }
        Some(v.round() as u32)
    };
    s.edit(|doc, _| {
        doc.show.target_secs = secs;
        Ok(())
    })?;
    Ok(json!({"targetSecs": secs}))
}

fn pace(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "show.pace";
    let st = s.doc()?;
    let doc = &st.doc;
    let index = opt_usize_param(p, "index", CMD)?.unwrap_or(st.selection.slide);
    let elapsed = f64_param(p, "elapsed").ok_or_else(|| bad(CMD, "missing `elapsed` (seconds)"))?;
    let slide_elapsed = f64_param(p, "slideElapsed").unwrap_or(0.0);
    let x = presenter_pace(doc, index, elapsed, slide_elapsed);
    Ok(json!({"status": x.status(), "behind": x.behind, "planned": x.planned, "expected": x.expected, "remaining": x.remaining}))
}

/// How a talk on `doc` keeps to its plan with slide `index` shown, `elapsed` seconds in and
/// `slide_elapsed` on this slide: what the presenter view shows.
pub fn presenter_pace(doc: &deckcraft_model::Presentation, index: usize, elapsed: f64, slide_elapsed: f64) -> deckcraft_anim::Pace {
    let order = deckcraft_anim::show_order(doc);
    let rehearsed = |i: usize| doc.slides.get(i).and_then(|sl| sl.transition.as_ref()).and_then(|t| t.advance_after_ms);
    let plan = deckcraft_anim::plan(&order, &rehearsed, doc.show.target_secs);
    let at = order.iter().position(|i| *i == index).unwrap_or_else(|| order.iter().filter(|i| **i < index).count());
    deckcraft_anim::pace(&plan, at, elapsed, slide_elapsed, doc.show.target_secs)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn deck(n: usize) -> Session {
        let mut s = Session::with_new();
        while s.doc().expect("doc").doc.slides.len() < n {
            s.execute("slide.new", &json!({})).expect("slide");
        }
        s
    }

    #[test]
    fn rehearsed_timings_are_one_undo_step() {
        let mut s = deck(3);
        s.execute("show.setup", &json!({"useTimings": false})).expect("setup");
        let before = s.doc().expect("doc").history.undo.len();
        s.execute("show.rehearsal", &json!({"timings": [{"index": 0, "after": 12000}, {"index": 2, "after": 3500}]})).expect("keep");
        let st = s.doc().expect("doc");
        assert_eq!(st.history.undo.len(), before + 1);
        let after = |i: usize| st.doc.slides[i].transition.as_ref().and_then(|t| t.advance_after_ms);
        assert_eq!((after(0), after(1), after(2)), (Some(12000), None, Some(3500)));
        assert!(st.doc.show.use_timings);
        s.execute("edit.undo", &json!({})).expect("undo");
        assert!(s.doc().expect("doc").doc.slides.iter().all(|x| x.transition.as_ref().and_then(|t| t.advance_after_ms).is_none()));
        // A bad slide or time changes nothing.
        for bad in [
            json!({"timings": [{"index": 9, "after": 1}]}),
            json!({"timings": [{"index": 0}]}),
            json!({"timings": 5}),
            json!({"timings": [{"index": -1, "after": 1}]}),
        ] {
            assert!(s.execute("show.rehearsal", &bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_pace_follows_rehearsed_times_and_the_target() {
        let mut s = deck(3);
        s.execute("show.rehearsal", &json!({"timings": [{"index": 0, "after": 60000}]})).expect("keep");
        assert_eq!(s.execute("show.target", &json!({"minutes": 5})).expect("target")["targetSecs"], 300);
        // Slides 2 and 3 share the 240 s left: 120 s each. On slide 2 at 200 s, 20 s in: started at
        // 180 s against a plan of 60 s, so 120 s behind.
        let p = s.execute("show.pace", &json!({"index": 1, "elapsed": 200, "slideElapsed": 20})).expect("pace");
        assert_eq!(p["status"], "behind");
        assert_eq!(p["behind"], 120.0);
        assert_eq!(p["remaining"], 100.0);
        assert_eq!(s.execute("show.pace", &json!({"index": 1, "elapsed": 61, "slideElapsed": 1})).expect("p")["status"], "onTrack");
        s.execute("show.target", &json!({"none": true})).expect("none");
        assert_eq!(s.doc().expect("doc").doc.show.target_secs, None);
        for bad in [json!({}), json!({"minutes": 0}), json!({"seconds": 1e12}), json!({"minutes": "ten"})] {
            assert!(s.execute("show.target", &bad).is_err(), "{bad}");
        }
        assert!(s.execute("show.pace", &json!({"index": 0})).is_err());
    }
}
