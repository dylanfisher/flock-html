use std::f32::consts::TAU;

use crate::mood::Mood;
use crate::picture::Picture;

/// Takes the automatic camera round the flock, up and down and in close, for a viewer with no keys to
/// fly it by. It adds to the picture's own drift, which is too slow to see.
#[derive(Clone, Default)]
pub struct Roam {
    is_on: bool,
    /// How far it has taken over, 0 to 1.
    share: f32,
    /// How fast it goes, eased.
    pace: f32,
    /// Seconds at a pace of 1.
    time: f64,
    /// How far round it has gone, in radians.
    round: f32,
}

impl Roam {
    const EASE_SECONDS: f32 = 1.5;
    const STEEPEST: f32 = 1.2;

    pub fn turn_on(&mut self, is_on: bool) {
        self.is_on = is_on;
    }

    /// Moves on by `dt` seconds and moves the camera of `picture`. It holds back while the flock
    /// `is_touched`, so that it stays under the finger.
    pub fn step(&mut self, dt: f64, mood: Mood, is_touched: bool, picture: &mut Picture) {
        let ease = 1.0 - (-dt as f32 / Self::EASE_SECONDS).exp();
        let wanted = if self.is_on { 1.0 } else { 0.0 };
        self.share += (wanted - self.share) * ease;
        let calm = if is_touched { 0.15 } else { 1.0 };
        self.pace += (calm * (0.6 + 0.9 * mood.energy) - self.pace) * ease;
        self.time += dt * f64::from(self.pace);
        // Waves that never line up, so it doesn't repeat.
        let wave = |seconds: f64| (self.time / seconds * f64::from(TAU)).sin() as f32;
        let speed = 0.2 + 0.1 * wave(19.0);
        self.round = (self.round + self.share * self.pace * speed * dt as f32) % TAU;
        picture.camera_azimuth += self.round;
        picture.camera_elevation = (picture.camera_elevation + self.share * 0.45 * wave(27.0))
            .clamp(-Self::STEEPEST, Self::STEEPEST);
        picture.camera_distance *= 1.0 - self.share * (0.12 + 0.26 * wave(34.0));
    }
}
