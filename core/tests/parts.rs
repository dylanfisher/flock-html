//! The small values everything else is built from.

use flock_core::cycle::Cycle;
use flock_core::drift::Drift;
use flock_core::happenings::Happenings;
use flock_core::mood::Mood;
use flock_core::motion::{Frame, Motion};
use flock_core::seeded_random::SeededRandom;
use flock_core::settle::Settle;
use flock_core::wander::Wander;

#[test]
fn a_cycle_wraps_both_ways() {
    let mut cycle = Cycle::new(0.75);
    cycle.advance(0.5);
    assert_eq!(cycle.fraction(), 0.25);
    cycle.advance(-0.5);
    assert_eq!(cycle.fraction(), 0.75);
}

#[test]
fn a_cycle_never_hands_out_a_whole_turn() {
    assert_eq!(Cycle::new(1.0_f64.next_down()).fraction(), 0.0);
    assert_eq!(Cycle::new(-1e-20).fraction(), 0.0);
}

#[test]
fn a_drift_uses_its_range_and_stays_in_it() {
    let mut drift = Drift::new(3, 100.0);
    let values: Vec<f64> = (0..20_000).map(|_| drift.step(5.0)).collect();
    assert!(values.iter().all(|value| value.abs() <= 1.0));
    assert!(values.iter().any(|value| *value < -0.6));
    assert!(values.iter().any(|value| *value > 0.6));
}

#[test]
fn a_drift_has_no_sudden_change_of_speed() {
    let mut drift = Drift::new(3, 100.0);
    let values: Vec<f64> = (0..20_000).map(|_| drift.step(0.5)).collect();
    let bends = values.windows(3).map(|x| (x[2] - 2.0 * x[1] + x[0]).abs());
    assert!(bends.fold(0.0, f64::max) < 1e-4);
}

#[test]
fn a_seed_repeats_and_another_differs() {
    let draws = |seed| {
        let mut random = SeededRandom::new(seed);
        [(); 50].map(|()| random.draw())
    };
    assert_eq!(draws(7), draws(7));
    assert_ne!(draws(7), draws(8));
}

#[test]
fn draws_stay_below_one() {
    let mut random = SeededRandom::new(1);
    assert!((0..10_000).all(|_| (0.0..1.0).contains(&random.draw())));
}

#[test]
fn it_slows_to_a_stop_and_comes_back_with_no_jump() {
    let dt = 1.0 / 60.0;
    let mut settle = Settle::new();
    let mut last = settle.step(dt, true);
    assert_eq!(last, dt);
    for moves in [false, true] {
        let mut seconds = 0.0;
        while if moves { last < dt } else { !settle.is_still() } {
            let next = settle.step(dt, moves);
            assert!(if moves { next >= last } else { next <= last });
            assert!((next - last).abs() < 0.02 * dt);
            last = next;
            seconds += dt;
        }
        assert!((seconds - Settle::SECONDS).abs() < 0.1);
    }
}

#[test]
fn still_stays_still() {
    let mut settle = Settle::new();
    settle.step(10.0, false);
    assert!(settle.is_still());
    assert_eq!(settle.step(1.0, false), 0.0);
}

/// A day in, the shaders' phases must still move a little each frame: a clock kept in an f32
/// would by then move in steps of 1/128 of a second.
#[test]
fn the_uniforms_move_as_finely_after_a_day() {
    let picture = Wander::new(3).step(0.0, Mood::RESTING);
    let mut motion = Motion::new(5);
    let mut phase = |dt| {
        let frame = Frame {
            width: 320.0,
            height: 200.0,
            slices: 1,
            fade_in: 1.0,
        };
        motion
            .step(&picture, Happenings::default(), dt, frame)
            .phases[2]
    };
    // A day at the longest step.
    for _ in 0..24 * 3600 * 30 {
        phase(Motion::LONGEST_STEP);
    }
    let (last, next) = (phase(1.0 / 120.0), phase(1.0 / 120.0));
    let moved = (next - last).abs();
    // The phase turns 0.18 radians a second, or it has just wrapped.
    assert!((moved - 0.18 / 120.0).abs() < 1e-5 || moved > 6.0);
}
