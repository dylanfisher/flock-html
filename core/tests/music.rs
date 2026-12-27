use std::f32::consts::TAU;

use flock_core::director::Director;
use flock_core::hearing::{Heard, Hearing, WINDOW};
use flock_core::score::{Score, ScoreReader};
use flock_core::seeded_random::SeededRandom;

const RATE: f32 = 48_000.0;
const FRAME: usize = 800;

/// A made-up track at `tempo` beats a minute: each part is its seconds and whether the kick and
/// bass play. Pads and hats play throughout.
fn track(tempo: f32, parts: &[(f32, bool)]) -> Vec<f32> {
    let mut random = SeededRandom::new(1);
    let mut samples = Vec::new();
    for &(seconds, is_full) in parts {
        for _ in 0..(seconds * RATE) as usize {
            let t = samples.len() as f32 / RATE;
            let beat = 60.0 / tempo;
            let since = t % beat;
            let hat = (random.draw() - 0.5) * (-((t + beat / 2.0) % beat) * 60.0).exp();
            let mut sample = 0.05 * (TAU * 440.0 * t).sin() + 0.1 * hat;
            if is_full {
                sample += 0.6 * (TAU * 55.0 * since).sin() * (-since * 14.0).exp();
                sample += 0.06 * (TAU * 80.0 * t).sin();
            }
            samples.push(sample);
        }
    }
    samples
}

fn score(samples: &[f32]) -> Score {
    let mut reader = ScoreReader::new(RATE);
    // Parts of an odd length, as the cuts between them must not matter.
    for part in samples.chunks(77_777) {
        reader.read(part);
    }
    reader.finish()
}

fn heard(samples: &[f32]) -> Vec<Heard> {
    let mut hearing = Hearing::default();
    (WINDOW..samples.len())
        .step_by(FRAME)
        .map(|end| hearing.hear(&samples[end - WINDOW..end], RATE, 1.0 / 60.0))
        .collect()
}

#[test]
fn each_kick_is_heard_once_and_on_time() {
    let samples = track(120.0, &[(20.0, true)]);
    let heard = heard(&samples);
    let kicks: Vec<f32> = (1..heard.len())
        .filter(|&i| heard[i].kick > heard[i - 1].kick)
        .map(|i| (WINDOW + i * FRAME) as f32 / RATE)
        .filter(|&t| t > 2.0)
        .collect();
    assert!((35..=37).contains(&kicks.len()), "{} kicks", kicks.len());
    for kick in kicks {
        assert!(kick % 0.5 < 0.06, "a kick at {kick}");
    }
}

#[test]
fn a_quiet_source_is_heard_as_a_loud_one_and_silence_is_not() {
    let loud = track(120.0, &[(10.0, true)]);
    let quiet: Vec<f32> = loud.iter().map(|x| 0.1 * x).collect();
    for (a, b) in heard(&loud).iter().zip(heard(&quiet)) {
        assert!((a.level - b.level).abs() < 0.01 && (a.kick - b.kick).abs() < 0.01);
    }
    let silence = heard(&vec![0.0; 48_000]);
    assert!(silence.iter().all(|x| *x == Heard::default()));
}

#[test]
fn a_score_finds_the_tempo_and_the_beats() {
    for tempo in [90.0, 124.0, 150.0] {
        let score = score(&track(tempo, &[(40.0, true)]));
        let found = 60.0 / score.beat;
        assert!((found - tempo).abs() < 1.0, "{found} for {tempo}");
        let gap = 60.0 / tempo;
        let near = |beat: &&f32| (**beat % gap).min(gap - **beat % gap) < 0.05;
        let on_time = score.beats.iter().filter(near).count();
        assert!(on_time * 10 > score.beats.len() * 9);
    }
}

#[test]
fn a_score_finds_the_breakdown_and_the_drop() {
    let score = score(&track(120.0, &[(32.0, true), (24.0, false), (32.0, true)]));
    let starts: Vec<f32> = score.sections.iter().map(|x| x.start).collect();
    assert_eq!(starts.len(), 3, "{:?}", score.sections);
    assert!((starts[1] - 32.0).abs() < 0.6 && (starts[2] - 56.0).abs() < 0.2);
    let [first, breakdown, drop] = score.sections[..] else {
        panic!()
    };
    assert!(breakdown.energy < 0.2 && drop.energy > 0.8);
    assert!(drop.drop > 0.5 && first.drop == 0.0 && breakdown.drop == 0.0);
}

#[test]
fn short_and_silent_tracks_have_one_section() {
    for samples in [vec![], vec![0.0; 100], vec![0.0; 48_000 * 30]] {
        assert_eq!(score(&samples).sections.len(), 1);
    }
}

#[test]
fn with_a_score_the_flock_gathers_before_the_drop_and_bursts_on_it() {
    let samples = track(120.0, &[(32.0, true), (24.0, false), (32.0, true)]);
    let score = score(&samples);
    let mut director = Director::new(1);
    let (mut gathered, mut burst_at, mut turns) = (0.0, None, Vec::new());
    for (i, heard) in heard(&samples).into_iter().enumerate() {
        let t = (WINDOW + i * FRAME) as f32 / RATE;
        let now = director.step(1.0 / 60.0, Some(heard), Some(score.place(t)));
        if (55.5..55.9).contains(&t) {
            gathered = now.gather;
        }
        if now.burst > 0.5 && burst_at.is_none() {
            burst_at = Some(t);
        }
        if now.turns {
            turns.push(t);
        }
        assert!(now.gather == 0.0 || t > 47.0);
    }
    assert!(gathered > 0.7, "gathered {gathered}");
    assert!((burst_at.unwrap() - 56.0).abs() < 0.2);
    // Four seconds ahead of the breakdown, and on the drop.
    assert!(turns.len() == 2 && (turns[0] - 28.0).abs() < 0.7 && (turns[1] - 56.0).abs() < 0.2);
}

#[test]
fn by_ear_alone_the_drop_bursts_soon_after_it_lands() {
    let samples = track(120.0, &[(32.0, true), (24.0, false), (16.0, true)]);
    let mut director = Director::new(1);
    let burst_at = heard(&samples)
        .into_iter()
        .position(|heard| director.step(1.0 / 60.0, Some(heard), None).burst > 0.5);
    let t = (WINDOW + burst_at.unwrap() * FRAME) as f32 / RATE;
    assert!((56.0..58.5).contains(&t), "at {t}");
}

#[test]
fn without_music_there_is_no_direction() {
    let mut director = Director::new(1);
    let direction = director.step(1.0 / 60.0, None, None);
    assert!(direction.energy == 0.0 && direction.heard == Heard::default() && !direction.turns);
}
