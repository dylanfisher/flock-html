use crate::happenings::Happenings;
use crate::palette_colors::PaletteColors;
use crate::picture::Picture;
use crate::rest::RestKind;
use crate::vector::{mix, mixed};

/// The picture boiled down to what a viewer can follow at a glance, for the help box. Laid out as
/// `Glance` in `src/core/core.ts` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glance {
    /// The shape, and the one it is easing from, as places in `RestKind::ALL`.
    pub shape: f32,
    pub last_shape: f32,
    /// How far the ease has come, 0 to 1.
    pub share: f32,
    /// Where each stands in the range it wanders over, 0 to 1.
    pub spread: f32,
    pub speed: f32,
    pub wind: f32,
    pub streaks: f32,
    pub closeness: f32,
    /// How strong each of these is now, 0 to 1.
    pub split: f32,
    pub wave: f32,
    pub predator: f32,
    /// The music as it is heard: how loud, and each kick as it strikes.
    pub level: f32,
    pub kick: f32,
    /// What a flying viewer has built up by the boost, 0 to 1, and the two effects on offer as
    /// places in `Effect::ALL`, or -1.
    pub momentum: f32,
    pub offers: [f32; 2],
    /// The palette's three colors as a screen takes them, the brightest channel of each at 1.
    pub colors: [[f32; 3]; 3],
}

impl Glance {
    pub fn new(
        picture: &Picture,
        happenings: Happenings,
        shape: RestKind,
        last_shape: RestKind,
    ) -> Self {
        let colors = |palette| {
            let of = PaletteColors::new(
                palette,
                picture.base_hue,
                picture.hue_band,
                picture.saturation,
            );
            // The gray palette has no second color, so its first stands in.
            let second = if of.second == [0.0; 4] {
                of.first
            } else {
                of.second
            };
            [of.first, second, of.third].map(shown)
        };
        let [split, wave, ..] = happenings.strengths;
        let predators = happenings.predators.map(|predator| predator[3]);
        let predator = predators.into_iter().fold(0.0, f32::max);
        let (from, to) = (colors(picture.last_palette), colors(picture.palette));
        let wind = picture.wind_speed * picture.haze_steer;
        Self {
            shape: shape as u8 as f32,
            last_shape: last_shape as u8 as f32,
            share: picture.palette_share,
            spread: within(picture.spread, 0.15, 1.0),
            speed: within(picture.top_speed, 0.05, 0.29),
            wind: within(wind, 0.03, 0.125),
            streaks: within(picture.tracers, 0.0, 1.0),
            closeness: 1.0 - within(picture.camera_distance, 1.5, 2.7),
            split,
            wave,
            predator,
            level: 0.0,
            kick: 0.0,
            momentum: 0.0,
            offers: [-1.0; 2],
            colors: std::array::from_fn(|i| mixed(from[i], to[i], picture.palette_share)),
        }
    }
}

/// Where `value` lies from `low` to `high`, 0 to 1.
fn within(value: f32, low: f32, high: f32) -> f32 {
    ((value - low) / (high - low)).clamp(0.0, 1.0)
}

/// A linear color as a screen takes it, at full brightness. A gray stays a light gray.
fn shown([r, g, b, _]: [f32; 4]) -> [f32; 3] {
    let high = r.max(g).max(b);
    let level = if r.min(g).min(b) == high { 0.6 } else { 1.0 };
    [r, g, b].map(|x| mix(0.0, level, (x / high).powf(1.0 / 2.2)))
}
