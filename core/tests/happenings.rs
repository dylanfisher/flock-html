use flock_core::happenings::{Happenings, Troubles};
use flock_core::mood::Mood;
use flock_core::run::{Request, Run};

const MOODS: [(f32, f32); 5] = [
    (0.0, 0.0),
    (0.35, 0.15),
    (0.5, 0.5),
    (0.55, 1.0),
    (1.0, 1.0),
];

fn mood((energy, division): (f32, f32)) -> Mood {
    Mood { energy, division }
}

fn run(seed: u32, mood: Mood, minutes: usize) -> Vec<Happenings> {
    let mut troubles = Troubles::new(seed);
    troubles.heed(mood);
    (0..minutes * 60 * 30)
        .map(|_| troubles.step(1.0 / 30.0, mood))
        .collect()
}

/// The share of the time that the flock is split, that waves roll and that a predator hunts.
fn shares(run: &[Happenings]) -> [f32; 3] {
    let share = |felt: fn(&Happenings) -> f32| {
        run.iter().filter(|now| felt(now) > 0.3).count() as f32 / run.len() as f32
    };
    [
        share(|now| now.strengths[0]),
        share(|now| now.strengths[1]),
        share(|now| now.predators[0][3]),
    ]
}

#[test]
fn each_corner_of_the_pad_has_its_own_behavior() {
    let [split, wave, predator] = shares(&run(1, mood((0.0, 0.0)), 20));
    assert_eq!([split, wave, predator], [0.0; 3]);
    let [split, wave, predator] = shares(&run(1, mood((0.35, 0.0)), 20));
    assert!(split == 0.0 && wave > 0.9 && predator == 0.0);
    let [split, _, predator] = shares(&run(1, mood((0.2, 1.0)), 20));
    assert!(split > 0.9 && predator == 0.0);
    let [split, _, predator] = shares(&run(1, mood((1.0, 0.0)), 20));
    assert!(split == 0.0 && predator > 0.9);
}

#[test]
fn the_middle_has_some_of_everything() {
    for seed in 1..=10 {
        for share in shares(&run(seed, mood((0.5, 0.42)), 30)) {
            assert!((0.1..0.95).contains(&share), "seed {seed}: {share}");
        }
    }
}

#[test]
fn nothing_that_can_be_felt_jumps() {
    for at in MOODS {
        for pair in run(3, mood(at), 30).windows(2) {
            let (last, next) = (&pair[0], &pair[1]);
            for kind in 0..2 {
                assert!((next.strengths[kind] - last.strengths[kind]).abs() < 0.03);
            }
            let bodies = |now: &Happenings| [&now.predators[..], &now.groups[..]].concat();
            for (a, b) in bodies(last).iter().zip(bodies(next)) {
                if a[3] > 0.0 && b[3] > 0.0 {
                    let moved = a.iter().zip(b).map(|(a, b)| (a - b).abs());
                    assert!(moved.fold(0.0, f32::max) < 0.05, "{a:?} to {b:?}");
                }
            }
        }
    }
}

#[test]
fn everyone_stays_in_reach_and_the_smaller_flocks_keep_apart() {
    for at in MOODS {
        let run = run(4, mood(at), 30);
        for now in &run[600..] {
            for body in now
                .predators
                .iter()
                .chain(&now.groups)
                .filter(|body| body[3] > 0.0)
            {
                let far = body[..3].iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!(
                    far < 1.7,
                    "{far} from the center in mood {at:?}: {body:?}, {:?}",
                    now.predators
                );
            }
        }
        let gaps = run[600..].iter().map(|now| {
            let [a, b] = [now.groups[0], now.groups[1]];
            (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
        });
        let mean = gaps.sum::<f32>() / (run.len() - 600) as f32;
        assert!(mean > 0.6, "{mean} apart in mood {at:?}");
    }
}

#[test]
fn a_new_mood_shows_within_seconds() {
    let mut troubles = Troubles::new(2);
    let (calm, wild) = (mood((0.0, 0.0)), mood((1.0, 1.0)));
    troubles.step(30.0, calm);
    troubles.heed(wild);
    let now = troubles.step(5.0, wild);
    assert!(now.strengths[0] > 0.9 && now.predators.iter().all(|predator| predator[3] > 0.9));
}

#[test]
fn a_run_shows_the_mood_it_was_given() {
    let mut run = Run::new(2, 2);
    run.set_mood(mood((1.0, 1.0)));
    for _ in 0..300 {
        run.step(Request {
            dt: 1.0 / 30.0,
            moves: true,
            width: 320.0,
            height: 200.0,
            slices: 1,
        });
    }
    assert!(run.glance.split > 0.9 && run.glance.predator > 0.9);
}
