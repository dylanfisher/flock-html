use crate::hearing::Heard;
use crate::mood::Mood;
use crate::picture::Picture;
use crate::score::Place;
use crate::seeded_random::SeededRandom;

/// What the music asks of the flock in one frame. All zero, nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Direction {
    /// How much wilder and more divided than the viewer's mood the flock is.
    pub energy: f32,
    pub division: f32,
    pub heard: Heard,
    /// How far the flock is drawn together before a drop, 0 to 1.
    pub gather: f32,
    /// 1 as a drop lands, then dying away.
    pub burst: f32,
    /// Whether the flock should start on its next shape.
    pub turns: bool,
    /// Seconds from beat to beat, or 0 if that isn't known.
    pub beat: f32,
}

impl Direction {
    pub fn mood(&self, mood: Mood) -> Mood {
        Mood {
            energy: (mood.energy + self.energy).clamp(0.0, 1.0),
            division: (mood.division + self.division).clamp(0.0, 1.0),
        }
    }

    pub fn direct(&self, picture: &mut Picture) {
        let Heard { level, kick, .. } = self.heard;
        picture.top_speed *= 1.0 + 0.5 * level + 0.5 * kick;
        picture.spread *= 1.0 - 0.45 * self.gather;
        picture.light *= (1.0 + 0.3 * kick + 0.5 * self.burst) * (1.0 - 0.45 * self.gather);
        picture.camera_distance *= 1.0 - 0.12 * self.gather - 0.03 * kick + 0.12 * self.burst;
    }
}

/// Turns music into direction. Live, it answers what it hears. With a score, it also gets the
/// flock ready for what is coming.
#[derive(Clone)]
pub struct Director {
    random: SeededRandom,
    /// How much of the direction is given: up as music starts, down as it stops.
    presence: f32,
    heard: Heard,
    /// The music's energy over the last seconds, and over the last half minute.
    now: f32,
    usual: f32,
    bass: f32,
    /// Seconds without bass, and since the last turn.
    bare: f32,
    since_turn: f32,
    division: f32,
    wanted_division: f32,
    burst: f32,
    gather: f32,
    section: Option<usize>,
}

impl Director {
    /// How long the flock gathers before a drop.
    const RUN_UP: f32 = 8.0;
    /// How long the ease to the next shape takes.
    pub const TURN_SECONDS: f64 = 8.0;
    /// How long before a section that isn't dropped into the flock starts on its shape.
    const LEAD: f32 = 4.0;
    /// The least time between two turns that are only heard.
    const SHORTEST_TURN: f32 = 14.0;

    pub fn new(seed: u32) -> Self {
        Self {
            random: SeededRandom::new(seed ^ 0x4B1D_C0DE),
            presence: 0.0,
            heard: Heard::default(),
            now: 0.5,
            usual: 0.5,
            bass: 0.5,
            bare: 0.0,
            since_turn: 0.0,
            division: 0.0,
            wanted_division: 0.0,
            burst: 0.0,
            gather: 0.0,
            section: None,
        }
    }

    /// Moves on by `dt` seconds. `heard` is None while no music plays, and `place` while there is
    /// no score of it.
    pub fn step(&mut self, dt: f64, heard: Option<Heard>, place: Option<Place>) -> Direction {
        let dt = dt as f32;
        let toward = |seconds: f32| 1.0 - (-dt / seconds).exp();
        let is_on = heard.is_some_and(|x| x.level > 0.02);
        self.presence += (if is_on { 1.0 } else { 0.0 } - self.presence) * toward(0.8);
        self.heard = heard.unwrap_or_default();
        self.burst *= (-dt / 0.9).exp();
        self.since_turn += dt;

        let mut turns = false;
        let mut gather = 0.0;
        let energy;
        if let Some(place) = place.filter(|_| is_on) {
            energy = place.energy;
            let is_dropping = place.next_drop > 0.0;
            if is_dropping {
                gather = (1.0 - place.until / Self::RUN_UP).clamp(0.0, 1.0);
            }
            // A shape takes seconds to form, so one that isn't dropped into starts early.
            let is_early = !is_dropping && place.until < Self::LEAD;
            let section = place.section + usize::from(is_early);
            if self.section != Some(section) {
                turns = self.section.is_some();
                let is_landing = self.section == Some(place.section.wrapping_sub(1));
                if is_landing && place.drop > 0.0 && place.since < 0.5 {
                    self.burst = 0.5 + 0.5 * place.drop;
                }
                self.section = Some(section);
            }
        } else {
            self.section = None;
            if is_on {
                turns = self.listen(dt);
            }
            energy = self.now;
        }
        if turns {
            self.since_turn = 0.0;
            let picks = [-0.25, 0.0, 0.2, 0.45];
            self.wanted_division = picks[self.random.below(picks.len())];
        }
        self.gather = if gather > 0.0 {
            gather * gather
        } else {
            // Let go at once: the burst throws it open.
            self.gather * (-dt / 0.12).exp()
        };
        self.division += (self.wanted_division - self.division) * toward(1.0);

        let part = self.presence;
        let felt = |x: f32| x * part;
        Direction {
            energy: felt(0.9 * (energy - 0.45)),
            division: felt(self.division),
            heard: Heard {
                level: felt(self.heard.level),
                bass: felt(self.heard.bass),
                mids: felt(self.heard.mids),
                highs: felt(self.heard.highs),
                kick: felt(self.heard.kick),
                snare: felt(self.heard.snare),
                hat: felt(self.heard.hat),
            },
            gather: felt(self.gather),
            burst: felt(self.burst),
            turns,
            beat: place.map_or(0.0, |x| x.beat),
        }
    }

    /// Finds drops and new sections by ear alone, a moment after they come. Returns whether one
    /// just did.
    fn listen(&mut self, dt: f32) -> bool {
        let toward = |seconds: f32| 1.0 - (-dt / seconds).exp();
        let energy = 0.5 * self.heard.level + 0.5 * self.heard.bass;
        self.now += (energy - self.now) * toward(2.5);
        self.usual += (energy - self.usual) * toward(25.0);
        // Its peaks, as kicks alone leave the bass empty most of the time.
        self.bass = (self.bass * (-dt / 0.7).exp()).max(self.heard.bass);

        let is_drop = self.bare > 4.0 && self.bass > 0.5;
        if self.bass < 0.2 {
            self.bare += dt;
        } else if self.bass > 0.5 {
            self.bare = 0.0;
        }
        if is_drop {
            self.burst = 1.0;
            return true;
        }
        self.since_turn > Self::SHORTEST_TURN && (self.now - self.usual).abs() > 0.16
    }
}
