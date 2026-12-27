use crate::seeded_random::SeededRandom;
use crate::uniforms::Satellite;
use crate::vector::{normalized, with_w};

/// The slow way one of the smaller flocks goes around the main one.
#[derive(Clone)]
pub struct SatellitePath {
    start: f64,
    /// Radians a second.
    turn_rate: f64,
    distance: f64,
    length: f32,
    width: f32,
}

impl SatellitePath {
    pub fn new(random: &mut SeededRandom) -> Self {
        let start = 1000.0 * f64::from(random.draw());
        let way = if random.draw() < 0.5 { -1.0 } else { 1.0 };
        Self {
            start,
            turn_rate: way * f64::from(random.between(0.008, 0.016)),
            distance: f64::from(random.between(1.25, 1.9)),
            length: random.between(0.35, 0.75),
            width: random.between(0.25, 0.5),
        }
    }

    /// Where it is at `seconds`, holding the satellites' particles up to the share `up_to`.
    pub fn place(&self, seconds: f64, up_to: f32) -> Satellite {
        let start = self.start;
        let (turn_sin, turn_cos) = (start + self.turn_rate * seconds).sin_cos();
        let way = [
            turn_cos,
            0.75 * (0.0091 * seconds + 2.0 * start).sin(),
            turn_sin,
        ];
        let out = self.distance * (1.0 + 0.15 * (0.0137 * seconds + 3.0 * start).sin());
        let along = [-turn_sin, 0.8 * (0.0119 * seconds + start).cos(), turn_cos];
        Satellite {
            middle: with_w(way.map(|x| (x * out) as f32), up_to),
            along: with_w(normalized(along.map(|x| x as f32)), self.length),
            width: [self.width, 0.0, 0.0, 0.0],
        }
    }
}
