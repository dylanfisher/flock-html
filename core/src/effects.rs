use crate::seeded_random::SeededRandom;

/// What a flying viewer can have the flock do. `EFFECTS` in `src/core/core.ts` names them in this
/// order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Effect {
    Split,
    Scatter,
    Explore,
    Join,
    Hunt,
    CallOff,
    Wave,
    Burst,
    Squeeze,
    Shape,
    Follow,
    LetGo,
}

impl Effect {
    pub const ALL: [Self; 12] = [
        Self::Split,
        Self::Scatter,
        Self::Explore,
        Self::Join,
        Self::Hunt,
        Self::CallOff,
        Self::Wave,
        Self::Burst,
        Self::Squeeze,
        Self::Shape,
        Self::Follow,
        Self::LetGo,
    ];

    fn fits(self, now: Now) -> bool {
        match self {
            Self::Split | Self::Scatter => !now.is_split,
            Self::Join => now.is_split,
            Self::Hunt => !now.is_hunted,
            Self::CallOff => now.is_hunted,
            Self::Follow => now.is_split && !now.is_followed,
            Self::LetGo => now.is_followed,
            Self::Explore | Self::Wave | Self::Burst | Self::Squeeze | Self::Shape => true,
        }
    }
}

/// What the flock is doing, which decides what it makes sense to offer.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub is_split: bool,
    pub is_hunted: bool,
    pub is_followed: bool,
}

/// Offers two effects at a time, and other ones once one is picked or both are left lying.
#[derive(Clone)]
pub struct Offers {
    random: SeededRandom,
    pair: Option<[Effect; 2]>,
    left: f64,
    last: Option<Effect>,
}

impl Offers {
    /// How long a pair is offered, and how long after a pick the next one comes.
    const OFFERED_SECONDS: f64 = 24.0;
    const REST_SECONDS: f64 = 5.0;
    const FIRST_SECONDS: f64 = 1.5;

    pub fn new(seed: u32) -> Self {
        Self {
            random: SeededRandom::new(seed ^ 0x0FFE_4255),
            pair: None,
            left: Self::FIRST_SECONDS,
            last: None,
        }
    }

    pub fn pair(&self) -> Option<[Effect; 2]> {
        self.pair
    }

    pub fn clear(&mut self) {
        self.pair = None;
        self.left = Self::FIRST_SECONDS;
    }

    pub fn step(&mut self, dt: f64, now: Now) {
        self.left -= dt;
        // One that no longer makes sense goes at once.
        let is_stale = self.pair.is_some_and(|x| x.iter().any(|x| !x.fits(now)));
        if self.left > 0.0 && !is_stale {
            return;
        }
        let mut fitting: Vec<Effect> = Effect::ALL
            .into_iter()
            .filter(|x| x.fits(now) && Some(*x) != self.last)
            .collect();
        let mut take = || fitting.swap_remove(self.random.below(fitting.len()));
        self.pair = Some([take(), take()]);
        self.left = Self::OFFERED_SECONDS;
    }

    /// Takes one of the pair, if there is one.
    pub fn pick(&mut self, index: usize) -> Option<Effect> {
        let effect = *self.pair.take()?.get(index)?;
        self.last = Some(effect);
        self.left = Self::REST_SECONDS;
        Some(effect)
    }
}

/// A burst, and the drawing together that may come before it.
#[derive(Clone, Default)]
pub struct Throw {
    seconds_left: f64,
    pub gather: f32,
    pub burst: f32,
}

impl Throw {
    const GATHER_SECONDS: f64 = 3.5;

    pub fn burst(&mut self) {
        self.burst = 1.0;
    }

    pub fn squeeze(&mut self) {
        self.seconds_left = Self::GATHER_SECONDS;
    }

    pub fn step(&mut self, dt: f64) {
        self.burst *= (-dt / 0.9).exp() as f32;
        if self.seconds_left > 0.0 {
            self.seconds_left -= dt;
            let share = 1.0 - self.seconds_left / Self::GATHER_SECONDS;
            self.gather = share.min(1.0) as f32;
            if self.seconds_left <= 0.0 {
                self.burst();
            }
        } else {
            self.gather *= (-dt / 0.12).exp() as f32;
        }
    }
}
