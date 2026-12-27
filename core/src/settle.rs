/// Eases the flock between moving and still, so it never stops or starts dead.
#[derive(Clone)]
pub struct Settle {
    /// 1 at full pace and 0 when still, before it is smoothed.
    progress: f64,
}

impl Settle {
    pub const SECONDS: f64 = 2.5;

    pub fn new() -> Self {
        Self { progress: 1.0 }
    }

    pub fn is_still(&self) -> bool {
        self.progress == 0.0
    }

    /// Moves on by `dt` real seconds, toward full pace or toward still, and returns how many
    /// seconds the flock moves on by.
    pub fn step(&mut self, dt: f64, moves: bool) -> f64 {
        let change = dt.max(0.0) / Self::SECONDS;
        self.progress = if moves {
            (self.progress + change).min(1.0)
        } else {
            (self.progress - change).max(0.0)
        };
        dt * self.progress * self.progress * (3.0 - 2.0 * self.progress)
    }
}

impl Default for Settle {
    fn default() -> Self {
        Self::new()
    }
}
