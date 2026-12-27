use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// The samples each reading looks at: 43 ms at 48 kHz, long enough to tell a kick from a bass.
pub const WINDOW: usize = 2048;

/// The bands, each from its lowest to its highest hertz: the kick and bass, the voices and the
/// snare, and the hats.
const BANDS: [(f32, f32); 3] = [(30.0, 140.0), (300.0, 3000.0), (6000.0, 14000.0)];

fn bin_at(hertz: f32, rate: f32) -> usize {
    ((hertz * WINDOW as f32 / rate) as usize).clamp(1, WINDOW / 2)
}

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
        let bin = |hertz: f32| bin_at(hertz, rate);
        Loudness {
            level: (sum / WINDOW as f32).sqrt(),
            bands: BANDS.map(|(low, high)| {
                let bins = &self.values[bin(low)..bin(high).max(bin(low) + 1)];
                let power: f32 = bins.iter().map(|[re, im]| re * re + im * im).sum();
                power.sqrt() / WINDOW as f32
            }),
        }
    }

    /// The power in each bin of the last window up to `most` hertz, on a scale where a tone's sums to
    /// its mean square.
    fn spectrum(&self, rate: f32, most: f32) -> Vec<f32> {
        const WHOLE: f32 = 16.0 / 3.0 / (WINDOW * WINDOW) as f32;
        self.values[..bin_at(most, rate) + 1]
            .iter()
            .map(|[re, im]| WHOLE * (re * re + im * im))
            .collect()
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

/// Finds where the hats' band jumps.
#[derive(Clone, Default)]
struct Ticks {
    /// The level a jump is measured from, which follows the band down at once and up slowly.
    floor: f32,
    /// How much the band usually jumps.
    usual: f32,
    since: f32,
}

impl Ticks {
    /// No two come closer than this.
    const SHORTEST_GAP: f32 = 0.09;

    /// How hard a hat strikes now, or 0.
    fn step(&mut self, level: f32, dt: f32) -> f32 {
        let jump = (level - self.floor).max(0.0);
        self.since += dt;
        let strikes = jump > 0.1 + 1.6 * self.usual && self.since > Self::SHORTEST_GAP;
        if strikes {
            self.since = 0.0;
        }
        self.usual += (jump - self.usual) * (1.0 - (-dt / 1.5).exp());
        self.floor = level.min(self.floor + (level - self.floor) * (1.0 - (-dt / 0.06).exp()));
        if strikes {
            (0.35 + 1.3 * jump).min(1.0)
        } else {
            0.0
        }
    }
}

/// What the drums' bands did in one window.
#[derive(Clone)]
struct Moment {
    /// Seconds since it was heard.
    age: f32,
    spectrum: Vec<f32>,
    /// How far the lows, a snare's body and its noise stand over what is held in them.
    over: [f32; 3],
}

/// Tells kicks and snares from the notes around them, after the music player's `DrumTracker`. What a
/// band holds is its median over the last moments, so a bass note doesn't hide a kick, and a kick
/// is a rise of the lows with nearly none above them, which a struck note's overtones are.
#[derive(Clone, Default)]
struct Drums {
    moments: VecDeque<Moment>,
    /// How much each band usually rises.
    usual: [f32; 3],
    /// Seconds since the last kick and the last snare.
    since: [f32; 2],
    /// Seconds more in which the last kick's strength is still found out.
    growing: f32,
    /// Seconds since a snare's body and its noise rose, and how far.
    risen: [(f32, f32); 2],
    /// How long a snare has waited to be told from a kick's click, and how hard it is.
    waiting: Option<(f32, f32)>,
}

impl Drums {
    /// The lows, a snare's body and its noise, in hertz, and where a bass note's overtones lie.
    const BANDS: [(f32, f32); 3] = [(30.0, 150.0), (150.0, 600.0), (2000.0, 8000.0)];
    const OVERTONES: (f32, f32) = (300.0, 1000.0);
    /// What is held is the median over this long: longer than a hit and shorter than a note.
    const HELD_SECONDS: f32 = 0.4;
    /// A rise is over the last window, which a hit takes to fill.
    const RISE_SECONDS: f32 = 0.045;
    /// A rise this much over the usual one, and at least the least, is a hit.
    const RATIO: f32 = 1.6;
    const LEAST: [f32; 3] = [0.06, 0.06, 0.06];
    /// The level under which a band holds nothing, against the loudest of late.
    const QUIET: [f32; 3] = [1e-3, 1e-5, 1e-5];
    const SHORTEST_GAP: f32 = 0.11;
    /// A snare's body and noise rise this close together, and its noise still rings this long after,
    /// when a kick's click and a hat are gone.
    const TOGETHER_SECONDS: f32 = 0.03;
    const RING_SECONDS: f32 = 0.05;

    /// Power as decibels, from 0 at 70 under the loudest to 1.
    fn scaled(power: f32) -> f32 {
        (1.0 + power.max(1e-12).log10() / 7.0).clamp(0.0, 1.2)
    }

    /// How hard a kick and a snare strike now, 0 for none. `loudest` is the level powers are
    /// measured against.
    fn step(&mut self, ear: &Ear, rate: f32, loudest: f32, dt: f32) -> [f32; 2] {
        for moment in &mut self.moments {
            moment.age += dt;
        }
        let is_old = |x: &Moment| x.age > Self::HELD_SECONDS;
        while self.moments.front().is_some_and(is_old) {
            self.moments.pop_front();
        }
        let mut spectrum = ear.spectrum(rate, Self::BANDS[2].1);
        for power in &mut spectrum {
            *power /= loudest * loudest;
        }
        self.moments.push_back(Moment {
            age: 0.0,
            spectrum,
            over: [0.0; 3],
        });
        let over = std::array::from_fn(|i| self.over(i, rate));
        let newest = self.moments.len() - 1;
        self.moments[newest].over = over;

        let recent = || {
            self.moments
                .iter()
                .filter(|x| x.age <= Self::RISE_SECONDS.max(2.2 * dt))
        };
        let rises: [f32; 3] = std::array::from_fn(|i| {
            over[i] - recent().map(|x| x.over[i]).fold(f32::INFINITY, f32::min)
        });
        let is_kick = self.moments[newest].is_kick(recent().next(), rate);
        let least: [f32; 3] =
            std::array::from_fn(|i| Self::LEAST[i].max(Self::RATIO * self.usual[i]));
        for (usual, rise) in self.usual.iter_mut().zip(rises) {
            *usual += (rise - *usual) * (1.0 - (-dt / 0.5).exp());
        }
        for since in &mut self.since {
            *since += dt;
        }

        let mut kick = 0.0;
        if is_kick && rises[0] > least[0] && self.since[0] > Self::SHORTEST_GAP {
            self.since[0] = 0.0;
            // It is heard as it starts, and how hard it is only once the window holds it.
            self.growing = Self::RISE_SECONDS;
        }
        if self.growing > 0.0 {
            self.growing -= dt;
            kick = (0.55 + 1.8 * rises[0]).min(1.0);
        }
        [kick, self.snare(over[2], rises, least, dt)]
    }

    fn snare(&mut self, noise: f32, rises: [f32; 3], least: [f32; 3], dt: f32) -> f32 {
        for (i, (since, far)) in self.risen.iter_mut().enumerate() {
            *since += dt;
            if *since > Self::TOGETHER_SECONDS {
                *far = 0.0;
            }
            if rises[i + 1] > least[i + 1] {
                *since = 0.0;
                *far = far.max(rises[i + 1] / least[i + 1]);
            }
        }
        let far = self.risen[0].1.min(self.risen[1].1);
        if let Some((waited, hard)) = self.waiting {
            let (waited, hard) = (waited + dt, hard.max(far));
            self.waiting = Some((waited, hard));
            if waited >= Self::RING_SECONDS {
                self.waiting = None;
                if noise > 0.5 * Self::LEAST[2] {
                    self.since[1] = 0.0;
                    return (0.6 + 0.3 * (hard - 1.0)).min(1.0);
                }
            }
        } else if far > 0.0 && self.since[1] > Self::SHORTEST_GAP {
            self.waiting = Some((0.0, far));
        }
        0.0
    }

    /// How far the newest moment's band stands over what is held in it.
    fn over(&self, band: usize, rate: f32) -> f32 {
        let (low, high) = Self::BANDS[band];
        let (low, high) = (bin_at(low, rate), bin_at(high, rate));
        let now: f32 = self.moments[self.moments.len() - 1].spectrum[low..high]
            .iter()
            .sum();
        // The lows bin by bin, as a bass note fills one of them.
        let held: f32 = if band == 0 {
            (low..high)
                .map(|i| median(self.moments.iter().map(|x| x.spectrum[i])))
                .sum()
        } else {
            median(
                self.moments
                    .iter()
                    .map(|x| x.spectrum[low..high].iter().sum()),
            )
        };
        (Self::scaled(now) - Self::scaled(held.max(Self::QUIET[band]))).max(0.0)
    }
}

impl Moment {
    /// Whether what it gained since `before` is a kick's: nearly all in the lows, or with a snare's
    /// noise on top.
    fn is_kick(&self, before: Option<&Self>, rate: f32) -> bool {
        let Some(before) = before else {
            return false;
        };
        let gain = |(low, high): (f32, f32)| -> f32 {
            (bin_at(low, rate)..bin_at(high, rate))
                .map(|i| (self.spectrum[i] - before.spectrum[i]).max(0.0))
                .sum()
        };
        let [low, body, noise] = Drums::BANDS.map(gain);
        let overtones = gain(Drums::OVERTONES);
        overtones <= 0.12 * low || (noise >= 2.0 * overtones && body <= low)
    }
}

fn median(values: impl Iterator<Item = f32>) -> f32 {
    let mut values: Vec<f32> = values.collect();
    let middle = values.len() / 2;
    *values.select_nth_unstable_by(middle, f32::total_cmp).1
}

/// Hears live sound, a window a frame.
#[derive(Clone, Default)]
pub struct Hearing {
    ear: Ear,
    level: Range,
    bands: [Range; 3],
    drums: Drums,
    ticks: Ticks,
    strengths: [f32; 3],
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
        let [kick, snare] = self.drums.step(&self.ear, rate, self.level.high, dt);
        let strikes = [kick, snare, self.ticks.step(bands[2], dt)];
        for ((strength, strike), fade) in self.strengths.iter_mut().zip(strikes).zip(Self::FADES) {
            *strength = (*strength * (-dt / fade).exp()).max(strike);
        }
        let [kick, snare, hat] = self.strengths;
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
