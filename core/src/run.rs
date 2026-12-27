use crate::glance::Glance;
use crate::motion::{Frame, Motion};
use crate::picture::Picture;
use crate::settle::Settle;
use crate::start::{Clump, MOST_CLUMPS, clumps};
use crate::uniforms::Uniforms;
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
    motion: Motion,
    settle: Settle,
    opening: Picture,
    shown_seconds: f64,
    pub uniforms: Uniforms,
    pub glance: Glance,
    pub clumps: [Clump; MOST_CLUMPS],
}

impl Run {
    /// How long the flock takes to come up from black.
    pub const FADE_SECONDS: f64 = 2.0;
    /// The most of a slow frame that counts toward the fade.
    const LONGEST_FADE: f64 = 0.25;

    /// `seed` picks the wander, and `flock_seed` where the particles start.
    pub fn new(seed: u32, flock_seed: u32) -> Self {
        let mut wander = Wander::new(seed);
        let opening = wander.step(0.0);
        let mut motion = Motion::new(flock_seed);
        // Holds the satellites, which the particles are seeded around.
        let uniforms = motion.step(&opening, 0.0, Self::unseen(1));
        let glance = wander.glance(&opening);
        Self {
            wander,
            motion,
            settle: Settle::new(),
            opening,
            shown_seconds: 0.0,
            uniforms,
            glance,
            clumps: clumps(flock_seed),
        }
    }

    /// Steps the flock by the longest step without showing it, so it is first shown formed and
    /// not as the clumps it is seeded as.
    pub fn form(&mut self, slices: u32) {
        self.uniforms = self
            .motion
            .step(&self.opening, Motion::LONGEST_STEP, Self::unseen(slices));
    }

    /// Moves on to the next frame.
    pub fn step(&mut self, request: Request) {
        let dt = self.settle.step(request.dt, request.moves);
        self.shown_seconds += dt.clamp(0.0, Self::LONGEST_FADE);
        let fade = (self.shown_seconds / Self::FADE_SECONDS).min(1.0) as f32;
        let frame = Frame {
            width: request.width,
            height: request.height,
            slices: request.slices,
            fade_in: fade * fade * (3.0 - 2.0 * fade),
        };
        let picture = self.wander.step(dt);
        self.glance = self.wander.glance(&picture);
        self.uniforms = self.motion.step(&picture, dt, frame);
    }

    /// Whether the last step left the flock still, so the next frame would be the same.
    pub fn is_still(&self) -> bool {
        self.settle.is_still()
    }

    pub fn skip(&mut self) {
        self.wander.skip();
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
