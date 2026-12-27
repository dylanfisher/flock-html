use crate::palette::Palette;
use crate::seeded_random::SeededRandom;
use crate::vector::mix;

/// The five ways the flock rests. `SHAPES` in `src/core/core.ts` names them in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestKind {
    Haze,
    Sheets,
    Veins,
    LooseSphere,
    Clumps,
}

impl RestKind {
    pub const ALL: [Self; 5] = [
        Self::Haze,
        Self::Sheets,
        Self::Veins,
        Self::LooseSphere,
        Self::Clumps,
    ];
}

/// What one visit to a resting kind asks of the flock, before the drifts and the breath.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub spread: f32,
    pub top_speed: f32,
    pub flow_strength: f32,
    pub flow_scale: f32,
    pub haze_steer: f32,
    pub noise: f32,
    pub slime: f32,
    pub slime_seconds: f32,
    pub cells: f32,
    pub sheets: f32,
    pub clumps: f32,
    pub satellites: f32,
    pub tracers: f32,
    pub camera_distance: f32,
    pub palette: Palette,
    /// The palette this rest is easing from, and how far it has come, 0 to 1.
    pub last_palette: Palette,
    pub palette_share: f32,
}

impl Rest {
    /// A variation on `kind` drawn from `random`, so a later visit isn't this one again.
    /// Its palette is never `last`, the one before it, because two visits alike in color look like
    /// one. Nor do two pale ones meet, or the flock could stay gray for ten minutes or more.
    pub fn new(kind: RestKind, last: Option<Palette>, random: &mut SeededRandom) -> Self {
        let mut rest = Self {
            spread: 0.0,
            // Every kind but the clumps: open, a little quicker, and seen from close by.
            top_speed: random.between(0.12, 0.14),
            flow_strength: 0.0,
            flow_scale: 0.0,
            haze_steer: 0.0,
            noise: 0.0,
            slime: 0.0,
            slime_seconds: 3.0,
            cells: 0.0,
            sheets: 0.0,
            clumps: 0.0,
            satellites: random.between(0.6, 1.0),
            tracers: random.between(0.0, 0.3),
            camera_distance: 1.5,
            palette: Palette::Triad,
            last_palette: Palette::Triad,
            palette_share: 1.0,
        };
        match kind {
            RestKind::Haze => {
                rest.spread = random.between(0.92, 0.98);
                (rest.haze_steer, rest.noise) = (0.24, 0.32);
                rest.satellites = random.between(0.2, 0.4);
                rest.tracers = random.between(0.5, 1.0);
            }
            RestKind::Sheets => {
                rest.spread = random.between(0.82, 0.92);
                (rest.haze_steer, rest.noise, rest.cells) = (0.22, 0.34, 0.05);
                rest.sheets = random.between(0.12, 0.2);
            }
            RestKind::Veins => {
                rest.spread = random.between(0.80, 0.90);
                (rest.haze_steer, rest.noise, rest.slime) = (0.18, 0.34, 0.12);
                rest.slime_seconds = random.between(5.0, 7.0);
            }
            RestKind::LooseSphere => {
                rest.spread = random.between(0.88, 0.96);
                (rest.haze_steer, rest.noise, rest.cells) = (0.20, 0.34, 0.05);
            }
            RestKind::Clumps => {
                rest.spread = random.between(0.22, 0.38);
                (rest.haze_steer, rest.noise) = (0.16, 0.3);
                (rest.slime, rest.cells, rest.clumps) = (0.25, 0.4, 1.0);
                rest.top_speed = random.between(0.11, 0.125);
                rest.camera_distance = random.between(1.9, 2.2);
            }
        }
        let mut amount = || random.between(0.8, 1.2);
        rest.haze_steer *= amount();
        rest.noise *= amount();
        rest.slime *= amount();
        rest.cells *= amount();
        rest.flow_strength = 1.512 * amount();
        rest.flow_scale = 1.3 * amount();
        let follows = |next: &Palette| {
            last.is_none_or(|last| *next != last && !(next.is_pale() && last.is_pale()))
        };
        let palettes: Vec<Palette> = Palette::ALL.into_iter().filter(follows).collect();
        rest.palette = palettes[random.below(palettes.len())];
        rest.last_palette = rest.palette;
        rest
    }

    /// `share` of the way from this rest to `next`, 0 to 1.
    pub fn mixed(&self, next: &Self, share: f32) -> Self {
        let mix = |from, to| mix(from, to, share);
        Self {
            spread: mix(self.spread, next.spread),
            top_speed: mix(self.top_speed, next.top_speed),
            flow_strength: mix(self.flow_strength, next.flow_strength),
            flow_scale: mix(self.flow_scale, next.flow_scale),
            haze_steer: mix(self.haze_steer, next.haze_steer),
            noise: mix(self.noise, next.noise),
            slime: mix(self.slime, next.slime),
            slime_seconds: mix(self.slime_seconds, next.slime_seconds),
            cells: mix(self.cells, next.cells),
            sheets: mix(self.sheets, next.sheets),
            clumps: mix(self.clumps, next.clumps),
            satellites: mix(self.satellites, next.satellites),
            tracers: mix(self.tracers, next.tracers),
            camera_distance: mix(self.camera_distance, next.camera_distance),
            palette: next.palette,
            last_palette: self.palette,
            palette_share: share,
        }
    }
}
