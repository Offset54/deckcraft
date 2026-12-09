//! Rehearse Timings and pacing.

use crate::{Pace, Rehearsal, pace, plan};

#[test]
fn a_rehearsal_times_each_slide_and_adds_up_revisits() {
    let mut r = Rehearsal::start(0, 10.0);
    r.enter(1, 15.0);
    r.enter(0, 18.0); // back to slide 0 for 2 s
    r.enter(1, 20.0);
    assert!((r.slide_elapsed(21.0) - 4.0).abs() < 1e-9);
    assert!((r.total(21.0) - 11.0).abs() < 1e-9);
    assert_eq!(r.finish(22.0), vec![(0, 7000), (1, 5000)]);
}

#[test]
fn a_paused_clock_counts_nothing_and_repeat_starts_the_slide_again() {
    let mut r = Rehearsal::start(3, 0.0);
    r.toggle_pause(4.0);
    assert!(r.paused());
    assert!((r.slide_elapsed(100.0) - 4.0).abs() < 1e-9);
    r.toggle_pause(100.0);
    assert!((r.slide_elapsed(101.0) - 5.0).abs() < 1e-9);
    assert!((r.total(101.0) - 5.0).abs() < 1e-9);
    r.repeat(101.0);
    assert!(r.slide_elapsed(103.0) - 2.0 < 1e-9);
    // The total keeps running through a repeat.
    assert!((r.total(103.0) - 7.0).abs() < 1e-9);
    // Moving on while paused keeps only the time before the pause.
    r.toggle_pause(104.0);
    r.enter(4, 200.0);
    r.toggle_pause(200.0);
    assert_eq!(r.finish(201.0), vec![(3, 3000), (4, 1000)]);
}

#[test]
fn hostile_clocks_count_as_zero() {
    let mut r = Rehearsal::start(0, f64::NAN);
    r.enter(1, f64::INFINITY);
    r.toggle_pause(f64::NEG_INFINITY);
    r.toggle_pause(-1e300);
    r.repeat(f64::NAN);
    for (_, ms) in r.clone().finish(1e300) {
        assert!(ms <= 86_400_000);
    }
    assert!(r.total(f64::NAN).is_finite() && r.slide_elapsed(f64::NAN).is_finite());
}

#[test]
fn the_plan_shares_the_target_among_slides_without_a_rehearsed_time() {
    let rehearsed = |i: usize| match i {
        0 => Some(60_000),
        2 => Some(120_000),
        _ => None,
    };
    let p = plan(&[0, 1, 2, 3], &rehearsed, Some(600));
    assert_eq!(p, vec![Some(60.0), Some(210.0), Some(120.0), Some(210.0)]);
    assert_eq!(plan(&[0, 1], &rehearsed, None), vec![Some(60.0), None]);
    // A target shorter than the rehearsed slides leaves nothing for the others.
    assert_eq!(plan(&[0, 1, 2], &rehearsed, Some(100)), vec![Some(60.0), Some(0.0), Some(120.0)]);
}

#[test]
fn pace_says_ahead_on_track_or_behind() {
    let p = vec![Some(60.0), Some(60.0), Some(60.0)];
    // Slide 2 started at 90 s (planned 60 s), 10 s in: 30 s behind.
    let x = pace(&p, 1, 100.0, 10.0, None);
    assert_eq!((x.behind, x.status(), x.planned, x.remaining), (30.0, "behind", 180.0, 80.0));
    // Started at 30 s: 30 s ahead.
    assert_eq!(pace(&p, 1, 40.0, 10.0, None).status(), "ahead");
    // On time but 20 s over the slide's share: behind by those 20 s.
    let x = pace(&p, 1, 140.0, 80.0, Some(300));
    assert_eq!((x.behind, x.status(), x.remaining), (20.0, "behind", 160.0));
    assert_eq!(pace(&p, 0, 5.0, 5.0, None).status(), "onTrack");
    let none = pace(&[None, None], 0, 5.0, 5.0, None);
    assert_eq!(none.status(), "none");
    let hostile: Pace = pace(&p, 99, f64::NAN, f64::INFINITY, Some(u32::MAX));
    assert!(hostile.behind.is_finite() && hostile.remaining.is_finite());
}
