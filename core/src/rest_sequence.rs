use crate::rest::{Rest, RestKind};
use crate::seeded_random::SeededRandom;

/// How long the rests and the eases between them last, each its shortest and longest seconds.
#[derive(Clone, Copy, Debug)]
pub struct Visits {
    pub visit: (f32, f32),
    /// Part of the visit it leads into, and shorter than any visit, so an ease always finishes.
    pub ease: (f32, f32),
}

impl Visits {
    /// The page's: a viewer who stays a few minutes sees every shape.
    pub const LIVELY: Self = Self {
        visit: (35.0, 70.0),
        ease: (10.0, 16.0),
    };
    /// The macOS screensaver's.
    pub const SCREENSAVER: Self = Self {
        visit: (120.0, 300.0),
        ease: (20.0, 40.0),
    };
}

/// The endless run of rests: which is on, for how long, and the ease from one to the next.
#[derive(Clone)]
pub struct RestSequence {
    random: SeededRandom,
    visits: Visits,
    /// The kinds still to come before all five are shuffled again, the next one last. Taking
    /// each once a shuffle keeps any kind from being gone longer than eight visits.
    bag: Vec<RestKind>,
    kind: RestKind,
    last_kind: RestKind,
    from: Rest,
    to: Rest,
    length: f64,
    ease: f64,
    elapsed: f64,
    /// Whether the viewer asked for the next rest.
    skips: bool,
}

impl RestSequence {
    /// The ease to a rest the viewer asked for, short enough to see that something happened.
    pub const SKIP_EASE_SECONDS: f64 = 8.0;

    pub fn new(seed: u32, visits: Visits) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut bag = Self::shuffled(None, &mut random);
        let kind = Self::take(&mut bag);
        let to = Rest::new(kind, None, &mut random);
        let length = Self::seconds(visits.visit, &mut random);
        let ease = Self::seconds(visits.ease, &mut random);
        Self {
            random,
            visits,
            bag,
            kind,
            last_kind: kind,
            from: to,
            to,
            length,
            ease,
            elapsed: 0.0,
            skips: false,
        }
    }

    pub fn kind(&self) -> RestKind {
        self.kind
    }

    /// The kind it is easing from, or came from.
    pub fn last_kind(&self) -> RestKind {
        self.last_kind
    }

    pub fn length(&self) -> f64 {
        self.length
    }

    /// Goes to the next rest now, or once the ease under way is done: an ease mixes two rests,
    /// and leaving it early would jump.
    pub fn skip(&mut self) {
        self.skips = true;
    }

    pub fn step(&mut self, dt: f64) -> Rest {
        self.elapsed += dt;
        if self.skips && self.elapsed >= self.ease {
            self.start_next();
            self.elapsed = 0.0;
            self.ease = Self::SKIP_EASE_SECONDS;
        } else if self.elapsed >= self.length {
            self.elapsed -= self.length;
            self.start_next();
        }
        let t = (self.elapsed / self.ease).min(1.0);
        // Its speed and its change of speed are both 0 at the ends.
        let eased = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        self.from.mixed(&self.to, eased as f32)
    }

    fn start_next(&mut self) {
        self.skips = false;
        if self.bag.is_empty() {
            self.bag = Self::shuffled(Some(self.kind), &mut self.random);
        }
        self.last_kind = self.kind;
        self.kind = Self::take(&mut self.bag);
        self.from = self.to;
        self.to = Rest::new(self.kind, Some(self.from.palette), &mut self.random);
        self.length = Self::seconds(self.visits.visit, &mut self.random);
        self.ease = Self::seconds(self.visits.ease, &mut self.random);
    }

    fn take(bag: &mut Vec<RestKind>) -> RestKind {
        bag.pop().expect("the bag was just filled")
    }

    fn seconds((low, high): (f32, f32), random: &mut SeededRandom) -> f64 {
        f64::from(random.between(low, high))
    }

    /// All five kinds in a random order, the last of them, which comes next, not `kind`.
    fn shuffled(kind: Option<RestKind>, random: &mut SeededRandom) -> Vec<RestKind> {
        let mut kinds = RestKind::ALL.to_vec();
        for index in (1..kinds.len()).rev() {
            kinds.swap(index, random.below(index + 1));
        }
        if kinds.last().copied() == kind {
            let last = kinds.len() - 1;
            kinds.swap(0, last);
        }
        kinds
    }
}
