/// A place on a circle, in turns. It is wrapped at every move and kept in f64, so it is as exact
/// after weeks as at the start.
#[derive(Clone, Copy)]
pub struct Cycle {
    turns: f64,
}

impl Cycle {
    pub fn new(turns: f64) -> Self {
        Self {
            turns: turns - turns.floor(),
        }
    }

    pub fn advance(&mut self, change: f64) {
        *self = Self::new(self.turns + change);
    }

    /// 0 up to but not including 1.
    pub fn fraction(&self) -> f32 {
        let rounded = self.turns as f32;
        // The largest f64s under 1 round to 1, which is 0 on the circle.
        if rounded < 1.0 { rounded } else { 0.0 }
    }
}
