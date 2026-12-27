//! The grid the flock's density and mean motion are kept in, a cube around the flock's center.

use std::f32::consts::PI;

pub const CELLS: u32 = 64;
/// From the center to a face. The sphere the flock is pulled back into has a radius of 1, so a
/// particle has room to overshoot it.
pub const HALF_WIDTH: f32 = 1.6;

/// The cells the unit sphere fills. Splatted particles weigh this over their number, so a
/// density of 1 is the flock spread evenly through the sphere, at any count.
pub const SPHERE_CELLS: f32 = {
    let cell = 2.0 * HALF_WIDTH / CELLS as f32;
    4.0 / 3.0 * PI / (cell * cell * cell)
};
