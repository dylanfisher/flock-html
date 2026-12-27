use crate::palette::Palette;
use crate::vector::Vec3;

/// What to draw in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picture {
    /// How far the flock opens out, 0 gathered to 1 filling its space.
    pub spread: f32,
    /// Speeds in world units a second.
    pub top_speed: f32,
    pub lowest_speed: f32,
    pub flow_speed: f32,
    pub flow_strength: f32,
    /// The flow's fineness, in waves per world unit.
    pub flow_scale: f32,
    pub wind_speed: f32,
    /// The way the wind blows, and the way its layers are stacked, square to it. Unit vectors.
    pub wind_axis: Vec3,
    pub layer_axis: Vec3,
    /// How hard particles steer toward the wind, per second.
    pub haze_steer: f32,
    /// Shares of the swarm's own forces, 1 for the whole of each.
    pub noise: f32,
    pub slime: f32,
    /// How long a slime trail takes to fall to 1/e.
    pub slime_seconds: f32,
    pub cells: f32,
    pub sheets: f32,
    /// The share of the clumps' rest, which keeps the orbs' pull; the others clear it.
    pub clumps: f32,
    /// How much of their light the flocks beside the main one have, 0 to 1.
    pub satellites: f32,
    /// How far the few particles with long streaks stand out, 0 to 1.
    pub tracers: f32,
    /// What the particles' brightness is multiplied by.
    pub light: f32,
    /// World units from the flock's center.
    pub camera_distance: f32,
    /// Radians round the flock, and up from its equator.
    pub camera_azimuth: f32,
    pub camera_elevation: f32,
    /// Radians the view is turned from the focal point, and where that point is. The flock's own
    /// camera has neither: it looks at the origin.
    pub camera_turn: f32,
    pub camera_focus: Vec3,
    /// Where the flock's center lies in the frame, from its middle, in half frame heights.
    pub center_across: f32,
    pub center_up: f32,
    /// The palette, and the one it is easing from: `palette_share` is how far, 0 to 1.
    pub palette: Palette,
    pub last_palette: Palette,
    pub palette_share: f32,
    /// Around the wheel, 0 up to 1, and how wide a band of it the flock takes.
    pub base_hue: f32,
    pub hue_band: f32,
    pub saturation: f32,
}
