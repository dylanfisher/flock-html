use flock_core::rest::{Rest, RestKind};
use flock_core::rest_sequence::{RestSequence, Visits};

struct Visit {
    kind: RestKind,
    start: f64,
    seconds: f64,
    spread: f32,
}

/// The finished visits of `hours` from `seed`, timed by the steps. A new draw of the length marks
/// a new visit, so a kind that followed itself would show.
fn visits(seed: u32, hours: f64) -> Vec<Visit> {
    let dt = 0.25;
    let mut sequence = RestSequence::new(seed, Visits::LIVELY);
    let mut visits = Vec::new();
    let (mut kind, mut length) = (sequence.kind(), sequence.length());
    let (mut start, mut spread) = (0.0, 0.0);
    for step in 1..=(hours * 3600.0 / dt) as usize {
        let rest = sequence.step(dt);
        if sequence.length() != length {
            let now = step as f64 * dt;
            visits.push(Visit {
                kind,
                start,
                seconds: now - start,
                spread,
            });
            (kind, length, start) = (sequence.kind(), sequence.length(), now);
        }
        spread = rest.spread;
    }
    visits
}

#[test]
fn every_kind_comes_round_within_ten_minutes() {
    for seed in [1, 2, 3, 40] {
        let visits = visits(seed, 12.0);
        for kind in RestKind::ALL {
            let mut last_end = 0.0;
            for visit in visits.iter().filter(|visit| visit.kind == kind) {
                assert!(visit.start - last_end < 600.0);
                last_end = visit.start + visit.seconds;
            }
            assert!(12.0 * 3600.0 - last_end < 600.0);
        }
    }
}

#[test]
fn visits_last_half_a_minute_to_seventy_seconds() {
    for visit in visits(5, 24.0) {
        assert!((34.7..=70.3).contains(&visit.seconds));
    }
}

#[test]
fn no_kind_follows_itself() {
    for seed in 1..=20 {
        let visits = visits(seed, 12.0);
        assert!(visits.windows(2).all(|pair| pair[0].kind != pair[1].kind));
    }
}

#[test]
fn a_second_visit_is_not_the_first_again() {
    let visits = visits(5, 24.0);
    for kind in RestKind::ALL {
        let own = visits.iter().filter(|visit| visit.kind == kind);
        let mut spreads: Vec<u32> = own.map(|visit| visit.spread.to_bits()).collect();
        let count = spreads.len();
        assert!(count > 50);
        spreads.sort_unstable();
        spreads.dedup();
        assert_eq!(spreads.len(), count);
    }
}

#[test]
fn the_palette_changes_every_visit_with_no_jump() {
    let dt = 0.25;
    let mut sequence = RestSequence::new(5, Visits::LIVELY);
    let mut last = sequence.step(dt);
    let mut length = sequence.length();
    let mut changes = 0;
    for _ in 0..(12.0 * 3600.0 / dt) as usize {
        let rest = sequence.step(dt);
        if sequence.length() == length {
            assert_eq!(rest.palette, last.palette);
        } else {
            changes += 1;
            length = sequence.length();
            // The ease starts out all of the palette that the last visit ended in.
            assert_eq!(last.palette_share, 1.0);
            assert_eq!(rest.last_palette, last.palette);
            assert_ne!(rest.palette, last.palette);
            assert!(!(rest.palette.is_pale() && last.palette.is_pale()));
            assert!(rest.palette_share < 0.001);
        }
        last = rest;
    }
    assert!(changes > 100);
}

/// Steps until the rest stops changing, and returns the seconds that took.
fn seconds_of_change(sequence: &mut RestSequence) -> f64 {
    let dt = 0.1;
    let mut last: Rest = sequence.step(dt);
    for step in 1..1000 {
        let rest = sequence.step(dt);
        if rest == last {
            return f64::from(step) * dt;
        }
        last = rest;
    }
    panic!("the rest never settled");
}

#[test]
fn a_skip_starts_a_short_ease_to_another_kind() {
    let mut sequence = RestSequence::new(5, Visits::LIVELY);
    // The first visit has no rest to ease from, but keeps its ease's length.
    for _ in 0..50 {
        sequence.step(1.0);
    }
    let kind = sequence.kind();
    sequence.skip();
    let seconds = seconds_of_change(&mut sequence);
    assert_ne!(sequence.kind(), kind);
    assert!((seconds - RestSequence::SKIP_EASE_SECONDS).abs() < 0.5);
}

#[test]
fn a_skip_during_an_ease_waits_for_its_end() {
    let mut sequence = RestSequence::new(5, Visits::LIVELY);
    for _ in 0..50 {
        sequence.step(1.0);
    }
    sequence.skip();
    sequence.step(1.0);
    let kind = sequence.kind();
    sequence.skip();
    sequence.step(1.0);
    assert_eq!(sequence.kind(), kind);
    for _ in 0..8 {
        sequence.step(1.0);
    }
    assert_ne!(sequence.kind(), kind);
}
