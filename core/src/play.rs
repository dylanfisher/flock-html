use crate::director::Direction;
use crate::palette_colors::linear_color;
use crate::picture::Picture;
use crate::vector::{Vec4, mix, with_w};

/// What a viewer can play on the keyboard. `PARTS` in `src/core/core.ts` names them in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Part {
    // Hits: they strike and die away.
    Kick,
    Snare,
    Sparkle,
    Ripple,
    Squeeze,
    Burst,
    // Colors: they wash over the flock while held, then fade.
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Flash,
    // Holds: they last as long as the key is down.
    Slow,
    Rush,
    Swirl,
    Wave,
    Dark,
    // Big changes. Pressed again, all but the last of these take theirs back.
    Split,
    Scatter,
    Explore,
    Hunt,
    Follow,
    Shape,
}

impl Part {
    pub const ALL: [Self; 24] = [
        Self::Kick,
        Self::Snare,
        Self::Sparkle,
        Self::Ripple,
        Self::Squeeze,
        Self::Burst,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
        Self::Flash,
        Self::Slow,
        Self::Rush,
        Self::Swirl,
        Self::Wave,
        Self::Dark,
        Self::Split,
        Self::Scatter,
        Self::Explore,
        Self::Hunt,
        Self::Follow,
        Self::Shape,
    ];

    /// The hue of a color, in turns.
    fn hue(self) -> Option<f32> {
        match self {
            Self::Red => Some(0.985),
            Self::Orange => Some(0.065),
            Self::Yellow => Some(0.145),
            Self::Green => Some(0.36),
            Self::Blue => Some(0.6),
            Self::Violet => Some(0.77),
            _ => None,
        }
    }

    /// How a part comes and goes: how strong it is as it is struck, how many seconds it takes to
    /// die away, and whether a held key keeps it up. None for the big changes, which last.
    fn shape(self) -> Option<(f32, f32, bool)> {
        match self {
            Self::Kick => Some((1.6, 0.2, false)),
            Self::Snare => Some((1.5, 0.22, false)),
            Self::Sparkle => Some((1.8, 0.16, false)),
            Self::Burst => Some((1.0, 0.9, false)),
            Self::Flash => Some((1.0, 0.18, false)),
            Self::Red | Self::Orange | Self::Yellow | Self::Green | Self::Blue | Self::Violet => {
                Some((1.0, 0.7, true))
            }
            // A tap is felt too.
            Self::Slow | Self::Rush | Self::Swirl | Self::Wave => Some((0.5, 0.35, true)),
            Self::Dark => Some((0.6, 0.12, true)),
            Self::Squeeze => Some((0.35, 0.12, true)),
            Self::Ripple
            | Self::Split
            | Self::Scatter
            | Self::Explore
            | Self::Hunt
            | Self::Follow
            | Self::Shape => None,
        }
    }
}

const COUNT: usize = Part::ALL.len();

/// The keys as they are played, and what is left of each.
#[derive(Clone)]
pub struct Play {
    held: [bool; COUNT],
    levels: [f32; COUNT],
    /// How far out each ripple is. Past `FARTHEST` there is none.
    ripples: Vec4,
    next_ripple: usize,
}

impl Default for Play {
    fn default() -> Self {
        Self {
            held: [false; COUNT],
            levels: [0.0; COUNT],
            ripples: [Self::FARTHEST; 4],
            next_ripple: 0,
        }
    }
}

impl Play {
    /// How far a ripple goes, as in `ripplePull` in the shaders, and its units a second.
    pub const FARTHEST: f32 = 2.0;
    const RIPPLE_SPEED: f32 = 1.7;
    /// How long a held key takes to come up most of the way.
    const RISE_SECONDS: f32 = 0.2;
    const SQUEEZE_SECONDS: f32 = 0.9;

    pub fn press(&mut self, part: Part, is_down: bool) {
        let at = part as usize;
        let was_down = std::mem::replace(&mut self.held[at], is_down);
        if is_down {
            if let Some((strike, _, _)) = part.shape() {
                self.levels[at] = self.levels[at].max(strike);
            }
            if part == Part::Ripple {
                self.ripple();
            }
        } else if was_down && part == Part::Squeeze {
            // The longer it was drawn together, the harder it flies apart.
            self.burst(0.2 + 0.8 * self.levels[at]);
        }
    }

    pub fn burst(&mut self, strength: f32) {
        let level = &mut self.levels[Part::Burst as usize];
        *level = level.max(strength);
    }

    /// Sends a ripple out from the middle.
    pub fn ripple(&mut self) {
        self.ripples[self.next_ripple] = 0.0;
        self.next_ripple = (self.next_ripple + 1) % self.ripples.len();
    }

    pub fn step(&mut self, dt: f64) {
        let dt = dt as f32;
        for part in Part::ALL {
            let at = part as usize;
            let Some((_, fall, is_kept)) = part.shape() else {
                continue;
            };
            let level = &mut self.levels[at];
            if is_kept && self.held[at] {
                let rise = if part == Part::Squeeze {
                    Self::SQUEEZE_SECONDS
                } else {
                    Self::RISE_SECONDS
                };
                *level += (1.0 - *level) * (1.0 - (-dt / rise).exp());
            } else {
                *level *= (-dt / fall).exp();
            }
        }
        for ripple in &mut self.ripples {
            *ripple = (*ripple + Self::RIPPLE_SPEED * dt).min(Self::FARTHEST);
        }
    }

    pub fn level(&self, part: Part) -> f32 {
        self.levels[part as usize]
    }

    pub fn ripples(&self) -> Vec4 {
        self.ripples
    }

    /// What the flock's time is multiplied by.
    pub fn pace(&self) -> f64 {
        f64::from(1.0 - 0.88 * self.level(Part::Slow))
    }

    /// Adds what is played to what the music asks for.
    pub fn conduct(&self, direction: &mut Direction) {
        let heard = &mut direction.heard;
        heard.kick = heard.kick.max(self.level(Part::Kick));
        heard.snare = heard.snare.max(self.level(Part::Snare));
        heard.hat = heard.hat.max(self.level(Part::Sparkle));
        direction.gather = direction.gather.max(self.level(Part::Squeeze));
        direction.burst = direction.burst.max(self.level(Part::Burst));
    }

    pub fn paint(&self, picture: &mut Picture) {
        let rush = self.level(Part::Rush);
        picture.top_speed *= 1.0 + 2.0 * rush;
        picture.flow_speed *= 1.0 + 2.0 * rush;
        picture.light *= 1.0 + 1.3 * self.level(Part::Flash);
        picture.light *= 1.0 - 0.98 * self.level(Part::Dark).min(1.0);
    }

    /// The colors held, mixed, and how far they cover the flock's own.
    pub fn wash(&self) -> Vec4 {
        let mut sum = [0.0; 3];
        let (mut total, mut most) = (0.0, 0.0_f32);
        for part in Part::ALL {
            let Some(hue) = part.hue() else {
                continue;
            };
            let level = self.level(part);
            let color = linear_color(hue, 0.95);
            sum = std::array::from_fn(|i| sum[i] + level * color[i]);
            total += level;
            most = most.max(level);
        }
        let color = sum.map(|x| x / total.max(1e-6));
        with_w(color, mix(0.0, 0.9, most.min(1.0)))
    }
}
