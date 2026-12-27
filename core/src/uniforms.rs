use crate::happenings::Happenings;
use crate::palette_colors::PaletteColors;
use crate::vector::Vec4;

pub const ORB_COUNT: usize = 3;
pub const SATELLITE_COUNT: usize = 5;

/// What a frame's shaders read, laid out as `src/renderer/shaders/common.wgsl` declares it: every
/// field is as wide as a vector, so Rust and WGSL place them alike.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Uniforms {
    pub view_projection: [Vec4; 4],
    /// Width and height in pixels, the step in seconds, and the particles.
    pub frame: Vec4,
    /// The density grid's shift in cells, and a splatted particle's weight.
    pub shift: Vec4,
    /// Cohesion, the density the flock settles at, separation, and the flow's strength.
    pub steer: Vec4,
    /// The top and lowest speed, how far past the top the quickest may run, and how far the
    /// particles' own top speeds spread, in powers of two.
    pub speed: Vec4,
    /// The flow's waves per unit, its speed, the cloud's waves per unit and its share of the wind.
    pub flow: Vec4,
    pub flow_phase: Vec4,
    pub cloud_phase: Vec4,
    /// The wind's velocity, and how hard the particles steer toward it.
    pub wind: Vec4,
    /// The way the wind's layers stack and their waves per unit.
    pub layers: Vec4,
    /// The two layers' phases and the two phases of the particles' own speeds.
    pub phases: Vec4,
    /// The noise's share, how far to its next heading, how it follows the local order, and how
    /// hard the center pulls.
    pub noise: Vec4,
    /// The noise's heading, the first particle of the frame's slice, and the slice's length.
    pub ticks: [u32; 4],
    /// Where the filaments' field stands: the part of a cell it has moved, and its strength.
    pub filaments: Vec4,
    /// The whole cells the filaments' field has moved.
    pub filament_cell: [i32; 4],
    /// How hard a crowded cell swims off, how far it branches, how hard it bursts, and the
    /// density it does so from, against the settling density.
    pub cells: Vec4,
    /// The slime's pull, the share kept a step, and what the density adds a second.
    pub slime: Vec4,
    /// The way the sheets stack, and how hard they pull.
    pub sheets: Vec4,
    /// The phase the sheets sway by, the share of the flock's own swirl it feels, and the phase
    /// the walls sway by.
    pub sway: Vec4,
    /// The orbs' attraction, repulsion and spin.
    pub orb_force: Vec4,
    pub orbs: [Orb; ORB_COUNT],
    pub satellites: [Satellite; SATELLITE_COUNT],
    /// The palette eased to and the one eased from.
    pub palette: PaletteColors,
    pub last_palette: PaletteColors,
    /// The share of the way to the palette eased to, the light of the satellites, the brightness
    /// law's exponent, and the depth from which the light starts to fade.
    pub look: Vec4,
    /// The colors the near and the far are drawn toward, and how far.
    pub near_tint: Vec4,
    pub far_tint: Vec4,
    /// The ends of the run of colors where bright pixels stack up. The first's w is a particle's
    /// light, and the last's the frame's fade-in.
    pub stack_low: Vec4,
    pub stack_high: Vec4,
    /// The tracers' color, and how far they take it.
    pub tracer_tint: Vec4,
    /// The tracers' share of the flock, their streak in seconds, and in w their light.
    pub tracers: Vec4,
    /// What the screensaver has no part of. Last, so all before it lies as there.
    pub happenings: Happenings,
}

/// A place the flock gathers around but keeps out of.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Orb {
    /// Its center and radius.
    pub center: Vec4,
    /// The way it spins about and its strength.
    pub axis: Vec4,
}

/// A smaller flock beside the main one.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Satellite {
    /// Its middle, and the share of the satellites' particles in it and those before it.
    pub middle: Vec4,
    /// The way its long side lies, and half its length.
    pub along: Vec4,
    /// Half its width.
    pub width: Vec4,
}
