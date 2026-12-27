use crate::vector::mix;

/// How the flock behaves, as a place on the pad in the page: how wild it is, and how far it lives
/// as many flocks and not one. Both 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    pub energy: f32,
    pub division: f32,
}

impl Mood {
    /// Where the flock moves and changes as its rests have it.
    pub const RESTING: Self = Self {
        energy: 0.35,
        division: 0.0,
    };

    /// What the speeds and the noise are multiplied by.
    pub fn pace(self) -> f32 {
        1.0 + 1.3 * (self.energy - Self::RESTING.energy)
    }

    /// How much faster than usual one shape gives way to the next.
    pub fn tempo(self) -> f64 {
        1.0 + 1.5 * f64::from(self.energy - Self::RESTING.energy)
    }

    /// The share of the time that waves roll, that the flock is split, and that predators hunt.
    /// Waves belong to the calm middle: a wild flock has little left for them to move.
    pub fn wave_share(self) -> f32 {
        smooth(0.05, 0.3, self.energy) * (1.0 - 0.7 * smooth(0.45, 0.85, self.energy))
    }

    pub fn split_share(self) -> f32 {
        smooth(0.2, 0.7, self.division)
    }

    pub fn predator_share(self) -> f32 {
        smooth(0.35, 0.7, self.energy)
    }

    /// `share` of the way from this mood to `next`.
    pub fn mixed(self, next: Self, share: f32) -> Self {
        Self {
            energy: mix(self.energy, next.energy, share),
            division: mix(self.division, next.division, share),
        }
    }
}

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
