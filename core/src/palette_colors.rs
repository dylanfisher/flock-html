use crate::palette::Palette;
use crate::vector::{Vec3, Vec4, scaled, with_w};

/// How the shader lays the three colors over the flock, the numbers its `paletteColor` tests.
#[derive(Clone, Copy)]
enum Rule {
    Number,
    Share,
    Crowd,
    Pace,
}

/// A palette's colors in linear light, as the shader reads them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PaletteColors {
    pub first: Vec4,
    pub second: Vec4,
    pub third: Vec4,
    /// The rule, the share of particles in the third color, and what the light is multiplied by.
    pub rule: Vec4,
}

impl PaletteColors {
    pub fn new(palette: Palette, hue: f32, band: f32, saturation: f32) -> Self {
        let color = |turn: f32| linear_color(hue + turn, saturation);
        let (first, second, third, rule) = match palette {
            Palette::Triad => (
                color(0.0),
                color(1.0 / 3.0),
                color(2.0 / 3.0),
                (Rule::Number, 0.0, 0.48),
            ),
            Palette::Mono => (
                [0.4; 3],
                [0.0; 3],
                // Bright enough to show as streaks against the gray.
                scaled(linear_color(hue, saturation * 1.2), 12.0),
                (Rule::Share, 0.02, 1.4),
            ),
            Palette::Duotone => (
                color(0.0),
                color(0.5),
                color(0.25),
                (Rule::Crowd, 0.01, 2.7),
            ),
            Palette::Neighbors => (
                scaled(color(0.0), 0.6),
                scaled(color(band), 0.9),
                color(0.45),
                (Rule::Pace, 0.05, 1.4),
            ),
        };
        let (by, share, light) = rule;
        Self {
            first: with_w(first, 0.0),
            second: with_w(second, 0.0),
            third: with_w(third, 0.0),
            rule: [by as u8 as f32, share, light, 0.0],
        }
    }
}

/// The colors the near and the far lean to, and how far.
pub fn depth_tints(palette: Palette, hue: f32, band: f32) -> (Vec4, Vec4) {
    // Warm near and cool far, whatever the hue.
    let warm = |lean| with_w(linear_color(0.08, 0.75), lean);
    let cool = |lean| with_w(linear_color(0.58, 0.65), lean);
    let beside = |bands: f32, lean| with_w(linear_color(hue + bands * band, 0.75), lean);
    match palette {
        Palette::Triad => (warm(0.32), cool(0.4)),
        Palette::Duotone => (warm(0.12), cool(0.12)),
        Palette::Mono => (beside(-1.6, 0.25), beside(0.0, 0.2)),
        Palette::Neighbors => (beside(1.0, 0.7), beside(-0.5, 0.7)),
    }
}

/// The ends of the run of colors where bright pixels stack up, the low one first.
pub fn stack(palette: Palette, hue: f32, band: f32) -> (Vec3, Vec3) {
    match palette {
        Palette::Triad | Palette::Duotone => ([0.45, 0.2, 1.0], [1.0, 0.5, 0.1]),
        Palette::Mono => (linear_color(hue, 0.8), linear_color(hue - 1.6 * band, 0.6)),
        Palette::Neighbors => (linear_color(hue, 0.9), linear_color(hue + 0.7 * band, 0.8)),
    }
}

pub fn linear_color(hue: f32, saturation: f32) -> Vec3 {
    let turn = (hue - hue.floor()) * 6.0;
    let share = saturation.clamp(0.0, 1.0);
    [
        (turn - 3.0).abs() - 1.0,
        2.0 - (turn - 2.0).abs(),
        2.0 - (turn - 4.0).abs(),
    ]
    .map(|full| {
        let encoded = full.clamp(0.0, 1.0) * share + (1.0 - share);
        encoded * encoded * (0.5 + 0.5 * encoded)
    })
}
