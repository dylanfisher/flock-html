use crate::vector::Vec3;

/// Numbers in [0, 1) from a hash of a seed and a count, so a run from the same seed repeats
/// exactly. Everything random in the flock's wander, and where its particles start, comes from
/// one of these.
#[derive(Clone)]
pub struct SeededRandom {
    seed: u32,
    drawn: u32,
}

impl SeededRandom {
    pub fn new(seed: u32) -> Self {
        Self { seed, drawn: 0 }
    }

    pub fn draw(&mut self) -> f32 {
        self.drawn = self.drawn.wrapping_add(1);
        let mut x = self
            .drawn
            .wrapping_add(self.seed.wrapping_mul(0x68E3_1DA4))
            .wrapping_mul(0x9E37_79B9);
        x ^= x >> 16;
        x = x.wrapping_mul(0x7FEB_352D);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846C_A68B);
        x ^= x >> 16;
        // Only the top 24 bits: an f32 rounds the largest 32-bit values up to 1.
        (x >> 8) as f32 / 16_777_216.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + self.draw() * (high - low)
    }

    /// A whole number from 0 up to but not including `end`.
    pub fn below(&mut self, end: usize) -> usize {
        (self.draw() * end as f32) as usize
    }

    /// A way at random, every way as likely.
    pub fn direction(&mut self) -> Vec3 {
        let height = self.between(-1.0, 1.0);
        let angle = self.between(0.0, 2.0 * std::f32::consts::PI);
        let round = (1.0 - height * height).max(0.0).sqrt();
        [round * angle.cos(), height, round * angle.sin()]
    }
}
