use flock_core::mood::Mood;
use flock_core::picture::Picture;
use flock_core::pilot::{Keys, Pilot, eye, heading, view};
use flock_core::play::Part;
use flock_core::run::{Request, Run};
use flock_core::vector::{Vec3, added, dot, scaled};
use flock_core::wander::Wander;

const DT: f64 = 1.0 / 60.0;

const FORWARD: Keys = Keys {
    forward: 1.0,
    right: 0.0,
    up: 0.0,
    is_boosted: false,
};

/// Flies `seconds` with `keys` held and gives every frame's picture.
fn fly(pilot: &mut Pilot, wander: &mut Wander, keys: Keys, seconds: f64) -> Vec<Picture> {
    (0..(seconds / DT) as usize)
        .map(|_| {
            let mut picture = wander.step(DT, Mood::RESTING);
            pilot.step(DT, keys, [0.0; 3], &mut picture);
            picture
        })
        .collect()
}

fn started() -> (Pilot, Wander) {
    let (mut pilot, mut wander) = (Pilot::default(), Wander::new(4));
    fly(&mut pilot, &mut wander, Keys::default(), 1.0);
    pilot.take();
    (pilot, wander)
}

/// How far apart two points are.
fn gap(a: Vec3, b: Vec3) -> f32 {
    let off = added(a, scaled(b, -1.0));
    dot(off, off).sqrt()
}

fn back(picture: &Picture) -> Vec3 {
    let [azimuth, elevation] = view(picture);
    heading(azimuth, elevation)
}

/// 1 where the camera looks straight at the middle, and -1 where straight away from it.
fn facing(picture: &Picture) -> f32 {
    let eye = eye(picture);
    dot(back(picture), eye) / dot(eye, eye).sqrt()
}

#[test]
fn until_it_flies_the_camera_goes_its_own_way() {
    let (mut pilot, mut wander, mut own) = (Pilot::default(), Wander::new(4), Wander::new(4));
    for picture in fly(&mut pilot, &mut wander, FORWARD, 5.0) {
        assert_eq!(picture, own.step(DT, Mood::RESTING));
    }
}

#[test]
fn held_forward_goes_through_the_middle_and_looks_back() {
    let (mut pilot, mut wander) = started();
    let flight = fly(&mut pilot, &mut wander, FORWARD, 9.0);
    let (from, to) = (eye(&flight[0]), eye(flight.last().unwrap()));
    let sides = dot(from, to) / (dot(from, from) * dot(to, to)).sqrt();
    assert!(sides < -0.99, "it isn't on the other side: {sides}");
    assert!(facing(&flight[0]) > 0.99 && facing(flight.last().unwrap()) > 0.99);
    // It goes in face first, and just past the middle still looks the way it goes.
    let nearest = flight
        .iter()
        .position(|x| x.camera_turn != 0.0)
        .expect("it never reached the middle");
    assert!(facing(&flight[nearest + 3]) < -0.9);

    // A new press comes back in.
    fly(&mut pilot, &mut wander, Keys::default(), 2.0);
    let again = fly(&mut pilot, &mut wander, FORWARD, 1.0);
    assert!(again.last().unwrap().camera_distance < again[0].camera_distance - 0.2);
}

#[test]
fn neither_the_camera_nor_the_view_ever_jumps() {
    let (mut pilot, mut wander) = started();
    let boosted = Keys {
        is_boosted: true,
        right: 0.4,
        up: 0.3,
        ..FORWARD
    };
    let back_out = Keys {
        forward: -1.0,
        ..boosted
    };
    let mut flight = Vec::new();
    for keys in [
        FORWARD,
        boosted,
        Keys::default(),
        boosted,
        back_out,
        boosted,
    ] {
        flight.extend(fly(&mut pilot, &mut wander, keys, 5.0));
    }
    pilot.leave(3.0);
    flight.extend(fly(&mut pilot, &mut wander, Keys::default(), 5.0));
    for pair in flight.windows(2) {
        let moved = gap(eye(&pair[0]), eye(&pair[1]));
        let turned = gap(back(&pair[0]), back(&pair[1]));
        assert!(moved < 0.13 && turned < 0.13, "{moved} and {turned}");
        assert!(gap(eye(&pair[1]), [0.0; 3]) < 4.6);
    }
    assert!(pilot.is_idle());
}

#[test]
fn a_held_boost_builds_up_speed() {
    let turned = |is_boosted| {
        let (mut pilot, mut wander) = started();
        let keys = Keys {
            forward: 0.0,
            right: 1.0,
            up: 0.0,
            is_boosted,
        };
        let flight = fly(&mut pilot, &mut wander, keys, 6.0);
        let round = |from: usize| gap(eye(&flight[from]), eye(&flight[from + 6]));
        [round(60), round(350)]
    };
    let ([slow, still_slow], [first, last]) = (turned(false), turned(true));
    assert!((still_slow / slow - 1.0).abs() < 0.1);
    assert!(last > 2.0 * first && last > 4.0 * slow);
}

fn step(run: &mut Run, seconds: f64, moves: bool) {
    for _ in 0..(seconds / DT) as usize {
        run.step(Request {
            dt: DT,
            moves,
            width: 320.0,
            height: 200.0,
            slices: 1,
        });
    }
}

#[test]
fn a_viewer_can_fly_round_a_paused_flock() {
    let mut run = Run::new(3, 3);
    step(&mut run, 5.0, false);
    assert!(run.is_still());
    run.fly(true);
    run.hold(FORWARD);
    let before = run.uniforms.view_projection;
    step(&mut run, 1.0, false);
    assert!(!run.is_still() && run.uniforms.view_projection != before);
    run.fly(false);
    step(&mut run, 4.0, false);
    assert!(run.is_still());
}

/// Steps a run and gives how far the camera moved in the quickest of the frames.
fn quickest(run: &mut Run, seconds: f64) -> f32 {
    let eye = |run: &Run| {
        let [x, y, z, _] = run.uniforms.happenings.handled.eye;
        [x, y, z]
    };
    let mut last = eye(run);
    let mut most: f32 = 0.0;
    for _ in 0..(seconds / DT) as usize {
        run.step(Request {
            dt: DT,
            moves: true,
            width: 1600.0,
            height: 900.0,
            slices: 1,
        });
        most = most.max(gap(eye(run), last));
        last = eye(run);
    }
    most
}

fn far(run: &Run) -> f32 {
    let [x, y, z, _] = run.uniforms.happenings.handled.eye;
    gap([x, y, z], [0.0; 3])
}

#[test]
fn a_moved_camera_goes_back_very_slowly_after_five_seconds() {
    let mut run = Run::new(3, 3);
    quickest(&mut run, 1.0);
    let own = far(&run);
    run.zoom(0.6);
    quickest(&mut run, 1.0);
    assert!(far(&run) > 1.7 * own);
    quickest(&mut run, 3.8);
    assert_eq!(run.glance.is_flown, 1.0);
    quickest(&mut run, 0.4);
    assert_eq!(run.glance.is_flown, 0.0);
    let away = far(&run);
    assert!(quickest(&mut run, 1.0) < 0.003, "it starts too fast");
    assert!(far(&run) > 0.97 * away);
    assert!(quickest(&mut run, 12.0) < 0.01);
    assert!((far(&run) - own).abs() < 0.2);
}

#[test]
fn playing_or_a_camera_that_was_taken_on_purpose_keeps_it_there() {
    let mut run = Run::new(3, 3);
    run.zoom(0.6);
    for _ in 0..4 {
        quickest(&mut run, 4.0);
        run.play(Part::Kick, true);
    }
    assert_eq!(run.glance.is_flown, 1.0);
    run.fly(true);
    run.zoom(-0.3);
    quickest(&mut run, 20.0);
    assert_eq!(run.glance.is_flown, 1.0);
}

#[test]
fn a_camera_taken_on_its_way_back_does_not_jump() {
    let mut run = Run::new(3, 3);
    quickest(&mut run, 1.0);
    run.zoom(0.8);
    quickest(&mut run, 11.0);
    run.zoom(0.001);
    assert!(quickest(&mut run, 0.5) < 0.01);
}

#[test]
fn a_zoom_stops_short_of_the_middle_and_the_end() {
    let mut run = Run::new(3, 3);
    for (way, least, most) in [(-0.5, 0.2, 0.3), (0.5, 4.3, 4.6)] {
        for _ in 0..20 {
            run.zoom(way);
            quickest(&mut run, 0.2);
        }
        assert!((least..most).contains(&far(&run)), "{}", far(&run));
    }
}
