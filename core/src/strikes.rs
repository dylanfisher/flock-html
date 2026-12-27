use crate::seeded_random::SeededRandom;
use crate::vector::{Vec3, Vec4, added, scaled, with_w};

/// How many of a kick's waves, flashes and hats may be seen at once.
const WAVES: usize = 4;
const FLASHES: usize = 4;
const HATS: usize = 2;

/// What the drums do to the flock, laid out as a part of the shaders' `Happenings`. All zero,
/// nothing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Struck {
    /// Each kick's wave: how far out its front is, how far it carries what it passes, its light, and
    /// the dark it leaves in the middle.
    pub waves: [Vec4; WAVES],
    /// Where each flash started, and how many seconds ago.
    pub flashes: [Vec4; FLASHES],
    pub flash_sizes: Vec4,
    /// The kick's throw, the snare's and the hats': the push a particle thrown at strength 1 gets
    /// now, the speed it has from it, its light, and which throw it is.
    pub kick: Vec4,
    pub snare: Vec4,
    pub hats: [Vec4; HATS],
}

/// How the speed a throw gives runs its course.
#[derive(Clone, Copy)]
enum Course {
    /// Out in 30 ms and back as far in a quarter second, so a kick on every beat shakes the flock and
    /// leaves it as tight as it was.
    Kick,
    /// Out in 40 ms, and left to the flock's own forces.
    Snare,
    /// A small jolt out and back within a tenth of a second.
    Hat,
}

fn eased(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Course {
    /// How long it lasts, with its light.
    fn seconds(self) -> f32 {
        match self {
            Self::Kick => 0.27,
            Self::Snare => 0.45,
            Self::Hat => 0.28,
        }
    }

    /// The speed `t` seconds in, as a share of the most.
    fn speed(self, t: f32) -> f32 {
        match self {
            Self::Kick => {
                const BACK: f32 = (0.03 + 0.1) / (0.1 + 0.14);
                if t < 0.13 {
                    eased(t / 0.03) - (1.0 + BACK) * eased((t - 0.03) / 0.1)
                } else {
                    -BACK * (1.0 - eased((t - 0.13) / 0.14))
                }
            }
            Self::Snare => eased(t / 0.04),
            Self::Hat => {
                let x = (t - 0.04) / 0.02;
                -2.0 * x * (-x * x).exp()
            }
        }
    }

    /// The share of the speed that may still pass the flock's top speed.
    fn allowed(self, t: f32) -> f32 {
        match self {
            Self::Snare => (-(t - 0.04).max(0.0) / 0.12).exp(),
            _ => 1.0,
        }
    }

    fn light(self, t: f32) -> f32 {
        match self {
            Self::Kick => 0.0,
            Self::Snare => 1.8 * eased(t / 0.04) * self.allowed(t),
            Self::Hat => 3.0 * eased(t / 0.03) * (1.0 - eased((t - 0.05) / 0.23)),
        }
    }

    /// The most speed at size 1, in units a second.
    fn most(self) -> f32 {
        match self {
            Self::Kick => 3.5,
            Self::Snare => 2.4,
            Self::Hat => 0.05 / 0.02,
        }
    }
}

#[derive(Clone, Copy)]
struct Throw {
    course: Course,
    age: f32,
    size: f32,
    /// The speed it gave by the last step.
    speed: f32,
    which: u32,
}

impl Throw {
    fn new(course: Course) -> Self {
        Self {
            course,
            age: f32::INFINITY,
            size: 0.0,
            speed: 0.0,
            which: 0,
        }
    }

    fn is_over(&self) -> bool {
        self.age > self.course.seconds()
    }

    fn start(&mut self, size: f32, which: u32) {
        (self.age, self.size, self.which) = (0.0, size, which);
    }

    fn step(&mut self, dt: f32) -> Vec4 {
        if self.is_over() {
            return [0.0; 4];
        }
        self.age += dt;
        let is_over = self.is_over();
        let speed = if is_over {
            0.0
        } else {
            self.size * self.course.most() * self.course.speed(self.age)
        };
        // A snare's speed isn't taken back.
        let is_kept = is_over && matches!(self.course, Course::Snare);
        let push = if is_kept { 0.0 } else { speed - self.speed };
        self.speed = speed;
        [
            if dt > 0.0 { push / dt } else { 0.0 },
            speed.abs() * self.course.allowed(self.age),
            self.size * self.course.light(self.age),
            self.which as f32,
        ]
    }
}

#[derive(Clone, Copy)]
struct Spread {
    age: f32,
    size: f32,
    place: Vec3,
}

impl Spread {
    const NONE: Self = Self {
        age: f32::INFINITY,
        size: 0.0,
        place: [0.0; 3],
    };
}

/// A drum: how loud it was a step ago, and since when it has struck.
#[derive(Clone, Copy)]
struct Drum {
    level: f32,
    since: f32,
}

impl Drum {
    /// How long a strike may still grow, as it is heard before it is known how hard it is.
    const GROWS: f32 = 0.05;
    const SHORTEST_GAP: f32 = 0.08;

    /// Whether it strikes now, and how hard the strike under way is if it may still grow.
    fn step(&mut self, level: f32, dt: f32) -> (bool, Option<f32>) {
        self.since += dt;
        let strikes = level > self.level + 0.05 && self.since > Self::SHORTEST_GAP;
        if strikes {
            self.since = 0.0;
        }
        self.level = level;
        (strikes, (self.since <= Self::GROWS).then_some(level))
    }
}

/// Answers each drum as the music player's flock does: a kick sends a wave out from the middle and
/// throws every particle its own way, a snare throws them to one side and then the other, a hat makes
/// a few jump and glint, and from a kick or a snare a flash runs out through the flock.
#[derive(Clone)]
pub struct Strikes {
    random: SeededRandom,
    drums: [Drum; 3],
    kick: Throw,
    snare: Throw,
    hats: [Throw; HATS],
    waves: [Spread; WAVES],
    flashes: [Spread; FLASHES],
    /// How many throws, waves and flashes there have been.
    thrown: u32,
    next_wave: usize,
    next_flash: usize,
}

impl Strikes {
    /// How fast a wave goes, in units a second, how far it carries what it passes, and its light.
    const WAVE_SPEED: f32 = 3.2;
    const WAVE_DEPTH: f32 = 0.3;
    const WAVE_LIGHT: f32 = 2.2;
    /// How long until a wave has left the flock, and a flash has died out.
    const WAVE_SECONDS: f32 = 0.7;
    const FLASH_SECONDS: f32 = 0.9;
    /// A flash fainter than this isn't lit.
    const FAINTEST: f32 = 0.1;
    /// The shaders' numbers for throws start over after this many.
    const NUMBERS: u32 = 4096;

    pub fn new(seed: u32) -> Self {
        Self {
            random: SeededRandom::new(seed ^ 0x19F3_6B27),
            drums: [Drum {
                level: 0.0,
                since: f32::INFINITY,
            }; 3],
            kick: Throw::new(Course::Kick),
            snare: Throw::new(Course::Snare),
            hats: [Throw::new(Course::Hat); HATS],
            waves: [Spread::NONE; WAVES],
            flashes: [Spread::NONE; FLASHES],
            thrown: 0,
            next_wave: 0,
            next_flash: 0,
        }
    }

    /// Moves on by `dt` of the flock's seconds, `heard_dt` of the listener's, with the kick, the snare
    /// and the hat as loud as `levels`. Flashes start around `heart`.
    pub fn step(&mut self, heard_dt: f32, dt: f32, levels: [f32; 3], heart: Vec3) -> Struck {
        self.strike(heard_dt, levels, heart);
        for spread in self.waves.iter_mut().chain(&mut self.flashes) {
            spread.age += dt;
        }
        let mut struck = Struck {
            kick: self.kick.step(dt),
            snare: self.snare.step(dt),
            ..Struck::default()
        };
        for (out, hat) in struck.hats.iter_mut().zip(&mut self.hats) {
            *out = hat.step(dt);
        }
        for (out, wave) in struck.waves.iter_mut().zip(&self.waves) {
            if wave.age < Self::WAVE_SECONDS {
                // Only a hard kick darkens the flock.
                let dark = 0.5 * eased((wave.size - 0.55) / 0.5) * (-wave.age / 0.2).exp();
                *out = [
                    Self::WAVE_SPEED * wave.age,
                    Self::WAVE_DEPTH * wave.size,
                    Self::WAVE_LIGHT * wave.size,
                    dark * eased(wave.age / 0.03),
                ];
            }
        }
        for (i, flash) in self.flashes.iter().enumerate() {
            if flash.age < Self::FLASH_SECONDS {
                struck.flashes[i] = with_w(flash.place, flash.age);
                struck.flash_sizes[i] = flash.size;
            }
        }
        struck
    }

    fn strike(&mut self, heard_dt: f32, levels: [f32; 3], heart: Vec3) {
        let [kick, snare, hat] = std::array::from_fn(|i| self.drums[i].step(levels[i], heard_dt));
        if kick.0 {
            let size = levels[0];
            self.next_wave = (self.next_wave + 1) % WAVES;
            self.waves[self.next_wave] = Spread {
                age: 0.0,
                size,
                place: [0.0; 3],
            };
            // One that still runs is left to end, or its push would.
            if self.kick.is_over() {
                let which = self.count();
                self.kick.start(size, which);
            }
            self.flash(size, heart, 0.35);
        } else if let Some(size) = kick.1 {
            let wave = &mut self.waves[self.next_wave];
            wave.size = wave.size.max(size);
            self.kick.size = self.kick.size.max(size);
        }
        if snare.0 {
            let size = levels[1];
            if self.snare.is_over() || self.snare.age > 0.12 {
                self.snare.speed = 0.0;
                // Numbered on their own, as every other one goes the other way.
                self.snare
                    .start(size, (self.snare.which + 1) % Self::NUMBERS);
            }
            self.flash(0.8 * size, heart, 0.6);
        }
        if hat.0 {
            let which = self.count();
            // The older of the two gives way.
            let older = usize::from(self.hats[1].age > self.hats[0].age);
            self.hats[older].speed = 0.0;
            self.hats[older].start(levels[2], which);
        }
    }

    fn count(&mut self) -> u32 {
        self.thrown = (self.thrown + 1) % Self::NUMBERS;
        self.thrown
    }

    /// Lights a flash at `place`, where the viewer tapped.
    pub fn tap(&mut self, place: Vec3) {
        self.next_flash = (self.next_flash + 1) % FLASHES;
        self.flashes[self.next_flash] = Spread {
            age: 0.0,
            size: 1.0,
            place,
        };
    }

    /// Lights a flash within `reach` of the flock's heart.
    fn flash(&mut self, size: f32, heart: Vec3, reach: f32) {
        if size < Self::FAINTEST {
            return;
        }
        let far = reach * self.random.between(0.4, 1.0);
        self.next_flash = (self.next_flash + 1) % FLASHES;
        self.flashes[self.next_flash] = Spread {
            age: 0.0,
            size,
            place: added(heart, scaled(self.random.direction(), far)),
        };
    }
}
