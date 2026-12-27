use std::f32::consts::{PI, TAU};

use crate::picture::Picture;
use crate::vector::{Vec3, added, mix, scaled};

/// The keys the viewer holds, each way from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keys {
    /// In toward the focal point, or out from it.
    pub forward: f32,
    /// Round it, to the right.
    pub right: f32,
    /// Over it.
    pub up: f32,
    pub is_boosted: bool,
}

/// Where the camera is against the focal point, as `Picture` has it.
#[derive(Clone, Copy, Debug, Default)]
struct Orbit {
    azimuth: f32,
    elevation: f32,
    distance: f32,
}

/// Lets the viewer fly. The camera always belongs to a focal point: it goes round it, over it, and
/// in and out. Flown through the point, it goes on out the other side and turns round to look back
/// at where it came from, so the flock is never lost from sight.
#[derive(Clone, Default)]
pub struct Pilot {
    is_flying: bool,
    /// How much of the camera is the viewer's, 0 to 1.
    share: f32,
    orbit: Orbit,
    /// Units a second outward, and radians a second round and over.
    speed: [f32; 3],
    /// The way the held forward key goes: -1 in, and 1 out once it has gone through the middle.
    way: f32,
    /// Radians the view is still turned from the focal point, and how fast that changes.
    turn: f32,
    turn_speed: f32,
    /// What holding the boost has built up, 0 to 1.
    pub momentum: f32,
    focus: Vec3,
}

impl Pilot {
    const FARTHEST: f32 = 4.5;
    const STEEPEST: f32 = 1.35;
    /// Units a second without the boost, and how many times that at full momentum.
    const SPEED: f32 = 0.6;
    const BOOST: f32 = 6.0;
    const BOOST_SECONDS: f32 = 5.0;
    /// How long the camera takes to go back to its own way.
    const RETURN_SECONDS: f32 = 3.0;
    /// How quickly the view turns round, as the rate of a spring that doesn't overshoot.
    const TURN_RATE: f32 = 3.6;
    const LONGEST_STEP: f32 = 0.1;

    pub fn fly(&mut self, is_flying: bool) {
        self.is_flying = is_flying;
        self.way = 0.0;
    }

    pub fn is_flying(&self) -> bool {
        self.is_flying
    }

    /// Whether the camera is the picture's own again.
    pub fn is_idle(&self) -> bool {
        !self.is_flying && self.share == 0.0
    }

    /// Moves on by `dt` seconds and puts the camera where the viewer has flown it. `focus` is what
    /// it belongs to.
    pub fn step(&mut self, dt: f64, keys: Keys, focus: Vec3, picture: &mut Picture) {
        let own = Orbit {
            azimuth: picture.camera_azimuth,
            elevation: picture.camera_elevation,
            distance: picture.camera_distance,
        };
        if self.is_idle() {
            // Ready to take over from where the camera is.
            *self = Self {
                orbit: own,
                ..Self::default()
            };
            return;
        }
        let dt = (dt as f32).clamp(0.0, Self::LONGEST_STEP);
        // Its own orbit is the viewer's from the first moment, so only the way back is eased.
        self.share = if self.is_flying {
            1.0
        } else {
            (self.share - dt / Self::RETURN_SECONDS).max(0.0)
        };
        self.travel(
            dt,
            if self.is_flying {
                keys
            } else {
                Keys::default()
            },
        );
        let follow = 1.0 - (-dt / 0.9).exp();
        self.focus = std::array::from_fn(|i| mix(self.focus[i], focus[i], follow));

        let share = self.share * self.share * (3.0 - 2.0 * self.share);
        let across = (self.orbit.azimuth - own.azimuth + PI).rem_euclid(TAU) - PI;
        picture.camera_azimuth = own.azimuth + share * across;
        picture.camera_elevation = mix(own.elevation, self.orbit.elevation, share);
        picture.camera_distance = mix(own.distance, self.orbit.distance, share);
        picture.camera_turn = share * self.turn;
        picture.camera_focus = scaled(self.focus, share);
        // The picture's own middle drifts about the frame. The viewer's stays put.
        picture.center_across *= 1.0 - share;
        picture.center_up *= 1.0 - share;
    }

    fn travel(&mut self, dt: f32, keys: Keys) {
        let is_moving = keys.forward != 0.0 || keys.right != 0.0 || keys.up != 0.0;
        let gain = if keys.is_boosted && is_moving {
            dt / Self::BOOST_SECONDS
        } else {
            -dt / 1.5
        };
        self.momentum = (self.momentum + gain).clamp(0.0, 1.0);
        let fast = Self::SPEED * mix(1.0, Self::BOOST, self.momentum);

        // A new press goes in. One that is held goes on the way it went, through the middle.
        if keys.forward <= 0.0 {
            self.way = 0.0;
        } else if self.way == 0.0 {
            self.way = -1.0;
        }
        let outward = if keys.forward > 0.0 {
            self.way
        } else {
            -keys.forward
        };
        // As fast round as in, but no spin when close.
        let round = 1.2 * fast / self.orbit.distance.max(0.8);
        let wanted = [outward * fast, keys.right * round, keys.up * round];
        for (speed, wanted) in self.speed.iter_mut().zip(wanted) {
            // Quick to answer, and the more momentum there is the longer it coasts.
            let seconds = if wanted == 0.0 {
                0.35 + 1.4 * self.momentum
            } else {
                0.3
            };
            *speed += (wanted - *speed) * (1.0 - (-dt / seconds).exp());
        }

        let orbit = &mut self.orbit;
        orbit.azimuth = (orbit.azimuth + self.speed[1] * dt) % TAU;
        orbit.elevation += self.speed[2] * dt;
        if orbit.elevation.abs() > Self::STEEPEST {
            orbit.elevation = orbit.elevation.clamp(-Self::STEEPEST, Self::STEEPEST);
            self.speed[2] = 0.0;
        }
        // Slower the nearer the end is, so it isn't run into.
        let room = ((Self::FARTHEST - orbit.distance) / 0.8).clamp(0.0, 1.0);
        orbit.distance += self.speed[0].min(self.speed[0] * room) * dt;
        if orbit.distance < 0.0 {
            // Through the middle: the same place and view, told from the other side.
            orbit.distance = -orbit.distance;
            orbit.azimuth += PI;
            orbit.elevation = -orbit.elevation;
            self.speed[0] = -self.speed[0];
            self.speed[2] = -self.speed[2];
            self.way = -self.way;
            self.turn += if self.turn > 0.0 { -PI } else { PI };
        }

        let pull = Self::TURN_RATE * Self::TURN_RATE * self.turn;
        self.turn_speed -= (pull + 2.0 * Self::TURN_RATE * self.turn_speed) * dt;
        self.turn += self.turn_speed * dt;
    }
}

/// Which way `azimuth` and `elevation` point.
pub fn heading(azimuth: f32, elevation: f32) -> Vec3 {
    let (azimuth_sin, azimuth_cos) = azimuth.sin_cos();
    let (elevation_sin, elevation_cos) = elevation.sin_cos();
    [
        elevation_cos * azimuth_sin,
        elevation_sin,
        elevation_cos * azimuth_cos,
    ]
}

/// Where the camera of `picture` is.
pub fn eye(picture: &Picture) -> Vec3 {
    let way = heading(picture.camera_azimuth, picture.camera_elevation);
    added(picture.camera_focus, scaled(way, picture.camera_distance))
}

/// The azimuth and elevation from what the camera of `picture` looks at to the camera. Turned half
/// round, the view is as far below the level as it was above.
pub fn view(picture: &Picture) -> [f32; 2] {
    let turn = picture.camera_turn;
    [
        picture.camera_azimuth + turn,
        picture.camera_elevation * turn.cos(),
    ]
}
