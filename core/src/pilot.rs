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

impl Keys {
    pub fn is_moving(self) -> bool {
        self.forward != 0.0 || self.right != 0.0 || self.up != 0.0
    }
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
    /// Whether it has seen where the picture's own camera is, which it starts from.
    is_placed: bool,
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
    /// How far there still is to zoom, as the logarithm of how many times as far off.
    zoom: f32,
    /// Where the camera was seen last, and how firmly the focal point is held in mid-frame.
    seen: Orbit,
    steady: f32,
    /// Seconds the camera takes to go back to its own way.
    return_seconds: f32,
}

impl Pilot {
    const FARTHEST: f32 = 4.5;
    const STEEPEST: f32 = 1.35;
    /// Units a second without the boost, and how many times that at full momentum.
    const SPEED: f32 = 0.6;
    const BOOST: f32 = 6.0;
    const BOOST_SECONDS: f32 = 5.0;
    /// How near a zoom goes.
    const NEAREST: f32 = 0.25;
    /// How quickly the view turns round, as the rate of a spring that doesn't overshoot.
    const TURN_RATE: f32 = 3.6;
    const LONGEST_STEP: f32 = 0.1;

    /// Hands the camera to the viewer, from wherever it is on its way.
    pub fn take(&mut self) {
        if !self.is_flying && self.share > 0.0 {
            let share = self.eased();
            self.orbit = self.seen;
            self.turn *= share;
            self.focus = scaled(self.focus, share);
            self.speed = [0.0; 3];
        }
        self.is_flying = true;
        (self.way, self.zoom) = (0.0, 0.0);
    }

    /// Has the camera go back to its own way in `seconds`, starting and ending gently.
    pub fn leave(&mut self, seconds: f32) {
        self.is_flying = false;
        self.return_seconds = seconds;
        (self.way, self.zoom) = (0.0, 0.0);
    }

    /// Goes `amount` further off, or nearer below 0, as the logarithm of how many times.
    pub fn zoom(&mut self, amount: f32) {
        self.zoom = (self.zoom + amount).clamp(-2.0, 2.0);
    }

    fn eased(&self) -> f32 {
        self.share * self.share * (3.0 - 2.0 * self.share)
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
        if !self.is_placed {
            (self.orbit, self.is_placed) = (own, true);
        }
        if self.is_idle() {
            // Ready to take over from where the camera is.
            *self = Self {
                orbit: own,
                is_placed: true,
                ..Self::default()
            };
            return;
        }
        let dt = (dt as f32).clamp(0.0, Self::LONGEST_STEP);
        // Its own orbit is the viewer's from the first moment, so only the way back is eased.
        self.share = if self.is_flying {
            1.0
        } else {
            (self.share - dt / self.return_seconds).max(0.0)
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

        let share = self.eased();
        let across = (self.orbit.azimuth - own.azimuth + PI).rem_euclid(TAU) - PI;
        picture.camera_azimuth = own.azimuth + share * across;
        picture.camera_elevation = mix(own.elevation, self.orbit.elevation, share);
        picture.camera_distance = mix(own.distance, self.orbit.distance, share);
        picture.camera_turn = share * self.turn;
        picture.camera_focus = scaled(self.focus, share);
        // The picture's own middle drifts about the frame. The viewer's stays put.
        self.steady = if self.is_flying {
            mix(self.steady, 1.0, 1.0 - (-dt / 0.6).exp())
        } else {
            self.steady.min(share)
        };
        picture.center_across *= 1.0 - self.steady;
        picture.center_up *= 1.0 - self.steady;
        self.seen = Orbit {
            azimuth: picture.camera_azimuth,
            elevation: picture.camera_elevation,
            distance: picture.camera_distance,
        };
    }

    fn travel(&mut self, dt: f32, keys: Keys) {
        let gain = if keys.is_boosted && keys.is_moving() {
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

        let zoomed = self.zoom * (1.0 - (-dt / 0.1).exp());
        self.zoom -= zoomed;
        let orbit = &mut self.orbit;
        let far = orbit.distance * zoomed.exp();
        // No nearer or further than it goes, unless it was flown there.
        orbit.distance = far.clamp(
            Self::NEAREST.min(orbit.distance),
            Self::FARTHEST.max(orbit.distance),
        );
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
