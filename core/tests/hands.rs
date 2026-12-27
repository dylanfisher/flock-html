use flock_core::camera::{under, view_projection};
use flock_core::mood::Mood;
use flock_core::picture::Picture;
use flock_core::run::{Request, Run};
use flock_core::wander::Wander;

use flock_core::happenings::Happenings;

const DT: f64 = 1.0 / 60.0;
const PHONE: (f32, f32) = (390.0, 844.0);

fn calm() -> Run {
    let mut run = Run::new(3, 3);
    run.set_mood(Mood {
        energy: 0.0,
        division: 0.0,
    });
    step(&mut run, 1.0);
    run
}

fn step(run: &mut Run, seconds: f64) -> Happenings {
    for _ in 0..(seconds / DT).round() as usize {
        run.step(Request {
            dt: DT,
            moves: true,
            width: PHONE.0,
            height: PHONE.1,
            slices: 1,
        });
    }
    run.uniforms.happenings
}

/// Moves fingers from one place each to another in `seconds`, and leaves them down.
fn drag(run: &mut Run, paths: &[([f32; 2], [f32; 2])], seconds: f64) -> Happenings {
    let frames = (seconds / DT) as usize;
    for frame in 0..=frames {
        let share = frame as f32 / frames as f32;
        for (index, (from, to)) in paths.iter().enumerate() {
            let at = std::array::from_fn(|i| from[i] + share * (to[i] - from[i]));
            run.touch(index, at, true);
        }
        step(run, DT);
    }
    run.uniforms.happenings
}

fn lift(run: &mut Run, count: usize) {
    for index in 0..count {
        run.touch(index, [0.0; 2], false);
    }
}

fn picture() -> Picture {
    Wander::new(4).step(5.0, Mood::RESTING)
}

#[test]
fn a_finger_is_over_the_place_it_moves() {
    let picture = picture();
    for aspect in [0.46, 1.0, 1.78] {
        for at in [[0.0, 0.0], [0.8, -0.3], [-0.5, 0.9]] {
            let [x, y, z] = under(&picture, aspect, at);
            let columns = view_projection(&picture, aspect);
            let clip: [f32; 4] = std::array::from_fn(|i| {
                columns[0][i] * x + columns[1][i] * y + columns[2][i] * z + columns[3][i]
            });
            for i in 0..2 {
                assert!(
                    (clip[i] / clip[3] - at[i]).abs() < 1e-3,
                    "{clip:?} for {at:?}"
                );
            }
        }
    }
}

#[test]
fn without_hands_nothing_is_handled() {
    let handled = step(&mut calm(), 0.1).handled;
    assert!(handled.moves.iter().all(|x| *x == [0.0; 4]) && handled.lean == [0.0; 4]);
}

#[test]
fn a_finger_that_rests_gathers_the_flock_and_springs_it_open_when_lifted() {
    let mut run = calm();
    run.touch(0, [0.2, 0.2], true);
    assert!(step(&mut run, 2.0).handled.places[0][3] > 0.9);
    lift(&mut run, 1);
    assert!(step(&mut run, DT).handled.places[0][3] < -1.0);
    step(&mut run, 2.0);
    assert_eq!(run.uniforms.happenings.handled.moves[0][3], 0.0);
}

#[test]
fn a_flick_flings_on_the_way_it_went_and_a_slow_drag_does_not() {
    let speed = |seconds: f64| {
        let mut run = calm();
        drag(&mut run, &[([-0.6, 0.0], [0.6, 0.0])], seconds);
        let place = run.uniforms.happenings.handled.places[0];
        run.touch(0, [0.6, 0.0], false);
        let after = step(&mut run, 0.2).handled.places[0];
        (0..3)
            .map(|i| (after[i] - place[i]).powi(2))
            .sum::<f32>()
            .sqrt()
    };
    assert!(speed(0.15) > 0.3);
    assert!(speed(3.0) < 0.05);
}

#[test]
fn a_tap_flashes_where_it_is_and_two_make_a_new_shape() {
    let mut run = calm();
    let tap = |run: &mut Run| {
        run.touch(0, [0.3, 0.4], true);
        step(run, 0.05);
        run.touch(0, [0.3, 0.4], false);
        step(run, 0.05)
    };
    let once = tap(&mut run);
    assert!(once.struck.flash_sizes.contains(&1.0));
    assert!(once.ripples.iter().all(|x| *x >= 2.0));
    assert!(tap(&mut run).ripples.iter().any(|x| *x < 1.0));
}

#[test]
fn a_pinch_squeezes_and_bursts_when_let_go() {
    let mut run = calm();
    let paths = [([-0.8, 0.3], [-0.1, 0.05]), ([0.8, -0.3], [0.1, -0.05])];
    assert!(drag(&mut run, &paths, 0.5).lift[3] > 0.8);
    assert_eq!(run.uniforms.happenings.music[3], 0.0);
    lift(&mut run, 2);
    assert!(step(&mut run, 0.1).music[3] > 0.7);
}

#[test]
fn two_fingers_pull_the_flock_in_two_and_a_pinch_joins_it() {
    let mut run = calm();
    drag(
        &mut run,
        &[([-0.2, 0.0], [-0.8, 0.0]), ([0.2, 0.0], [0.8, 0.0])],
        0.4,
    );
    lift(&mut run, 2);
    assert!(step(&mut run, 4.0).strengths[0] > 0.9);
    drag(
        &mut run,
        &[([-0.8, 0.0], [-0.2, 0.0]), ([0.8, 0.0], [0.2, 0.0])],
        0.4,
    );
    lift(&mut run, 2);
    assert_eq!(step(&mut run, 4.0).strengths[0], 0.0);
}

#[test]
fn two_fingers_twist_the_flock() {
    let mut run = calm();
    let still = drag(
        &mut run,
        &[([-0.6, 0.0], [-0.6, 0.0]), ([0.6, 0.0], [0.6, 0.0])],
        0.3,
    );
    assert!(still.music[..3].iter().all(|x| x.abs() < 1e-3));
    let twisted = drag(
        &mut run,
        &[([-0.6, 0.0], [-0.4, 0.25]), ([0.6, 0.0], [0.4, -0.25])],
        0.2,
    );
    assert!(twisted.music[..3].iter().any(|x| x.abs() > 0.2));
}

/// How far apart the cameras of two runs are.
fn apart(a: &Run, b: &Run) -> f32 {
    let eyes = [a, b].map(|x| x.uniforms.happenings.handled.eye);
    (0..3)
        .map(|i| (eyes[0][i] - eyes[1][i]).powi(2))
        .sum::<f32>()
        .sqrt()
}

const SLIDE: [([f32; 2], [f32; 2]); 3] = [
    ([-0.4, 0.0], [0.2, 0.0]),
    ([0.0, 0.0], [0.6, 0.0]),
    ([-0.2, 0.3], [0.4, 0.3]),
];

#[test]
fn only_three_fingers_turn_the_camera() {
    let mut left = calm();
    drag(&mut left, &[], 0.3);
    for count in [1, 2] {
        let mut run = calm();
        run.tip([1.0, 0.5]);
        drag(&mut run, &SLIDE[..count], 0.3);
        assert!(apart(&run, &left) < 1e-3, "{count} fingers");
    }
    let mut run = calm();
    drag(&mut run, &SLIDE, 0.3);
    assert!(apart(&run, &left) > 0.1);
}

#[test]
fn fingers_that_turned_the_camera_leave_the_flock_alone_until_all_are_lifted() {
    let mut run = calm();
    drag(&mut run, &SLIDE, 0.3);
    run.touch(2, [0.0; 2], false);
    run.touch(1, [0.0; 2], false);
    let handled = step(&mut run, 0.5).handled;
    assert!(handled.moves.iter().all(|x| *x == [0.0; 4]), "{handled:?}");
    run.touch(0, [0.0; 2], false);
    let after = step(&mut run, DT);
    assert!(after.handled.places.iter().all(|x| x[3] == 0.0));
    run.touch(0, [0.0; 2], true);
    assert!(step(&mut run, 0.5).handled.moves[0][3] > 0.5);
}

#[test]
fn a_tipped_screen_pours_the_flock_and_a_level_one_lets_it_back() {
    let mut run = calm();
    run.tip([1.0, 0.0]);
    let lean = step(&mut run, 1.0).handled.lean;
    assert!(lean[..3].iter().map(|x| x * x).sum::<f32>().sqrt() > 1.5);
    run.tip([0.0, 0.0]);
    assert!(step(&mut run, 2.0).handled.lean[3] < 0.01);
}

/// The least and the most of what `value` gives for the camera's place, over a minute.
fn range(run: &mut Run, value: impl Fn([f32; 4]) -> f32) -> (f32, f32) {
    (0..60).fold((f32::MAX, f32::MIN), |(least, most), _| {
        let x = value(step(run, 1.0).handled.eye);
        (least.min(x), most.max(x))
    })
}

#[test]
fn a_roaming_camera_goes_all_round_the_flock_and_in_close() {
    let far = |[x, y, z, _]: [f32; 4]| (x * x + y * y + z * z).sqrt();
    let mut run = calm();
    run.roam(true);
    let (left, right) = range(&mut run.clone(), |x| x[0] / far(x));
    assert!(left < -0.8 && right > 0.8, "{left} to {right}");
    let (nearest, farthest) = range(&mut run, far);
    assert!(
        farthest / nearest > 1.4 && nearest > 0.8,
        "{nearest} to {farthest}"
    );
}

#[test]
fn a_roaming_camera_never_jumps_and_waits_for_a_finger() {
    let mut run = calm();
    let mut last = step(&mut run, DT).handled.eye;
    let mut moved = |run: &mut Run, frames: usize| {
        let mut most: f32 = 0.0;
        for _ in 0..frames {
            let eye = step(run, DT).handled.eye;
            most = most.max(
                (0..3)
                    .map(|i| (eye[i] - last[i]).powi(2))
                    .sum::<f32>()
                    .sqrt(),
            );
            last = eye;
        }
        most
    };
    run.roam(true);
    let free = moved(&mut run, 1200);
    assert!(free > 0.002 && free < 0.03, "{free} a frame");
    run.touch(0, [0.0; 2], true);
    moved(&mut run, 300);
    assert!(moved(&mut run, 60) < 0.4 * free);
    run.touch(0, [0.0; 2], false);
    run.roam(false);
    assert!(moved(&mut run, 600) < 0.03);
}

#[test]
fn the_view_three_fingers_turn_to_stays_when_the_camera_is_the_viewers() {
    let mut run = calm();
    run.fly(true);
    drag(&mut run, &SLIDE, 0.3);
    lift(&mut run, 3);
    let before = step(&mut run, 0.5).handled.eye;
    let after = step(&mut run, 10.0).handled.eye;
    assert!(
        (0..3).all(|i| (before[i] - after[i]).abs() < 0.02),
        "{before:?} {after:?}"
    );
}

#[test]
fn a_view_turned_by_hand_stays_five_seconds_and_then_goes_back() {
    let mut run = calm();
    let mut left = run.clone();
    drag(&mut run, &SLIDE, 0.3);
    lift(&mut run, 3);
    drag(&mut left, &[], 0.3);
    let mut gap_after = |seconds: f64| {
        step(&mut run, seconds);
        step(&mut left, seconds);
        apart(&run, &left)
    };
    let turned = gap_after(0.1);
    assert!(gap_after(4.5) > 0.95 * turned);
    assert!(gap_after(2.0) > 0.8 * turned);
    assert!(gap_after(40.0) < 0.05 * turned);
}

#[test]
fn two_taps_within_one_frame_make_a_new_shape() {
    let mut run = calm();
    for is_down in [true, false, true, false] {
        run.touch(0, [0.3, 0.4], is_down);
    }
    assert!(step(&mut run, DT).ripples.iter().any(|x| *x < 1.0));
}
