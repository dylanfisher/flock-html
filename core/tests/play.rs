use flock_core::mood::Mood;
use flock_core::play::{Part, Play};
use flock_core::run::{Request, Run};
use flock_core::uniforms::Uniforms;

const DT: f64 = 1.0 / 60.0;

/// A calm run that has come up from black.
fn calm() -> Run {
    let mut run = Run::new(3, 3);
    run.set_mood(Mood {
        energy: 0.0,
        division: 0.0,
    });
    step(&mut run, 6.0);
    run
}

fn step(run: &mut Run, seconds: f64) -> Uniforms {
    for _ in 0..(seconds / DT).round() as usize {
        run.step(Request {
            dt: DT,
            moves: true,
            width: 320.0,
            height: 200.0,
            slices: 1,
        });
    }
    run.uniforms
}

fn tap(run: &mut Run, part: Part) {
    run.play(part, true);
    run.play(part, false);
}

#[test]
fn every_part_is_at_its_own_place() {
    for (index, part) in Part::ALL.into_iter().enumerate() {
        assert_eq!(part as usize, index);
    }
}

#[test]
fn every_part_changes_the_next_frames_even_when_only_tapped() {
    for part in Part::ALL {
        let (mut played, mut left) = (calm(), calm());
        if part == Part::Follow {
            played.fly(true);
            left.fly(true);
        }
        tap(&mut played, part);
        let [played, left] = [&mut played, &mut left].map(|run| {
            let after = step(run, 0.1);
            (
                after.happenings,
                after.stack_low,
                after.speed,
                after.frame,
                after.steer,
            )
        });
        assert_ne!(played, left, "{part:?}");
    }
}

#[test]
fn hits_die_away_and_can_be_drummed() {
    let mut play = Play::default();
    for _ in 0..8 {
        play.press(Part::Kick, true);
        assert!(play.level(Part::Kick) > 1.5);
        // Held or not, a hit doesn't last.
        for _ in 0..8 {
            play.step(DT);
        }
        assert!(play.level(Part::Kick) < 1.0);
        play.press(Part::Kick, false);
    }
}

#[test]
fn a_hold_lasts_as_long_as_its_key_is_down() {
    let mut run = calm();
    let usual = step(&mut run, DT).stack_low[3];
    run.play(Part::Dark, true);
    assert!(step(&mut run, 2.0).stack_low[3] < 0.05 * usual);
    run.play(Part::Dark, false);
    assert!(step(&mut run, 1.0).stack_low[3] > 0.8 * usual);

    run.play(Part::Slow, true);
    assert!(step(&mut run, 2.0).frame[2] < 0.15 * DT as f32);
}

#[test]
fn colors_played_together_mix() {
    let mut play = Play::default();
    assert_eq!(play.wash()[3], 0.0);
    play.press(Part::Red, true);
    let [r, g, b, most] = play.wash();
    assert!(r > 4.0 * g && r > 4.0 * b && most > 0.8);
    play.press(Part::Blue, true);
    let [r, _, b, _] = play.wash();
    assert!(r > 0.3 && b > 0.3);
}

#[test]
fn a_longer_squeeze_lets_go_harder() {
    let burst = |seconds: f64| {
        let mut play = Play::default();
        play.press(Part::Squeeze, true);
        for _ in 0..(seconds / DT) as usize {
            play.step(DT);
        }
        assert_eq!(play.level(Part::Burst), 0.0);
        play.press(Part::Squeeze, false);
        play.level(Part::Burst)
    };
    assert!(burst(2.0) > 0.85 && burst(0.1) < 0.7);
}

#[test]
fn a_big_change_is_taken_back_by_its_own_key() {
    let mut run = calm();
    tap(&mut run, Part::Split);
    step(&mut run, 4.0);
    assert!(run.glance.split > 0.9);
    // Another way to split changes how, and the same one joins it again.
    tap(&mut run, Part::Scatter);
    let groups = step(&mut run, 4.0).happenings.groups;
    assert!(run.glance.split > 0.9 && groups.iter().all(|x| x[3] > 0.0));
    tap(&mut run, Part::Scatter);
    step(&mut run, 4.0);
    assert_eq!(run.glance.split, 0.0);

    tap(&mut run, Part::Hunt);
    step(&mut run, 4.0);
    assert!(run.glance.predator > 0.5);
    tap(&mut run, Part::Hunt);
    step(&mut run, 4.0);
    assert_eq!(run.glance.predator, 0.0);
}
