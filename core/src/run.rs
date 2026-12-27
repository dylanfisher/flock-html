use crate::director::{Direction, Director};
use crate::glance::Glance;
use crate::hands::{Asked, Hands};
use crate::happenings::{Happenings, MOST_GROUPS, Troubles};
use crate::hearing::{Heard, Hearing, WINDOW};
use crate::mood::Mood;
use crate::motion::{Frame, Motion};
use crate::picture::Picture;
use crate::pilot::{Keys, Pilot};
use crate::play::{Part, Play};
use crate::roam::Roam;
use crate::score::Score;
use crate::settle::Settle;
use crate::start::{Clump, MOST_CLUMPS, clumps};
use crate::strikes::Strikes;
use crate::uniforms::Uniforms;
use crate::vector::{added, scaled, with_w};
use crate::wander::Wander;

/// What one frame of the page asks for.
#[derive(Clone, Copy, Debug)]
pub struct Request {
    /// Real seconds since the last frame.
    pub dt: f64,
    /// Whether the flock moves, or slows to a stop and stays.
    pub moves: bool,
    pub width: f32,
    pub height: f32,
    pub slices: u32,
}

/// One run of the flock, from its start to when the page closes: what the page steps, and what
/// the GPU reads after each step.
#[derive(Clone)]
pub struct Run {
    wander: Wander,
    troubles: Troubles,
    strikes: Strikes,
    /// The mood the viewer picked, and the one the flock is in on its way there.
    wanted: Mood,
    mood: Mood,
    director: Director,
    hearing: Hearing,
    /// What was heard last, or None while no music plays.
    heard: Option<Heard>,
    /// The track that plays, if it could be read ahead, and how far into it the music is.
    score: Option<Score>,
    song_seconds: f32,
    pilot: Pilot,
    keys: Keys,
    play: Play,
    hands: Hands,
    roam: Roam,
    /// The last picture shown, which is what the viewer touches, and its frame's shape.
    shown: Picture,
    aspect: f32,
    /// Which of the ways to split the viewer picked last.
    split: Part,
    /// Whether the camera belongs to one of the smaller flocks and not to the middle.
    follows: bool,
    /// Whether the viewer moved the camera and it hasn't gone back yet, and whether it is to stay
    /// until the viewer hands it back.
    is_moved: bool,
    stays: bool,
    /// Seconds since the viewer last did anything to the flock or the camera.
    rested: f32,
    motion: Motion,
    settle: Settle,
    opening: Picture,
    shown_seconds: f64,
    pub uniforms: Uniforms,
    pub glance: Glance,
    /// Where the page puts the newest sound before it calls `hear`.
    pub sound: [f32; WINDOW],
    pub clumps: [Clump; MOST_CLUMPS],
}

impl Run {
    /// How long the viewer rests before the camera goes its own way again, and how long that takes.
    const REST_SECONDS: f32 = 5.0;
    const RESUME_SECONDS: f32 = 12.0;
    /// How long it takes when the viewer hands it back.
    const RETURN_SECONDS: f32 = 3.0;
    /// How long the flock takes to come up from black.
    pub const FADE_SECONDS: f64 = 2.0;
    /// The most of a slow frame that counts toward the fade.
    const LONGEST_FADE: f64 = 0.25;
    /// How long a change of mood takes to be two thirds done.
    const MOOD_SECONDS: f64 = 1.5;
    /// How long a new shape the viewer strikes takes to form.
    const SHAPE_SECONDS: f64 = 3.0;

    /// `seed` picks the wander, and `flock_seed` where the particles start.
    pub fn new(seed: u32, flock_seed: u32) -> Self {
        let mut wander = Wander::new(seed);
        let opening = wander.step(0.0, Mood::RESTING);
        let mut motion = Motion::new(flock_seed);
        // Holds the satellites, which the particles are seeded around.
        let uniforms = motion.step(&opening, Happenings::default(), 0.0, Self::unseen(1));
        let glance = wander.glance(&opening, Happenings::default());
        Self {
            wander,
            troubles: Troubles::new(seed),
            strikes: Strikes::new(seed),
            wanted: Mood::RESTING,
            mood: Mood::RESTING,
            director: Director::new(seed),
            hearing: Hearing::default(),
            heard: None,
            score: None,
            song_seconds: 0.0,
            pilot: Pilot::default(),
            keys: Keys::default(),
            play: Play::default(),
            hands: Hands::default(),
            roam: Roam::default(),
            shown: opening,
            aspect: 16.0 / 9.0,
            split: Part::Split,
            follows: false,
            is_moved: false,
            stays: false,
            rested: 0.0,
            motion,
            settle: Settle::new(),
            opening,
            shown_seconds: 0.0,
            uniforms,
            glance,
            sound: [0.0; WINDOW],
            clumps: clumps(flock_seed),
        }
    }

    /// Steps the flock by the longest step without showing it, so it is first shown formed and
    /// not as the clumps it is seeded as.
    pub fn form(&mut self, slices: u32) {
        self.uniforms = self.motion.step(
            &self.opening,
            Happenings::default(),
            Motion::LONGEST_STEP,
            Self::unseen(slices),
        );
    }

    /// Moves on to the next frame.
    pub fn step(&mut self, request: Request) {
        let settled = self.settle.step(request.dt, request.moves);
        self.play.step(settled.clamp(0.0, Wander::LONGEST_STEP));
        let dt = settled * self.play.pace();
        self.shown_seconds += settled.clamp(0.0, Self::LONGEST_FADE);
        let fade = (self.shown_seconds / Self::FADE_SECONDS).min(1.0) as f32;
        let frame = Frame {
            width: request.width,
            height: request.height,
            slices: request.slices,
            fade_in: fade * fade * (3.0 - 2.0 * fade),
        };
        let stepped = dt.clamp(0.0, Wander::LONGEST_STEP);
        let share = 1.0 - (-stepped / Self::MOOD_SECONDS).exp();
        let mut direction = self.direct(stepped);
        self.play.conduct(&mut direction);
        self.aspect = request.width / request.height;
        let (handled, asked) = self.hands.step(request.dt, &self.shown, self.aspect);
        self.answer(asked);
        direction.gather = direction.gather.max(asked.gather);
        let wanted = direction.mood(self.wanted);
        self.mood = self.mood.mixed(wanted, share as f32);
        let mut picture = self.wander.step(dt, self.mood);
        direction.direct(&mut picture);
        self.play.paint(&mut picture);
        self.troubles.want(wanted);
        let mut happenings = self.troubles.step(stepped, self.mood);
        let Heard {
            kick, snare, hat, ..
        } = direction.heard;
        let swirl = added(asked.swirl, [0.0, self.play.level(Part::Swirl), 0.0]);
        happenings.music = with_w(swirl, direction.burst);
        happenings.handled = handled;
        let [x, y, z, _] = happenings.groups[0];
        // In a split flock the middle is empty.
        let heart = scaled([x, y, z], happenings.strengths[0]);
        // The seconds that `Motion` moves the flock by, as a push is a speed over them.
        let flock_dt = dt.clamp(0.0, Motion::LONGEST_STEP);
        happenings.struck =
            self.strikes
                .step(settled as f32, flock_dt as f32, [kick, snare, hat], heart);
        happenings.lift[3] = direction.gather;
        let wave = &mut happenings.strengths[1];
        *wave = wave.max(1.6 * self.play.level(Part::Wave));
        happenings.ripples = self.play.ripples();
        happenings.wash = self.play.wash();
        self.glance = self.wander.glance(&picture, happenings);
        // It slows under a finger, so what is touched stays there.
        let held = if self.hands.is_touching() { 0.15 } else { 1.0 };
        let freedom = self.release(request.dt as f32).min(held);
        self.roam.step(dt, self.mood, freedom, &mut picture);
        // By the page's time and not the flock's, so a viewer can fly round a paused flock.
        self.fly_on(request.dt, happenings, &mut picture);
        (self.glance.level, self.glance.kick) = (direction.heard.level, kick);
        self.uniforms = self.motion.step(&picture, happenings, dt, frame);
    }

    /// Does what the hands asked for beyond their own pull.
    fn answer(&mut self, asked: Asked) {
        for place in asked.taps.into_iter().flatten() {
            self.strikes.tap(place);
        }
        if asked.burst > 0.0 {
            self.play.burst(asked.burst);
        }
        if let Some(is_split) = asked.split
            && is_split != self.troubles.is_split()
        {
            self.split = Part::Split;
            self.troubles.split_in(is_split.then_some(2));
        }
        if asked.wants_new_shape {
            self.play(Part::Shape, true);
        }
    }

    /// Puts finger `index` on the frame at `at`, from -1 to 1 across and up, or lifts it.
    pub fn touch(&mut self, index: usize, at: [f32; 2], is_down: bool) {
        self.hands.touch(index, at, is_down, self.aspect);
    }

    /// Tips the screen, as `Hands::tip`.
    pub fn tip(&mut self, lean: [f32; 2]) {
        self.hands.tip(lean);
    }

    /// Whether the last step left the flock still, so the next frame would be the same.
    pub fn is_still(&self) -> bool {
        self.settle.is_still() && self.pilot.is_idle() && self.hands.is_idle()
    }

    fn direct(&mut self, dt: f64) -> Direction {
        let place = self.score.as_ref().map(|x| x.place(self.song_seconds));
        let direction = self.director.step(dt, self.heard, place);
        if direction.turns {
            self.wander.skip(Director::TURN_SECONDS);
            self.troubles.heed(direction.mood(self.wanted));
        }
        if direction.beat > 0.0 {
            self.troubles.keep_time(direction.beat);
        }
        direction
    }

    fn fly_on(&mut self, dt: f64, happenings: Happenings, picture: &mut Picture) {
        self.follows &= self.troubles.is_split();
        let [x, y, z, _] = happenings.groups[0];
        let focus = if self.follows { [x, y, z] } else { [0.0; 3] };
        self.pilot.step(dt, self.keys, focus, picture);
        self.glance.momentum = self.pilot.momentum;
        self.glance.is_flown = if self.pilot.is_flying() { 1.0 } else { 0.0 };
        self.hands.turn(picture);
        self.shown = *picture;
    }

    /// Hands the camera to the viewer, or takes it back.
    pub fn fly(&mut self, is_flying: bool) {
        if is_flying {
            self.pilot.take();
        } else {
            self.pilot.leave(Self::RETURN_SECONDS);
        }
        (self.stays, self.is_moved) = (is_flying, false);
        self.keys = Keys::default();
        self.follows = false;
    }

    /// Notes that the viewer moves the camera, which then goes back by itself after a while.
    fn take_camera(&mut self) {
        if !self.pilot.is_flying() {
            self.pilot.take();
            self.follows = false;
        }
        (self.is_moved, self.rested) = (true, 0.0);
    }

    /// Goes further off, or nearer below 0, as `Pilot::zoom`.
    pub fn zoom(&mut self, amount: f32) {
        self.take_camera();
        self.pilot.zoom(amount);
    }

    /// Moves on by `dt` seconds and gives how freely the camera goes its own way, 0 to 1. Once the
    /// viewer has rested, it picks up again very slowly.
    fn release(&mut self, dt: f32) -> f32 {
        let is_busy = self.hands.is_touching() || self.keys.is_moving();
        self.rested = if is_busy { 0.0 } else { self.rested + dt };
        self.is_moved |= self.hands.is_looking();
        let since = self.rested - Self::REST_SECONDS;
        let release = match (self.stays, self.is_moved) {
            (true, _) => 0.0,
            (_, true) => (since / Self::RESUME_SECONDS).clamp(0.0, 1.0),
            _ => 1.0,
        };
        if release > 0.0 && self.pilot.is_flying() {
            self.pilot.leave(Self::RESUME_SECONDS);
        }
        self.is_moved &= release < 1.0;
        self.hands.release(release);
        release
    }

    /// Has the automatic camera roam about, or only drift.
    pub fn roam(&mut self, is_on: bool) {
        self.roam.turn_on(is_on);
    }

    /// What the viewer holds down from now on.
    pub fn hold(&mut self, keys: Keys) {
        if keys.is_moving() {
            self.take_camera();
        }
        self.keys = keys;
    }

    /// Strikes a part, or lets it go.
    pub fn play(&mut self, part: Part, is_down: bool) {
        self.play.press(part, is_down);
        self.rested = 0.0;
        if !is_down {
            return;
        }
        match part {
            Part::Split | Part::Scatter | Part::Explore => {
                let is_undone = self.troubles.is_split() && self.split == part;
                self.split = part;
                match part {
                    _ if is_undone => self.troubles.split_in(None),
                    Part::Split => self.troubles.split_in(Some(2)),
                    Part::Scatter => self.troubles.split_in(Some(MOST_GROUPS)),
                    _ => self.troubles.explore(),
                }
            }
            Part::Hunt => self.troubles.hunt(!self.troubles.is_hunted()),
            Part::Follow => {
                if !self.pilot.is_flying() {
                    self.pilot.take();
                }
                self.stays = true;
                self.follows = !self.follows;
                if self.follows && !self.troubles.is_split() {
                    self.split = Part::Split;
                    self.troubles.split_in(Some(2));
                }
            }
            Part::Shape => {
                self.play.ripple();
                self.wander.skip(Self::SHAPE_SECONDS);
            }
            _ => {}
        }
    }

    /// Hears the `sound` the page just wrote, at `rate` samples a second and `dt` seconds after
    /// the last. `song_seconds` is how far into the score's track it lies.
    pub fn hear(&mut self, rate: f32, dt: f32, song_seconds: f32) {
        self.heard = Some(self.hearing.hear(&self.sound, rate, dt));
        self.song_seconds = song_seconds;
    }

    /// Starts on other music, with its score if there is one.
    pub fn change_music(&mut self, score: Option<Score>) {
        self.hearing = Hearing::default();
        self.heard = None;
        self.score = score;
        self.song_seconds = 0.0;
    }

    /// Takes the music for paused until it is heard again.
    pub fn hush(&mut self) {
        self.heard = None;
    }

    /// Has the flock ease into another mood.
    pub fn set_mood(&mut self, mood: Mood) {
        self.wanted = mood;
        self.troubles.heed(mood);
    }

    fn unseen(slices: u32) -> Frame {
        Frame {
            width: 1920.0,
            height: 1080.0,
            slices,
            fade_in: 0.0,
        }
    }
}
