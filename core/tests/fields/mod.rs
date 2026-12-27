use std::f32::consts::PI;
use std::ops::RangeInclusive;

use flock_core::picture::Picture;

/// What the tests hold one field of a picture to.
pub struct Field {
    pub name: &'static str,
    pub value: fn(&Picture) -> f32,
    /// The field's range in the visualizer the picture comes from.
    pub range: RangeInclusive<f32>,
    /// The fastest it may change, a second.
    pub most_per_second: f32,
    /// Where it wraps to 0, for a value on a circle.
    turn: Option<f32>,
}

impl Field {
    /// How far `next` is from `last`, the short way around for a value on a circle.
    pub fn change(&self, last: &Picture, next: &Picture) -> f32 {
        let change = (self.value)(next) - (self.value)(last);
        match self.turn {
            Some(turn) => change - turn * (change / turn).round(),
            None => change,
        }
    }
}

macro_rules! field {
    ($name:ident, $range:expr, $most:expr) => {
        field!($name, $range, $most, None)
    };
    ($name:ident, $range:expr, $most:expr, $turn:expr) => {
        Field {
            name: stringify!($name),
            value: |picture| picture.$name,
            range: $range,
            most_per_second: $most,
            turn: $turn,
        }
    };
}

pub fn fields() -> Vec<Field> {
    // The speeds leave room for an ease the viewer asked for, which is 2.5 times as fast as the
    // shortest of the flock's own.
    vec![
        field!(spread, 0.0..=1.0, 0.25),
        field!(top_speed, 0.05..=2.0, 0.03),
        field!(lowest_speed, 0.0..=1.0, 0.005),
        field!(flow_speed, 0.0..=1.5, 0.015),
        field!(flow_strength, 0.0..=3.0, 0.2),
        field!(flow_scale, 0.3..=4.0, 0.2),
        field!(wind_speed, 0.0..=2.0, 0.005),
        field!(haze_steer, 0.0..=4.0, 0.05),
        field!(noise, 0.0..=2.5, 0.1),
        field!(slime, 0.0..=1.2, 0.08),
        field!(slime_seconds, 0.05..=8.0, 1.0),
        field!(cells, 0.0..=1.2, 0.12),
        field!(sheets, 0.0..=1.0, 0.05),
        field!(clumps, 0.0..=1.0, 0.25),
        field!(satellites, 0.0..=1.0, 0.2),
        field!(tracers, 0.0..=1.0, 0.25),
        field!(light, 1.0..=2.0, 0.1),
        field!(camera_distance, 1.5..=6.0, 0.2),
        field!(camera_azimuth, 0.0..=2.0 * PI, 0.03, Some(2.0 * PI)),
        field!(camera_elevation, -1.1..=1.1, 0.02),
        field!(center_across, -0.3..=0.3, 0.02),
        field!(center_up, -0.15..=0.15, 0.01),
        field!(base_hue, 0.0..=1.0, 0.002, Some(1.0)),
        field!(hue_band, 0.0..=0.5, 0.003),
        field!(saturation, 0.0..=1.0, 0.002),
    ]
}
