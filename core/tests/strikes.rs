use flock_core::strikes::{Strikes, Struck};

const DT: f32 = 1.0 / 60.0;
const KICK: [f32; 3] = [1.0, 0.0, 0.0];
const SNARE: [f32; 3] = [0.0, 1.0, 0.0];
const HAT: [f32; 3] = [0.0, 0.0, 1.0];

/// What follows one hit in a second and a half.
fn after(hit: [f32; 3]) -> Vec<Struck> {
    let mut strikes = Strikes::new(1);
    (0..90)
        .map(|i| {
            let fall = (-i as f32 * DT / 0.2).exp();
            strikes.step(DT, DT, hit.map(|x| x * fall), [0.0; 3])
        })
        .collect()
}

#[test]
fn without_a_hit_nothing_happens_and_after_one_all_is_as_before() {
    let mut strikes = Strikes::new(1);
    assert_eq!(strikes.step(DT, DT, [0.0; 3], [0.0; 3]), Struck::default());
    for hit in [KICK, SNARE, HAT] {
        let run = after(hit);
        assert!(run[0] != Struck::default());
        assert_eq!(run[89], Struck::default());
    }
}

#[test]
fn a_kick_goes_out_as_a_wave_and_strikes_at_once() {
    let run = after(KICK);
    let fronts: Vec<f32> = run
        .iter()
        .flat_map(|x| x.waves)
        .filter(|x| x[1] > 0.0)
        .map(|x| x[0])
        .collect();
    assert!(fronts.is_sorted() && fronts[0] < 0.1 && *fronts.last().unwrap() > 1.5);
    let hardest = (0..90).max_by(|&a, &b| run[a].kick[1].total_cmp(&run[b].kick[1]));
    assert!(hardest.unwrap() < 3);
    assert!(run.iter().any(|x| x.flash_sizes != [0.0; 4]));
}

#[test]
fn a_kick_and_a_hat_take_back_the_way_they_threw_a_particle() {
    for hit in [KICK, HAT] {
        let (mut speed, mut place, mut farthest) = (0.0, 0.0, 0.0_f32);
        for struck in after(hit) {
            speed += (struck.kick[0] + struck.hats[0][0] + struck.hats[1][0]) * DT;
            place += speed * DT;
            farthest = farthest.max(place);
        }
        assert!(speed.abs() < 1e-3, "still moves at {speed}");
        assert!(place.abs() < 0.3 * farthest, "{place} of {farthest}");
    }
}

#[test]
fn each_snare_throws_the_other_way() {
    let mut strikes = Strikes::new(1);
    let mut sides = Vec::new();
    for i in 0..240 {
        let level = (-((i % 60) as f32) * DT / 0.16).exp();
        // Hats between them don't count.
        let hat = if i % 20 == 5 { 1.0 } else { 0.0 };
        let struck = strikes.step(DT, DT, [0.0, level, hat], [0.0; 3]);
        if i % 60 == 0 {
            sides.push(struck.snare[3] % 2.0);
        }
    }
    assert!(sides.windows(2).all(|x| x[0] != x[1]), "{sides:?}");
}

#[test]
fn a_faint_hit_lights_no_flash_and_a_harder_one_does_more() {
    let half = after(KICK.map(|x| 0.5 * x));
    let whole = after(KICK);
    assert!(whole[2].kick[1] > 1.9 * half[2].kick[1]);
    let faint = after(KICK.map(|x| 0.08 * x));
    assert!(faint.iter().all(|x| x.flash_sizes == [0.0; 4]));
}

#[test]
fn a_hit_stays_as_it_is_while_the_flock_is_stopped() {
    let mut strikes = Strikes::new(1);
    let moving = strikes.step(DT, DT, SNARE, [0.0; 3]);
    let stopped = strikes.step(DT, 0.0, SNARE, [0.0; 3]);
    assert_eq!(stopped.snare[0], 0.0);
    assert_eq!(stopped.snare[1..], moving.snare[1..]);
    assert_eq!(stopped.flashes, moving.flashes);
}
