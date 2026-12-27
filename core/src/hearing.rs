use std::f32::consts::{PI, TAU};

/// The samples each reading looks at: 43 ms at 48 kHz, long enough to tell a kick from a bass.
pub const WINDOW: usize = 2048;

/// The bands, each from its lowest to its highest hertz: the kick and bass, the voices and the
/// snare, and the hats.
const BANDS: [(f32, f32); 3] = [(30.0, 140.0), (300.0, 3000.0), (6000.0, 14000.0)];

/// How loud a window of sound is as a whole and in each band.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loudness {
    pub level: f32,
    pub bands: [f32; 3],
}

/// Splits sound into bands by a Fourier transform.
#[derive(Clone)]
pub struct Ear {
    fade: Vec<f32>,
    turns: Vec<[f32; 2]>,
    values: Vec<[f32; 2]>,
}

impl Default for Ear {
    fn default() -> Self {
        let share = |i: usize| i as f32 / WINDOW as f32;
        Self {
            fade: (0..WINDOW)
                .map(|i| 0.5 - 0.5 * (TAU * share(i)).cos())
                .collect(),
            turns: (0..WINDOW / 2)
                .map(|i| {
                    let (sin, cos) = (-TAU * share(i)).sin_cos();
                    [cos, sin]
                })
                .collect(),
            values: vec![[0.0; 2]; WINDOW],
        }
    }
}

impl Ear {
    /// `window` is `WINDOW` samples of one channel at `rate` a second.
    pub fn loudness(&mut self, window: &[f32], rate: f32) -> Loudness {
        let bits = WINDOW.trailing_zeros();
        let mut sum = 0.0;
        for (i, (sample, fade)) in window.iter().zip(&self.fade).enumerate() {
            sum += sample * sample;
            self.values[i.reverse_bits() >> (usize::BITS - bits)] = [sample * fade, 0.0];
        }
        self.transform();
        let bin = |hertz: f32| ((hertz * WINDOW as f32 / rate) as usize).clamp(1, WINDOW / 2);
        Loudness {
            level: (sum / WINDOW as f32).sqrt(),
            bands: BANDS.map(|(low, high)| {
                let bins = &self.values[bin(low)..bin(high).max(bin(low) + 1)];
                let power: f32 = bins.iter().map(|[re, im]| re * re + im * im).sum();
                power.sqrt() / WINDOW as f32
            }),
        }
    }

    /// The transform in place, of values already in bit-reversed order.
    fn transform(&mut self) {
        let mut half = 1;
        while half < WINDOW {
            let stride = WINDOW / (2 * half);
            for block in self.values.chunks_exact_mut(2 * half) {
                let (evens, odds) = block.split_at_mut(half);
                for (i, (even, odd)) in evens.iter_mut().zip(odds).enumerate() {
                    let [cos, sin] = self.turns[i * stride];
                    let turned = [odd[0] * cos - odd[1] * sin, odd[0] * sin + odd[1] * cos];
                    *odd = [even[0] - turned[0], even[1] - turned[1]];
                    *even = [even[0] + turned[0], even[1] + turned[1]];
                }
            }
            half *= 2;
        }
    }
}

/// What is heard at one moment, each 0 to 1. A level is against the loudest of the last minute, so
/// a quiet source moves the flock as much as a loud one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub level: f32,
    pub bass: f32,
    pub mids: f32,
    pub highs: f32,
    /// 1 as each strikes, then dying away.
    pub kick: f32,
    pub snare: f32,
    pub hat: f32,
}

/// A value against the highest it has lately been.
#[derive(Clone, Default)]
struct Range {
    high: f32,
}

impl Range {
    const SECONDS: f32 = 60.0;

    fn share(&mut self, value: f32, least: f32, dt: f32) -> f32 {
        self.high = (self.high * (-dt / Self::SECONDS).exp())
            .max(value)
            .max(least);
        value / self.high
    }
}

/// Finds where a band's level jumps.
#[derive(Clone, Default)]
struct Strikes {
    /// The level a jump is measured from, which follows the band down at once and up slowly.
    floor: f32,
    /// How much the band usually jumps.
    usual: f32,
    since: f32,
    strength: f32,
}

impl Strikes {
    /// No two strikes of one drum come closer than this.
    const SHORTEST_GAP: f32 = 0.11;

    fn step(&mut self, level: f32, fades_in: f32, dt: f32) -> f32 {
        let jump = (level - self.floor).max(0.0);
        self.since += dt;
        self.strength *= (-dt / fades_in).exp();
        if jump > 0.1 + 1.6 * self.usual && self.since > Self::SHORTEST_GAP {
            self.strength = (0.35 + 1.3 * jump).min(1.0);
            self.since = 0.0;
        }
        self.usual += (jump - self.usual) * (1.0 - (-dt / 1.5).exp());
        self.floor = level.min(self.floor + (level - self.floor) * (1.0 - (-dt / 0.06).exp()));
        self.strength
    }
}

/// Hears live sound, a window a frame.
#[derive(Clone, Default)]
pub struct Hearing {
    ear: Ear,
    level: Range,
    bands: [Range; 3],
    strikes: [Strikes; 3],
}

impl Hearing {
    /// Sound quieter than this is taken for silence.
    const LEAST: f32 = 0.002;
    /// How long each drum's strike takes to die away, in seconds.
    const FADES: [f32; 3] = [0.2, 0.16, 0.08];

    /// Hears the newest `window`, `dt` seconds after the last one.
    pub fn hear(&mut self, window: &[f32], rate: f32, dt: f32) -> Heard {
        let loudness = self.ear.loudness(window, rate);
        let level = self.level.share(loudness.level, 4.0 * Self::LEAST, dt);
        let bands: [f32; 3] =
            std::array::from_fn(|i| self.bands[i].share(loudness.bands[i], Self::LEAST / PI, dt));
        let [kick, snare, hat] =
            std::array::from_fn(|i| self.strikes[i].step(bands[i], Self::FADES[i], dt));
        Heard {
            level,
            bass: bands[0],
            mids: bands[1],
            highs: bands[2],
            kick,
            snare,
            hat,
        }
    }
}
