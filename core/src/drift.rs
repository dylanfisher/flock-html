use crate::seeded_random::SeededRandom;

/// A value that wanders smoothly between -1 and 1 and never repeats: a cubic B-spline through an
/// endless run of random targets. The curve stays inside its targets, so it needs no clamp, and
/// its speed has no jumps.
#[derive(Clone)]
pub struct Drift {
    /// Each drift has its own numbers, so when one draws can't change what another gets. With
    /// shared ones the order of draws would depend on the frame rate.
    random: SeededRandom,
    target_seconds: f64,
    /// How far it is from one target to the next, 0 to 1.
    progress: f64,
    targets: [f64; 4],
}

impl Drift {
    /// Reaches for a new target about every `seconds`, up to 15% off by the seed, so two seeds
    /// don't turn at the same moments.
    pub fn new(seed: u32, seconds: f64) -> Self {
        let mut random = SeededRandom::new(seed);
        let target_seconds = seconds * f64::from(random.between(0.85, 1.15));
        let first = f64::from(random.between(-1.0, 1.0));
        let mut drift = Self {
            random,
            target_seconds,
            progress: 0.0,
            targets: [0.0, 0.0, 0.0, first],
        };
        for _ in 0..3 {
            drift.draw_target();
        }
        drift.progress = f64::from(drift.random.draw());
        drift
    }

    pub fn step(&mut self, dt: f64) -> f64 {
        self.progress += dt / self.target_seconds;
        while self.progress >= 1.0 {
            self.progress -= 1.0;
            self.draw_target();
        }
        self.value()
    }

    fn value(&self) -> f64 {
        let t = self.progress;
        let left = 1.0 - t;
        let weights = [
            left * left * left,
            3.0 * t * t * t - 6.0 * t * t + 4.0,
            -3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0,
            t * t * t,
        ];
        let sum: f64 = weights.iter().zip(self.targets).map(|(w, x)| w * x).sum();
        sum / 6.0
    }

    fn draw_target(&mut self) {
        // At least 0.6 from the last: targets close together would stop the drift for minutes.
        let mut next = self.targets[3] + f64::from(self.random.between(0.6, 1.4));
        if next > 1.0 {
            next -= 2.0;
        }
        self.targets = [self.targets[1], self.targets[2], self.targets[3], next];
    }
}
