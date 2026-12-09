//! Rehearse Timings and pacing (SlideCraft Phase 5).
//!
//! - [`Rehearsal`]: the clock of a rehearsal. Each slide's time adds up over its visits; the
//!   clock can be paused (the time paused counts for nothing) and the current slide's time
//!   started again (Repeat). [`Rehearsal::finish`] gives the timings to keep.
//! - [`pace`]: how a talk is going against its plan: the rehearsed time of each slide, or an
//!   even share of the deck's target length for slides without one.
//!
//! Times are seconds on any monotonic clock. Hostile numbers (NaN, negative, huge) count as zero.

/// Longest time a slide keeps (24 h, the longest Advance After the model takes).
pub const MAX_SLIDE_SECS: f64 = 86_400.0;

fn secs(v: f64) -> f64 {
    if v.is_finite() { v.clamp(0.0, MAX_SLIDE_SECS) } else { 0.0 }
}

/// The clock of a rehearsal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rehearsal {
    /// Seconds kept for each slide index, in the order slides were first shown.
    kept: Vec<(usize, f64)>,
    /// The slide being timed and when its current visit started.
    current: Option<(usize, f64)>,
    /// When the clock was paused.
    paused_at: Option<f64>,
    /// When the rehearsal started, and the time paused so far.
    started: f64,
    paused_total: f64,
}

impl Rehearsal {
    /// A rehearsal starting on slide `slide` at `now`.
    pub fn start(slide: usize, now: f64) -> Self {
        let now = if now.is_finite() { now } else { 0.0 };
        Rehearsal { kept: Vec::new(), current: Some((slide, now)), paused_at: None, started: now, paused_total: 0.0 }
    }

    /// The slide being timed.
    pub fn slide(&self) -> Option<usize> {
        self.current.map(|c| c.0)
    }

    pub fn paused(&self) -> bool {
        self.paused_at.is_some()
    }

    fn now_or_pause(&self, now: f64) -> f64 {
        let now = if now.is_finite() { now } else { 0.0 };
        self.paused_at.map_or(now, |p| p.min(now))
    }

    fn kept_for(&self, slide: usize) -> f64 {
        self.kept.iter().find(|(i, _)| *i == slide).map_or(0.0, |(_, s)| *s)
    }

    fn keep(&mut self, slide: usize, add: f64) {
        let add = secs(add);
        match self.kept.iter_mut().find(|(i, _)| *i == slide) {
            Some((_, s)) => *s = secs(*s + add),
            None => self.kept.push((slide, add)),
        }
    }

    /// Time on the current slide: earlier visits plus this one, without pauses.
    pub fn slide_elapsed(&self, now: f64) -> f64 {
        match self.current {
            Some((i, since)) => secs(self.kept_for(i) + (self.now_or_pause(now) - since)),
            None => 0.0,
        }
    }

    /// Time since the rehearsal started, without pauses.
    pub fn total(&self, now: f64) -> f64 {
        secs(self.now_or_pause(now) - self.started - self.paused_total)
    }

    /// The show moved to slide `slide` at `now`: the slide left keeps its time.
    pub fn enter(&mut self, slide: usize, now: f64) {
        let t = self.now_or_pause(now);
        if let Some((i, since)) = self.current {
            if i == slide {
                return;
            }
            self.keep(i, t - since);
        }
        self.current = Some((slide, t));
    }

    /// Pause or resume the clock.
    pub fn toggle_pause(&mut self, now: f64) {
        let now = if now.is_finite() { now } else { 0.0 };
        match self.paused_at.take() {
            Some(p) => {
                let gap = secs(now - p);
                self.paused_total = secs(self.paused_total + gap);
                // The current visit starts that much later, so its time skips the pause.
                if let Some((_, since)) = self.current.as_mut() {
                    *since += gap;
                }
            }
            None => self.paused_at = Some(now),
        }
    }

    /// Repeat: time the current slide again from zero (earlier visits too). The total keeps
    /// running.
    pub fn repeat(&mut self, now: f64) {
        let t = self.now_or_pause(now);
        if let Some((i, since)) = self.current.as_mut() {
            let slide = *i;
            *since = t;
            self.kept.retain(|(k, _)| *k != slide);
        }
    }

    /// End at `now`: every timed slide and its time in whole milliseconds, in the order shown.
    pub fn finish(mut self, now: f64) -> Vec<(usize, u32)> {
        let t = self.now_or_pause(now);
        if let Some((i, since)) = self.current.take() {
            self.keep(i, t - since);
        }
        self.kept.into_iter().map(|(i, s)| (i, (secs(s) * 1000.0).round() as u32)).collect()
    }
}

/// How the talk is going.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// Seconds the plan gives the whole talk (the target length, or the rehearsed slides' sum).
    pub planned: f64,
    /// Seconds the plan expects to have passed by now (up to the end of the current slide).
    pub expected: f64,
    /// Seconds behind the plan (negative: ahead).
    pub behind: f64,
    /// Seconds of the planned length left.
    pub remaining: f64,
    /// Whether any slide has a plan at all.
    pub planned_any: bool,
}

impl Pace {
    /// Within this many seconds of the plan is on track.
    pub const ON_TRACK: f64 = 15.0;

    /// `ahead`, `onTrack`, `behind`, or `none` without a plan.
    pub fn status(&self) -> &'static str {
        if !self.planned_any {
            "none"
        } else if self.behind > Self::ON_TRACK {
            "behind"
        } else if self.behind < -Self::ON_TRACK {
            "ahead"
        } else {
            "onTrack"
        }
    }
}

/// The plan for each slide of `order` (seconds): its rehearsed time (`rehearsed`, by slide
/// index, milliseconds) or, for slides without one, an even share of what `target` (seconds)
/// leaves; `None` when neither gives one.
pub fn plan(order: &[usize], rehearsed: &dyn Fn(usize) -> Option<u32>, target: Option<u32>) -> Vec<Option<f64>> {
    let known: Vec<Option<f64>> = order.iter().map(|i| rehearsed(*i).map(|ms| secs(ms as f64 / 1000.0))).collect();
    let sum: f64 = known.iter().flatten().sum();
    let missing = known.iter().filter(|k| k.is_none()).count();
    let share = target.filter(|_| missing > 0).map(|t| secs((t as f64 - sum).max(0.0) / missing as f64));
    known.into_iter().map(|k| k.or(share)).collect()
}

/// The pace at position `at` of the show order (`plan` from [`plan`]), `elapsed` seconds into the
/// talk and `slide_elapsed` into the current slide.
pub fn pace(plan: &[Option<f64>], at: usize, elapsed: f64, slide_elapsed: f64, target: Option<u32>) -> Pace {
    let planned_any = plan.iter().any(Option::is_some);
    let before: f64 = plan.iter().take(at).flatten().sum();
    let here = plan.get(at).copied().flatten().unwrap_or(0.0);
    let (elapsed, slide_elapsed) = (secs(elapsed), secs(slide_elapsed));
    let planned = match target {
        Some(t) => t as f64,
        None => plan.iter().flatten().sum(),
    };
    // Behind by how late this slide started against the plan, plus any time over its own share.
    let started = (elapsed - slide_elapsed).max(0.0);
    let behind = (started - before) + (slide_elapsed - here).max(0.0);
    Pace { planned, expected: before + here, behind, remaining: (planned - elapsed).max(0.0), planned_any }
}
