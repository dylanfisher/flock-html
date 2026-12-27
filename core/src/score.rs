use crate::hearing::{Ear, WINDOW};

/// A stretch of a track that sounds alike.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Section {
    /// Seconds into the track.
    pub start: f32,
    pub end: f32,
    /// Against the rest of the track, 0 to 1.
    pub energy: f32,
    /// How hard the track drops into it, 0 where it doesn't.
    pub drop: f32,
}

/// Where a moment lies in a track, and what is coming.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub section: usize,
    pub energy: f32,
    /// How hard the track drops into this section, and into the next.
    pub drop: f32,
    pub next_drop: f32,
    /// Seconds since this section started and until the next does.
    pub since: f32,
    pub until: f32,
    /// Seconds from beat to beat.
    pub beat: f32,
}

/// A whole track read ahead of time, so the flock can get ready for what is coming.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub sections: Vec<Section>,
    pub beats: Vec<f32>,
    pub beat: f32,
}

impl Score {
    /// Where `seconds` into the track lies.
    pub fn place(&self, seconds: f32) -> Place {
        let after = self.sections.partition_point(|x| x.start <= seconds);
        let section = after.max(1) - 1;
        let here = self.sections[section];
        let next = self.sections.get(section + 1);
        Place {
            section,
            energy: here.energy,
            drop: here.drop,
            next_drop: next.map_or(0.0, |x| x.drop),
            since: seconds - here.start,
            until: next.map_or(f32::INFINITY, |x| x.start - seconds),
            beat: self.beat,
        }
    }
}

/// How loud a moment of the track is: as a whole, then in each band.
type Moment = [f32; 4];

/// Reads a track part by part, so a page can draw in between.
pub struct ScoreReader {
    ear: Ear,
    rate: f32,
    /// Samples not yet read, and how far into them the next window starts.
    waiting: Vec<f32>,
    start: f64,
    moments: Vec<Moment>,
}

/// Moments read each second.
const PACE: f32 = 60.0;
/// The least a section lasts.
const SHORTEST: usize = 8;

impl ScoreReader {
    pub fn new(rate: f32) -> Self {
        Self {
            ear: Ear::default(),
            rate,
            // Half a window of silence, so each moment is the middle of its window.
            waiting: vec![0.0; WINDOW / 2],
            start: 0.0,
            moments: Vec::new(),
        }
    }

    pub fn read(&mut self, samples: &[f32]) {
        self.waiting.extend_from_slice(samples);
        while self.start as usize + WINDOW <= self.waiting.len() {
            let at = self.start as usize;
            let loudness = self.ear.loudness(&self.waiting[at..at + WINDOW], self.rate);
            let [bass, mids, highs] = loudness.bands;
            self.moments.push([loudness.level, bass, mids, highs]);
            self.start += f64::from(self.rate / PACE);
        }
        let read = (self.start as usize).min(self.waiting.len());
        self.waiting.drain(..read);
        self.start -= read as f64;
    }

    pub fn finish(mut self) -> Score {
        self.read(&[0.0; WINDOW / 2]);
        let mut moments = self.moments;
        if moments.is_empty() {
            moments.push([0.0; 4]);
        }
        scale(&mut moments);
        let (beats, beat) = beats(&moments);
        let sections = sections(&moments, &beats);
        Score {
            sections,
            beats,
            beat,
        }
    }
}

/// Puts each band against the loudest twentieth of the track.
fn scale(moments: &mut [Moment]) {
    for band in 0..4 {
        let mut levels: Vec<f32> = moments.iter().map(|x| x[band]).collect();
        let at = (levels.len() - 1) * 19 / 20;
        let (_, high, _) = levels.select_nth_unstable_by(at, f32::total_cmp);
        let high = high.max(1e-4);
        for moment in &mut *moments {
            moment[band] = (moment[band] / high).min(1.2);
        }
    }
}

/// The beats in seconds and the time between them, by Ellis's method: the tempo at which the
/// jumps in loudness repeat, then the chain of moments that best falls on jumps and keeps it.
fn beats(moments: &[Moment]) -> (Vec<f32>, f32) {
    let jumps: Vec<f32> = std::iter::once(0.0)
        .chain(moments.windows(2).map(|pair| {
            let jump = |band: usize| (pair[1][band] - pair[0][band]).max(0.0);
            1.5 * jump(1) + jump(2) + 0.5 * jump(3)
        }))
        .collect();
    let mean_square = jumps.iter().map(|x| x * x).sum::<f32>() / jumps.len() as f32;
    let scale = 1.0 / mean_square.sqrt().max(1e-6);

    // Moments a beat, from 170 beats a minute to 75.
    let lags = (PACE * 60.0 / 170.0) as usize..=(PACE * 60.0 / 75.0) as usize;
    let repeats = |lag: usize| {
        let pairs = jumps.iter().zip(jumps.iter().skip(lag));
        // A peak may lie between two moments.
        pairs.map(|(a, b)| a * b).sum::<f32>()
    };
    let score = |lag: usize| {
        let octaves = (lag as f32 / (PACE * 0.5)).log2();
        (repeats(lag) + 0.5 * repeats(2 * lag)) * (-0.5 * (octaves / 0.6).powi(2)).exp()
    };
    let scores: Vec<(usize, f32)> = lags.map(|lag| (lag, score(lag))).collect();
    let best = scores.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    let lag = best.map_or(30, |x| x.0);

    let mut totals = vec![0.0_f32; jumps.len()];
    let mut from = vec![None; jumps.len()];
    for at in 0..jumps.len() {
        let mut most = 0.0;
        for back in lag / 2..=2 * lag {
            let Some(last) = at.checked_sub(back) else {
                break;
            };
            let total = totals[last] - 100.0 * (back as f32 / lag as f32).ln().powi(2);
            if total > most {
                (most, from[at]) = (total, Some(last));
            }
        }
        totals[at] = scale * jumps[at] + most;
    }
    let tail = jumps.len().saturating_sub(2 * lag);
    let mut at = (tail..jumps.len()).max_by(|&a, &b| totals[a].total_cmp(&totals[b]));
    let mut beats = Vec::new();
    while let Some(beat) = at {
        beats.push(beat as f32 / PACE);
        at = from[beat];
    }
    beats.reverse();
    let gap = match (beats.first(), beats.last()) {
        (Some(first), Some(last)) if beats.len() > 1 => (last - first) / (beats.len() - 1) as f32,
        _ => lag as f32 / PACE,
    };
    (beats, gap)
}

/// Parts the track where the eight seconds after a moment sound least like the eight before it.
fn sections(moments: &[Moment], beats: &[f32]) -> Vec<Section> {
    let second = PACE as usize;
    let mean = |from: usize, to: usize| -> Moment {
        let part = &moments[from.min(moments.len() - 1)..to.clamp(1, moments.len())];
        std::array::from_fn(|i| part.iter().map(|x| x[i]).sum::<f32>() / part.len().max(1) as f32)
    };
    let change = |at: usize, reach: usize| -> f32 {
        let (before, after) = (mean(at.saturating_sub(reach), at), mean(at, at + reach));
        before.iter().zip(after).map(|(a, b)| (a - b).abs()).sum()
    };
    let length = moments.len() / second;
    let changes: Vec<f32> = (0..length)
        .map(|at| {
            if at < SHORTEST || at + SHORTEST > length {
                0.0
            } else {
                change(at * second, SHORTEST * second)
            }
        })
        .collect();
    let usual = changes.iter().sum::<f32>() / length.max(1) as f32;
    let mut starts = vec![0.0];
    for (at, &here) in changes.iter().enumerate() {
        let near = at.saturating_sub(SHORTEST - 1)..(at + SHORTEST).min(length);
        let is_peak = changes[near.clone()].iter().all(|&x| x <= here)
            && !changes[near.start..at].contains(&here);
        if !is_peak || here < (1.4 * usual).max(0.35) {
            continue;
        }
        // The second it changes in, then the moment, then the beat nearest that.
        let exact = (at * second - second * 3 / 2..at * second + second * 3 / 2)
            .max_by(|&a, &b| change(a, second / 2).total_cmp(&change(b, second / 2)))
            .unwrap_or(at * second) as f32
            / PACE;
        let beat = beats
            .iter()
            .copied()
            .min_by(|a, b| (a - exact).abs().total_cmp(&(b - exact).abs()))
            .filter(|beat| (beat - exact).abs() < 0.25);
        starts.push(beat.unwrap_or(exact));
    }

    let end = moments.len() as f32 / PACE;
    let ends = starts.iter().skip(1).copied().chain([end]);
    let means: Vec<(f32, f32, Moment)> = starts
        .iter()
        .zip(ends)
        .map(|(&from, to)| {
            let part = mean((from * PACE) as usize, (to * PACE) as usize);
            (from, to, part)
        })
        .collect();
    let loud =
        |[level, bass, mids, highs]: Moment| 0.35 * level + 0.35 * bass + 0.1 * mids + 0.2 * highs;
    let all = means.iter().map(|x| loud(x.2));
    let low = all.clone().fold(f32::INFINITY, f32::min);
    let high = all.fold(0.0, f32::max);
    // A track that stays alike stays near the middle.
    let energy = |part| 0.5 + (loud(part) - f32::midpoint(low, high)) / (high - low).max(0.3);
    let mut sections: Vec<Section> = Vec::new();
    for (index, &(start, end, part)) in means.iter().enumerate() {
        let energy = energy(part);
        let drop = sections.last().map_or(0.0, |last| {
            let rise = energy - last.energy;
            let has_bass = part[1] > means[index - 1].2[1] + 0.15;
            if rise > 0.3 && has_bass {
                rise.min(1.0)
            } else {
                0.0
            }
        });
        sections.push(Section {
            start,
            end,
            energy,
            drop,
        });
    }
    sections
}
