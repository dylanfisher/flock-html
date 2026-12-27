use std::f32::consts::{PI, TAU};

use crate::camera::{axes, under};
use crate::picture::Picture;
use crate::pilot::eye;
use crate::vector::{Vec3, Vec4, added, dot, scaled, with_w};

/// How many fingers are followed, and how many the shaders' arrays hold.
pub const FINGERS: usize = 5;
/// How many turn the camera. Fewer never do, so playing with the flock doesn't move the view.
const LOOKING: usize = 3;

/// What the viewer's hands do to the flock, laid out as a part of the shaders' `Happenings`. All
/// zero, nothing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Handled {
    /// Where the camera is, as a finger reaches all that lies under it.
    pub eye: Vec4,
    /// The pull toward the low side of a tipped screen, and how much faster it lets the flock go.
    pub lean: Vec4,
    /// Where each finger is, and how hard it draws the flock there, or below 0 pushes it away.
    pub places: [Vec4; FINGERS],
    /// How fast each finger goes, and its light.
    pub moves: [Vec4; FINGERS],
}

/// What the hands ask for beyond their own pull, in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asked {
    /// How far a pinch draws the flock together, 0 to 1, and how hard one let go throws it open.
    pub gather: f32,
    pub burst: f32,
    /// The axis two twisting fingers swirl the flock around, as long as they are quick.
    pub swirl: Vec3,
    /// To split in two, or to join again.
    pub split: Option<bool>,
    pub wants_new_shape: bool,
    /// Where the screen was tapped.
    pub taps: [Option<Vec3>; FINGERS],
}

#[derive(Clone, Copy, Default)]
struct Finger {
    /// Where on the screen, from -1 to 1 across and up.
    at: [f32; 2],
    /// Where it was a frame ago.
    last: [f32; 2],
    is_down: bool,
    /// Whether it came down, or was lifted, since the last frame.
    is_new: bool,
    is_lifted: bool,
    /// Whether it came down again within one frame, so the first tap was never stepped.
    is_again: bool,
    /// Seconds since it came down, and how far it has gone in half screen heights.
    age: f32,
    travel: f32,
    place: Vec3,
    velocity: Vec3,
    pull: f32,
    light: f32,
    is_flung: bool,
    is_struck: bool,
}

/// Two fingers, against how they were when the second came down.
#[derive(Clone, Copy)]
struct Pair {
    gap: f32,
    angle: f32,
    /// Whether it has split or joined the flock, which it does once.
    is_spent: bool,
}

/// Lets the viewer handle the flock. A finger carries what is under it along, one that rests gathers
/// the flock, and one that is flicked away flings it. Two squeeze it, pull it in two and swirl it, three
/// turn the camera, and a tipped screen pours it to the low side.
#[derive(Clone, Default)]
pub struct Hands {
    fingers: [Finger; FINGERS],
    pair: Option<Pair>,
    squeeze: f32,
    /// Radians a second, turning left.
    twist: f32,
    /// Whether the fingers turn the camera and not the flock.
    is_looking: bool,
    /// How far the camera was turned round and over.
    orbit: [f32; 2],
    /// How freely the camera goes back from there, 0 to 1.
    release: f32,
    wanted_lean: [f32; 2],
    lean: [f32; 2],
    /// Seconds since the last tap.
    since_tap: f32,
}

fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

impl Finger {
    const TAP_SECONDS: f32 = 0.3;
    const TAP_TRAVEL: f32 = 0.05;
    /// How hard a tap knocks the flock away.
    const STRIKE: f32 = -5.0;
    /// The least speed of a fling, and the most, in units a second.
    const FLING: f32 = 0.9;
    const FASTEST: f32 = 5.0;
    /// How far from the middle a flung finger's pull goes.
    const FARTHEST: f32 = 1.3;

    /// Moves on by `dt` seconds, with `on` giving the place under a point of the screen. Returns
    /// whether it was a tap that ended now.
    fn step(&mut self, dt: f32, on: impl Fn([f32; 2]) -> Vec3) -> bool {
        let toward = |seconds: f32| 1.0 - (-dt / seconds).exp();
        if std::mem::take(&mut self.is_new) {
            (self.place, self.velocity, self.last) = (on(self.at), [0.0; 3], self.at);
            (self.pull, self.is_flung) = (0.0, false);
        }
        if self.is_down {
            self.age += dt;
            self.light += (1.0 - self.light) * toward(0.1);
            // Under the camera as it is now, so a camera that turns isn't a finger that moves.
            self.place = on(self.at);
            let moved = scaled(added(self.place, scaled(on(self.last), -1.0)), 1.0 / dt);
            self.last = self.at;
            let change = added(moved, scaled(self.velocity, -1.0));
            self.velocity = added(self.velocity, scaled(change, toward(0.05)));
            let rests = self.age > 0.2 && length(self.velocity) < 0.3;
            let (wanted, seconds) = if rests { (1.0, 0.5) } else { (0.25, 0.15) };
            self.pull += (wanted - self.pull) * toward(seconds);
            return false;
        }
        let mut is_tap = false;
        if std::mem::take(&mut self.is_lifted) {
            let speed = length(self.velocity);
            is_tap = self.age < Self::TAP_SECONDS && self.travel < Self::TAP_TRAVEL;
            self.is_flung = !is_tap && speed > Self::FLING;
            if self.is_flung {
                self.velocity = scaled(self.velocity, (Self::FASTEST / speed).min(1.3));
                self.pull = 1.0;
            } else {
                self.velocity = [0.0; 3];
                // What was gathered springs open, the wider the longer it was held.
                self.pull = if is_tap {
                    Self::STRIKE
                } else {
                    -1.6 * self.pull
                };
                self.is_struck = is_tap;
            }
            self.light = 1.0;
        }
        let place = added(self.place, scaled(self.velocity, dt));
        self.place = scaled(place, (Self::FARTHEST / length(place).max(1e-3)).min(1.0));
        self.velocity = scaled(self.velocity, (-dt / 0.45).exp());
        let seconds = match (self.is_flung, self.is_struck) {
            (true, _) => 0.5,
            (_, true) => 0.2,
            _ => 0.12,
        };
        let fade = (-dt / seconds).exp();
        self.pull *= fade;
        self.light *= fade;
        if self.light < 1e-3 {
            (self.pull, self.light) = (0.0, 0.0);
        }
        is_tap
    }
}

impl Hands {
    const LONGEST_STEP: f32 = 0.1;
    const DOUBLE_TAP_SECONDS: f32 = 0.35;
    /// How long the camera takes to go back to its own way.
    const RETURN_SECONDS: f32 = 5.0;
    const STEEPEST: f32 = 1.35;

    /// Puts finger `index` down or moves it, `at` from -1 to 1 across and up, or lifts it.
    pub fn touch(&mut self, index: usize, at: [f32; 2], is_down: bool, aspect: f32) {
        let finger = &mut self.fingers[index];
        if is_down && !finger.is_down {
            *finger = Finger {
                light: finger.light,
                is_new: true,
                is_again: finger.is_lifted,
                ..Finger::default()
            };
        } else if finger.is_down {
            let [across, up] = [0, 1].map(|i| at[i] - finger.at[i]);
            finger.travel += (across * aspect).hypot(up);
        }
        finger.is_lifted |= finger.is_down && !is_down;
        (finger.at, finger.is_down) = (at, is_down);
    }

    /// Tips the screen: how far down its right side and its top are, each from -1 to 1.
    pub fn tip(&mut self, lean: [f32; 2]) {
        self.wanted_lean = lean.map(|x| x.clamp(-1.0, 1.0));
    }

    /// Leaves the camera where it is turned to at 0, and has it go back to its own way up to 1.
    pub fn release(&mut self, release: f32) {
        self.release = release;
    }

    /// Whether fingers turn the camera.
    pub fn is_looking(&self) -> bool {
        self.is_looking
    }

    pub fn is_touching(&self) -> bool {
        self.fingers.iter().any(|x| x.is_down)
    }

    /// Whether nothing the hands did still goes on.
    pub fn is_idle(&self) -> bool {
        self.fingers.iter().all(|x| !x.is_down && x.light == 0.0)
    }

    /// Moves on by `dt` seconds. `picture` is the last one shown, `aspect` times as wide as high.
    pub fn step(&mut self, dt: f64, picture: &Picture, aspect: f32) -> (Handled, Asked) {
        let dt = (dt as f32).clamp(1e-3, Self::LONGEST_STEP);
        let mut asked = Asked::default();
        self.since_tap += dt;
        self.look(dt, aspect);
        for (finger, tap) in self.fingers.iter_mut().zip(&mut asked.taps) {
            let is_tap = finger.step(dt, |at| under(picture, aspect, at));
            if self.is_looking {
                (finger.velocity, finger.pull, finger.light) = ([0.0; 3], 0.0, 0.0);
            } else if is_tap {
                *tap = Some(finger.place);
                asked.wants_new_shape |=
                    finger.is_again || self.since_tap < Self::DOUBLE_TAP_SECONDS;
                self.since_tap = 0.0;
            }
        }
        self.pair_up(dt, aspect, &mut asked);
        let (right, up, back) = axes(picture);
        asked.gather = self.squeeze;
        asked.swirl = scaled(back, (self.twist / 3.0).clamp(-1.5, 1.5));

        for (lean, wanted) in self.lean.iter_mut().zip(self.wanted_lean) {
            *lean += (wanted - *lean) * (1.0 - (-dt / 0.15).exp());
        }
        let [across, over] = self.lean;
        let mut handled = Handled {
            eye: with_w(eye(picture), 0.0),
            lean: with_w(
                added(scaled(right, 1.6 * across), scaled(up, 1.6 * over)),
                0.5 * across.hypot(over),
            ),
            ..Handled::default()
        };
        for (i, finger) in self.fingers.iter().enumerate() {
            handled.places[i] = with_w(finger.place, finger.pull);
            handled.moves[i] = with_w(finger.velocity, finger.light);
        }
        (handled, asked)
    }

    /// Turns the camera of `picture` as the viewer has.
    pub fn turn(&self, picture: &mut Picture) {
        picture.camera_azimuth += self.orbit[0];
        picture.camera_elevation =
            (picture.camera_elevation + self.orbit[1]).clamp(-Self::STEEPEST, Self::STEEPEST);
    }

    /// Has three fingers that slide turn the camera. They leave the flock alone, and so does what is
    /// left of them, until the last is lifted.
    fn look(&mut self, dt: f32, aspect: f32) {
        let down = self.fingers.iter().filter(|x| x.is_down).count();
        self.is_looking = down >= LOOKING || (self.is_looking && down > 0);
        if down < LOOKING {
            for turned in &mut self.orbit {
                *turned *= (-dt * self.release / Self::RETURN_SECONDS).exp();
            }
            return;
        }
        let slid = self.fingers.iter().filter(|x| x.is_down && !x.is_new);
        let [across, up] = slid.fold([0.0; 2], |sum: [f32; 2], x| {
            std::array::from_fn(|i| sum[i] + (x.at[i] - x.last[i]) / down as f32)
        });
        // The flock turns with the fingers, so the camera goes the other way.
        self.orbit[0] -= 1.3 * across * aspect.min(1.0);
        self.orbit[1] = (self.orbit[1] - 1.1 * up).clamp(-Self::STEEPEST, Self::STEEPEST);
    }

    fn pair_up(&mut self, dt: f32, aspect: f32, asked: &mut Asked) {
        let toward = |seconds: f32| 1.0 - (-dt / seconds).exp();
        let mut down = self.fingers.iter().filter(|x| x.is_down);
        let both = [down.next(), down.next(), down.next()];
        let [Some(a), Some(b), None] = both else {
            if self.pair.take().is_some() && self.squeeze > 0.25 {
                asked.burst = 0.2 + 0.8 * self.squeeze;
            }
            self.squeeze *= (-dt / 0.12).exp();
            self.twist *= (-dt / 0.4).exp();
            return;
        };
        let across = (b.at[0] - a.at[0]) * aspect;
        let over = b.at[1] - a.at[1];
        let (gap, angle) = (across.hypot(over), over.atan2(across));
        let pair = self.pair.get_or_insert(Pair {
            gap: gap.max(0.2),
            angle,
            is_spent: false,
        });
        let ratio = gap / pair.gap;
        let turned = (angle - pair.angle + PI).rem_euclid(TAU) - PI;
        self.twist += (turned / dt - self.twist) * toward(0.1);
        self.squeeze += (((0.9 - ratio) / 0.5).clamp(0.0, 1.0) - self.squeeze) * toward(0.06);
        pair.angle = angle;
        if !pair.is_spent && !(0.5..1.7).contains(&ratio) {
            pair.is_spent = true;
            asked.split = Some(ratio > 1.0);
        }
    }
}
