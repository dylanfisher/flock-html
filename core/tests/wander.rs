mod fields;

use fields::{Field, fields};
use flock_core::director::Director;
use flock_core::mood::Mood;
use flock_core::picture::Picture;
use flock_core::wander::Wander;

/// Steps `wander` on for `seconds` and checks every field of every frame.
fn expect_smooth(wander: &mut Wander, seconds: f64, dt: f64) {
    let fields = fields();
    let mut last = wander.step(dt, Mood::RESTING);
    for frame in 0..(seconds / dt) as usize {
        let next = wander.step(dt, Mood::RESTING);
        for field in &fields {
            let value = (field.value)(&next);
            let change = field.change(&last, &next);
            // A few of the largest f32's steps, so rounding can't fail a short frame.
            let most = field.most_per_second * dt as f32 + 4.0 * f32::EPSILON * field.range.end();
            assert!(
                field.range.contains(&value) && change.abs() <= most,
                "{} is {value} after a change of {change}, frame {frame}",
                field.name
            );
        }
        last = next;
    }
}

fn pictures(count: usize, every: f64, seed: u32, dt: f64) -> Vec<Picture> {
    let mut wander = Wander::new(seed);
    let steps = (every / dt).round() as usize;
    (0..count)
        .map(|_| {
            for _ in 1..steps {
                wander.step(dt, Mood::RESTING);
            }
            wander.step(dt, Mood::RESTING)
        })
        .collect()
}

fn field(name: &str) -> Field {
    let found = fields().into_iter().find(|field| field.name == name);
    found.expect("a field of that name")
}

#[test]
fn nothing_jumps_or_leaves_its_range() {
    for seed in [1, 2] {
        expect_smooth(&mut Wander::new(seed), 4.0 * 3600.0, 0.1);
    }
}

#[test]
fn a_day_later_it_is_as_smooth_as_at_the_start() {
    let mut wander = Wander::new(9);
    expect_smooth(&mut wander, 300.0, 1.0 / 60.0);
    for _ in 0..24 * 3600 * 4 {
        wander.step(0.25, Mood::RESTING);
    }
    expect_smooth(&mut wander, 300.0, 1.0 / 60.0);
}

#[test]
fn a_seed_repeats_its_run_and_another_seed_differs() {
    let first = pictures(60, 60.0, 7, 0.1);
    assert_eq!(first, pictures(60, 60.0, 7, 0.1));
    let other = pictures(60, 60.0, 8, 0.1);
    let hue = field("base_hue");
    let apart = |far: fn(&Field, &Picture, &Picture) -> bool| {
        let pairs = first.iter().zip(&other);
        pairs.filter(|(a, b)| far(&hue, a, b)).count()
    };
    assert!(apart(|_, a, b| (a.spread - b.spread).abs() > 0.05) > 15);
    assert!(apart(|hue, a, b| hue.change(a, b).abs() > 0.05) > 30);
}

#[test]
fn the_frame_rate_does_not_change_the_picture() {
    let fast = pictures(120, 10.0, 4, 1.0 / 60.0);
    let slow = pictures(120, 10.0, 4, 1.0 / 30.0);
    // The orbit and the hue add up their speed frame by frame, which differs this little.
    for field in fields() {
        for (a, b) in fast.iter().zip(&slow) {
            assert!(field.change(a, b).abs() < 1e-3, "{}", field.name);
        }
    }
}

#[test]
fn hiding_the_tab_does_not_jump_the_picture() {
    let mut hidden = Wander::new(6);
    for _ in 0..1000 {
        hidden.step(0.1, Mood::RESTING);
    }
    let mut shown = hidden.clone();
    assert_eq!(
        hidden.step(8.0 * 3600.0, Mood::RESTING),
        shown.step(Wander::LONGEST_STEP, Mood::RESTING)
    );
}

#[test]
fn a_clock_that_steps_back_holds_the_picture() {
    let mut wander = Wander::new(6);
    let last = wander.step(0.1, Mood::RESTING);
    assert_eq!(wander.step(-5.0, Mood::RESTING), last);
}

#[test]
fn the_hue_goes_round_in_tens_of_minutes() {
    let hue = field("base_hue");
    let run = pictures(24 * 60, 60.0, 3, 0.25);
    let changes: Vec<f32> = run
        .windows(2)
        .map(|pair| hue.change(&pair[0], &pair[1]).abs())
        .collect();
    let minutes_per_turn = changes.len() as f32 / changes.iter().sum::<f32>();
    assert!((15.0..=40.0).contains(&minutes_per_turn));
}

#[test]
fn the_orbit_goes_both_ways() {
    let azimuth = field("camera_azimuth");
    let run = pictures(6 * 60, 60.0, 3, 0.25);
    let mut turns = run
        .windows(2)
        .map(|pair| azimuth.change(&pair[0], &pair[1]));
    assert!(turns.clone().any(|turn| turn > 0.5));
    assert!(turns.any(|turn| turn < -0.5));
}

#[test]
fn skipping_eases_to_another_rest_with_no_jump() {
    let mut wander = Wander::new(3);
    let before = wander.step(1.0 / 60.0, Mood::RESTING);
    wander.skip(Director::TURN_SECONDS);
    expect_smooth(&mut wander, 100.0, 1.0 / 60.0);
    // Every rest's palette differs from the last one's.
    assert_ne!(
        wander.step(1.0 / 60.0, Mood::RESTING).palette,
        before.palette
    );
}
