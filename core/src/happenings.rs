use std::f64::consts::TAU;

use crate::hands::Handled;
use crate::mood::Mood;
use crate::seeded_random::SeededRandom;
use crate::strikes::Struck;
use crate::vector::{Vec3, Vec4, added, cross, dot, mix, normalized, scaled, with_w};

/// The most flocks a split makes and the most predators, and how many the shader's arrays hold.
pub const MOST_GROUPS: usize = 6;
pub const MOST_PREDATORS: usize = 3;

/// What is happening to the flock on top of its resting shape, laid out as the end of the
/// shaders' uniforms. All zero, nothing is.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Happenings {
    /// How far the flock has split, how strong the wave is, how much faster than usual the
    /// smaller flocks may swim, and the wave's phase.
    pub strengths: Vec4,
    /// The way the wave rolls, and its waves per unit in radians.
    pub wave: Vec4,
    /// The way the wave lifts, square to that, and how far the flock is drawn together.
    pub lift: Vec4,
    /// The axis the flock is swirled around, as long as it is quick, and a drop as it lands.
    pub music: Vec4,
    /// How far out each ripple the viewer struck is, and the color they wash the flock with.
    pub ripples: Vec4,
    pub wash: Vec4,
    /// Where each predator is, and how much it is feared.
    pub predators: [Vec4; MOST_PREDATORS],
    /// Where the smaller flocks gather. The w is 0 for those there are not.
    pub groups: [Vec4; MOST_GROUPS],
    /// What the drums do.
    pub struck: Struck,
    /// What the viewer's hands do.
    pub handled: Handled,
}

/// Something that comes, lasts a while and goes, again and again.
#[derive(Clone)]
struct Visitor {
    random: SeededRandom,
    /// About how many seconds it stays.
    stay: f32,
    is_here: bool,
    left: f64,
    /// Whether the viewer asked for it or for its end, and for how many seconds more.
    asked: Option<(bool, f64)>,
    /// 0 gone to 1 all there, before it is smoothed.
    level: f64,
}

impl Visitor {
    /// The seconds it takes to come up, and to die down.
    const EDGE: f64 = 3.0;

    fn new(seed: u32, stay: f32) -> Self {
        Self {
            random: SeededRandom::new(seed),
            stay,
            is_here: false,
            left: 0.0,
            asked: None,
            level: 0.0,
        }
    }

    /// Moves on by `dt` seconds, there for `share` of the time. Returns whether it came just now.
    fn step(&mut self, dt: f64, share: f32) -> bool {
        self.asked = self.asked.map(|(is_here, left)| (is_here, left - dt));
        self.asked = self.asked.filter(|(_, left)| *left > 0.0);
        let share = match self.asked {
            Some((true, _)) => 1.0,
            Some((false, _)) => 0.0,
            None => share,
        };
        self.left -= dt;
        let mut came = false;
        if self.left <= 0.0 {
            let was_here = self.is_here;
            // Always one or the other at the ends, and by turns between them.
            self.is_here = share > 0.97 || (share > 0.03 && !was_here);
            came = self.is_here && !was_here;
            let long = if self.is_here {
                1.0
            } else {
                ((1.0 - share) / share.max(0.1)).clamp(0.2, 2.5)
            };
            self.left = f64::from(self.stay * long * self.random.between(0.75, 1.25));
        }
        let change = dt / Self::EDGE;
        self.level = if self.is_here {
            (self.level + change).min(1.0)
        } else {
            (self.level - change).max(0.0)
        };
        came
    }

    /// Comes or goes at once where `share` calls for it, so a viewer sees what a new mood does.
    fn heed(&mut self, share: f32) {
        if (share > 0.5) != self.is_here {
            self.is_here = share <= 0.5;
            self.left = 0.0;
        }
    }

    /// Has it come, or go, and stay so for `seconds`.
    fn ask(&mut self, is_here: bool, seconds: f64) {
        self.asked = Some((is_here, seconds));
        self.left = 0.0;
    }

    fn is_coming(&self) -> bool {
        self.asked.map_or(self.is_here, |(is_here, _)| is_here)
    }

    fn strength(&self) -> f32 {
        (self.level * self.level * (3.0 - 2.0 * self.level)) as f32
    }
}

/// A smaller flock's middle, or a predator.
#[derive(Clone, Copy, Default)]
struct Body {
    place: Vec3,
    velocity: Vec3,
}

impl Body {
    fn step(&mut self, force: Vec3, top: f32, dt: f32) {
        let velocity = added(self.velocity, scaled(force, dt));
        let speed = dot(velocity, velocity).sqrt();
        self.velocity = scaled(velocity, (top / speed.max(1e-6)).min(1.0));
        self.place = added(self.place, scaled(self.velocity, dt));
    }

    /// The way from `other` to this and how far it is.
    fn from(&self, other: &Self) -> (Vec3, f32) {
        let off = added(self.place, scaled(other.place, -1.0));
        let far = dot(off, off).sqrt().max(1e-3);
        (scaled(off, 1.0 / far), far)
    }
}

/// Decides when a wave rolls through the flock, when it splits and joins again, and when predators
/// hunt in it. The smaller flocks and the predators see each other: the ones keep apart and flee,
/// the others go for the nearest, and what comes of it is nobody's plan.
#[derive(Clone)]
pub struct Troubles {
    random: SeededRandom,
    /// The mood that says what comes and goes. The flock's own only eases there.
    wanted: Mood,
    wave: Visitor,
    split: Visitor,
    hunt: Visitor,
    now: Happenings,
    wave_turn: f64,
    wave_rate: f64,
    seconds: f64,
    groups: [Body; MOST_GROUPS],
    predators: [Body; MOST_PREDATORS],
    /// How many smaller flocks the viewer asked for, while the split they asked for lasts.
    asked_count: usize,
    /// Seconds more that the smaller flocks roam far.
    roaming: f64,
    /// How much each predator is there, 0 to 1.
    present: [f32; MOST_PREDATORS],
}

impl Troubles {
    const LONGEST_STEP: f64 = 1.0 / 30.0;
    /// How far from the center the smaller flocks roam freely.
    const WALL: f32 = 0.75;
    /// How long what the viewer asked for lasts.
    const ASKED_SECONDS: f64 = 28.0;

    pub fn new(seed: u32) -> Self {
        let mut random = SeededRandom::new(seed ^ 0x35A1_77F3);
        let groups = std::array::from_fn(|_| Body {
            place: scaled(random.direction(), 0.5),
            velocity: [0.0; 3],
        });
        let mut troubles = Self {
            random,
            wanted: Mood::RESTING,
            wave: Visitor::new(seed ^ 0x7A3D_19C5, 22.0),
            split: Visitor::new(seed ^ 0x2B99_E04F, 34.0),
            hunt: Visitor::new(seed ^ 0xC417_5D83, 26.0),
            now: Happenings::default(),
            wave_turn: 0.0,
            wave_rate: 1.0,
            seconds: 0.0,
            groups,
            predators: [Body::default(); MOST_PREDATORS],
            asked_count: 2,
            roaming: 0.0,
            present: [0.0; MOST_PREDATORS],
        };
        troubles.draw_wave();
        troubles
    }

    /// Has what comes and goes do so by `mood` from its next turn on.
    pub fn want(&mut self, mood: Mood) {
        self.wanted = mood;
    }

    /// Takes up what a new mood calls for without waiting for the next turn of each.
    pub fn heed(&mut self, mood: Mood) {
        self.wanted = mood;
        self.wave.heed(mood.wave_share());
        self.split.heed(mood.split_share());
        self.hunt.heed(mood.predator_share());
    }

    /// Has the wave roll past once every four beats of `beat` seconds.
    pub fn keep_time(&mut self, beat: f32) {
        self.wave_rate = TAU / (4.0 * f64::from(beat));
    }

    /// Splits the flock in `count`, or joins it again for None, whatever the mood.
    pub fn split_in(&mut self, count: Option<usize>) {
        self.split.ask(count.is_some(), Self::ASKED_SECONDS);
        self.asked_count = count.unwrap_or(self.asked_count);
        self.roaming = 0.0;
    }

    /// Has the smaller flocks go far and wide.
    pub fn explore(&mut self) {
        self.split_in(Some(3));
        self.roaming = Self::ASKED_SECONDS;
    }

    pub fn hunt(&mut self, is_on: bool) {
        self.hunt.ask(is_on, Self::ASKED_SECONDS);
    }

    /// Whether the flock is split or on its way there.
    pub fn is_split(&self) -> bool {
        self.split.is_coming()
    }

    pub fn is_hunted(&self) -> bool {
        self.hunt.is_coming()
    }

    pub fn step(&mut self, dt: f64, mood: Mood) -> Happenings {
        let steps = (dt / Self::LONGEST_STEP).ceil().max(1.0);
        for _ in 0..steps as usize {
            self.move_on(dt / steps, mood);
        }
        self.now
    }

    fn move_on(&mut self, dt: f64, mood: Mood) {
        self.seconds += dt;
        if self.wave.step(dt, self.wanted.wave_share()) {
            self.draw_wave();
        }
        self.wave_turn = (self.wave_turn + self.wave_rate * dt) % TAU;
        self.split.step(dt, self.wanted.split_share());
        if self.hunt.step(dt, self.wanted.predator_share()) {
            for predator in &mut self.predators {
                // From outside, so nothing is afraid of a predator that wasn't there.
                predator.place = scaled(self.random.direction(), 1.6);
                predator.velocity = [0.0; 3];
            }
        }

        let split = self.split.strength();
        self.roaming -= dt;
        let group_count = if self.split.asked.is_some() {
            self.asked_count
        } else {
            2 + (mood.division * (MOST_GROUPS - 2) as f32).round() as usize
        };
        let hunters = 1.0 + 2.0 * ((mood.energy - 0.55) / 0.35).clamp(0.0, 1.0);
        for (index, present) in self.present.iter_mut().enumerate() {
            let wanted = self.hunt.strength() * (hunters - index as f32).clamp(0.0, 1.0);
            // Comes up no faster than a visitor, however fast the mood is dragged.
            let most = (dt / Visitor::EDGE) as f32 * 2.0;
            *present += (wanted - *present).clamp(-most, most);
        }
        self.move_groups(dt as f32, mood, group_count);
        self.move_predators(dt as f32, mood, group_count, split);

        self.now.strengths = [
            split,
            self.wave.strength() * mix(0.6, 1.2, mood.energy),
            0.9 + 2.4 * mood.energy,
            self.wave_turn as f32,
        ];
        let fear = mix(0.7, 1.1, mood.energy);
        self.now.predators =
            std::array::from_fn(|i| with_w(self.predators[i].place, fear * self.present[i]));
        self.now.groups = std::array::from_fn(|i| {
            with_w(
                self.groups[i].place,
                if i < group_count { 1.0 } else { 0.0 },
            )
        });
    }

    fn draw_wave(&mut self) {
        let random = &mut self.random;
        let way = random.direction();
        // Mostly level, so it is seen from the side.
        let way = normalized([way[0], 0.35 * way[1], way[2] + 1e-3]);
        let lift = normalized(cross(cross(way, [0.0, 1.0, 0.0]), way));
        self.now.wave = with_w(way, random.between(4.5, 8.0));
        self.now.lift = with_w(lift, 0.0);
        self.wave_rate = f64::from(random.between(1.1, 1.6));
    }

    /// Each roams on its own way, keeps off the others and near the middle, and flees.
    fn move_groups(&mut self, dt: f32, mood: Mood, count: usize) {
        let before = self.groups;
        let (urge, wall) = if self.roaming > 0.0 {
            (2.5, Self::WALL + 0.4)
        } else {
            (1.0, Self::WALL)
        };
        for (index, group) in self.groups.iter_mut().enumerate() {
            let own = index as f64;
            let turn = |rate: f64| ((rate * (1.0 + 0.17 * own) * self.seconds) + 2.4 * own).sin();
            let roam = [
                turn(0.31) as f32,
                0.5 * turn(0.23) as f32,
                turn(0.27) as f32,
            ];
            let mut force = scaled(roam, urge * mix(0.12, 0.7, mood.energy));
            force = added(force, scaled(group.velocity, -0.8));
            let [x, y, z] = group.place;
            // A flatter space than a ball, as the frame is wider than high.
            force = added(force, scaled([x, 1.8 * y, z], -0.6));
            // A soft wall, or a chase would take it out of sight.
            let out = dot(group.place, group.place).sqrt();
            force = added(force, scaled(group.place, -6.0 * (out - wall).max(0.0)));
            for other in before.iter().take(count) {
                let (way, far) = group.from(other);
                if far > 2e-3 {
                    force = added(force, scaled(way, (0.32 / far).min(3.0)));
                }
            }
            for (predator, present) in self.predators.iter().zip(self.present) {
                let (way, far) = group.from(predator);
                let fear = 2.5 * present * (-(far / 0.6) * (far / 0.6)).exp();
                force = added(force, scaled(way, fear));
            }
            group.step(force, mix(0.12, 0.55, mood.energy), dt);
        }
    }

    /// Each goes for the nearest smaller flock, or for the heart of the one there is, too fast to
    /// turn at once, so it shoots through and comes back.
    fn move_predators(&mut self, dt: f32, mood: Mood, count: usize, split: f32) {
        let before = self.predators;
        for (index, predator) in self.predators.iter_mut().enumerate() {
            let turn = 0.4 * self.seconds + TAU / 3.0 * index as f64;
            let heart = Body {
                place: [0.45 * turn.cos() as f32, 0.0, 0.45 * turn.sin() as f32],
                ..Body::default()
            };
            let nearest = self.groups[..count]
                .iter()
                .min_by(|a, b| predator.from(a).1.total_cmp(&predator.from(b).1));
            let prey = nearest.filter(|_| split > 0.5).unwrap_or(&heart);
            let (way, _) = predator.from(prey);
            let mut force = scaled(way, -mix(0.5, 1.1, mood.energy));
            force = added(force, scaled(predator.velocity, -0.25));
            force = added(force, scaled(predator.place, -0.5));
            for other in &before {
                let (way, far) = predator.from(other);
                if far > 2e-3 {
                    force = added(force, scaled(way, (0.12 / far).min(1.0)));
                }
            }
            predator.step(force, mix(0.35, 0.85, mood.energy), dt);
        }
    }
}
