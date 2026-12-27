use crate::seeded_random::SeededRandom;
use crate::vector::{Vec4, cross, normalized, scaled, with_w};

/// The most clumps a flock starts as, and how many the shader's array holds.
pub const MOST_CLUMPS: usize = 12;

/// One clump, laid out as the shader's `StartClump`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Clump {
    /// Its center, and the share of the particles in it and the clumps before it.
    pub center: Vec4,
    /// Its three half axes, square to each other.
    pub long: Vec4,
    pub across: Vec4,
    pub thin: Vec4,
    /// The axis it swirls about, scaled by how fast.
    pub spin: Vec4,
}

/// The clumps the flock starts as, drawn from a seed: their number, sizes, stretch and places, one
/// of them the largest, so each start is its own lopsided shape. Those past the last are unused.
pub fn clumps(seed: u32) -> [Clump; MOST_CLUMPS] {
    let mut random = SeededRandom::new(seed);
    let count = 3 + random.below(MOST_CLUMPS - 3);
    let largest = random.between(0.3, 0.7);
    let weights: Vec<f32> = (1..count)
        .map(|_| 0.04 + random.draw() * random.draw())
        .collect();
    let rest: f32 = weights.iter().sum();
    let mut total = 0.0;
    let mut clumps = [Clump::default(); MOST_CLUMPS];
    for (index, clump) in clumps.iter_mut().take(count).enumerate() {
        let share = if index == 0 {
            largest
        } else {
            (1.0 - largest) * weights[index - 1] / rest
        };
        total += share;
        let size = (share / 4.0).cbrt().min(0.5);
        let stretch = random.between(1.0, 2.0);
        let along = random.direction();
        let across = normalized(cross(along, random.direction()));
        let out = if index == 0 {
            random.between(0.0, 0.3)
        } else {
            random.between(0.2, 0.7)
        };
        let up_to = if index == count - 1 { 1.0 } else { total };
        *clump = Clump {
            center: with_w(scaled(random.direction(), out), up_to),
            long: with_w(scaled(along, size * stretch), 0.0),
            across: with_w(scaled(across, size), 0.0),
            thin: with_w(scaled(cross(along, across), size / stretch.sqrt()), 0.0),
            spin: with_w(scaled(random.direction(), random.between(0.0, 0.4)), 0.0),
        };
    }
    clumps
}
