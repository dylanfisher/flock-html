use flock_core::glance::Glance;
use flock_core::mood::Mood;
use flock_core::run::{Request, Run};

type Bar = fn(&Glance) -> f32;

/// The glances of `hours` of a run, one a quarter of a second.
fn glances(seed: u32, hours: f64) -> Vec<Glance> {
    let mut run = Run::new(seed, seed);
    let moods = [0.0, 0.5, 1.0].map(|energy| Mood {
        energy,
        division: 0.5,
    });
    (0..(hours * 3600.0 * 4.0) as usize)
        .map(|step| {
            // Another mood every ten minutes.
            if step % 2400 == 0 {
                run.set_mood(moods[step / 2400 % 3]);
            }
            run.step(Request {
                dt: 0.25,
                moves: true,
                width: 320.0,
                height: 200.0,
                slices: 1,
            });
            run.glance
        })
        .collect()
}

#[test]
fn every_bar_uses_most_of_its_length() {
    let glances = glances(3, 12.0);
    let bars: [(&str, Bar); 5] = [
        ("spread", |x| x.spread),
        ("speed", |x| x.speed),
        ("wind", |x| x.wind),
        ("streaks", |x| x.streaks),
        ("closeness", |x| x.closeness),
    ];
    for (name, bar) in bars {
        let low = glances.iter().map(bar).fold(1.0, f32::min);
        let high = glances.iter().map(bar).fold(0.0, f32::max);
        assert!((0.0..0.25).contains(&low), "{name} never falls below {low}");
        assert!((0.75..=1.0).contains(&high), "{name} never passes {high}");
    }
}

#[test]
fn the_colors_can_be_shown_and_never_jump() {
    let glances = glances(3, 4.0);
    for pair in glances.windows(2) {
        let (last, next) = (pair[0].colors.as_flattened(), pair[1].colors.as_flattened());
        for (a, b) in last.iter().zip(next) {
            assert!(
                (0.0..=1.0).contains(b) && (a - b).abs() < 0.15,
                "{a} to {b}"
            );
        }
    }
}

#[test]
fn a_change_names_the_shape_it_comes_from() {
    let glances = glances(3, 4.0);
    let changes: Vec<_> = glances
        .windows(2)
        .filter(|pair| pair[0].shape != pair[1].shape)
        .collect();
    assert!(changes.len() > 20);
    for pair in changes {
        assert_eq!(pair[1].last_shape, pair[0].shape);
        assert!(pair[1].share < 0.01);
    }
}
