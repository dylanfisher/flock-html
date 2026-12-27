use std::f64::consts::TAU;

use crate::camera::view_projection;
use crate::grid;
use crate::happenings::Happenings;
use crate::palette_colors::{PaletteColors, depth_tints, linear_color, stack};
use crate::picture::Picture;
use crate::satellite_path::SatellitePath;
use crate::seeded_random::SeededRandom;
use crate::uniforms::{Orb, SATELLITE_COUNT, Satellite, Uniforms};
use crate::vector::{mixed, normalized, scaled, with_w};

/// The particles sorted and splatted a frame, which fill the grid. The flock is a whole number of
/// these slices.
pub const SLICE: u32 = 250_000;

/// The frame a step is drawn in, and how much of the flock is in it.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub width: f32,
    pub height: f32,
    /// How many slices of particles there are.
    pub slices: u32,
    /// How far the picture has come up from black, 0 to 1.
    pub fade_in: f32,
}

/// Turns each frame's picture into what the shaders read, and keeps the clock their slow fields
/// move by. The clock is an f64 and every phase is wrapped before it becomes an f32, so the flock
/// moves as finely after weeks as at the start.
#[derive(Clone)]
pub struct Motion {
    seconds: f64,
    frames: u64,
    satellites: [SatellitePath; SATELLITE_COUNT],
}

impl Motion {
    /// The longest step. A longer one would throw the particles through what holds them.
    pub const LONGEST_STEP: f64 = 1.0 / 30.0;

    const NOISE_SECONDS: f64 = 0.5;
    /// The share of the satellites' particles in each satellite and those before it.
    const SATELLITE_SHARES: [f32; SATELLITE_COUNT] = [0.36, 0.62, 0.8, 0.92, 1.0];
    /// The light of one particle when a million are drawn at 2560 by 1440.
    const EXPOSURE: f32 = 0.6;

    pub fn new(seed: u32) -> Self {
        let mut random = SeededRandom::new(seed ^ 0x2D35_8DCC);
        Self {
            // Each run starts somewhere else in the slow fields, or every one would open alike.
            seconds: 3600.0 * f64::from(random.draw()),
            frames: 0,
            satellites: std::array::from_fn(|_| SatellitePath::new(&mut random)),
        }
    }

    /// Moves on by `dt` seconds, or by the longest step, and gives the frame's uniforms.
    pub fn step(
        &mut self,
        picture: &Picture,
        happenings: Happenings,
        dt: f64,
        frame: Frame,
    ) -> Uniforms {
        let dt = dt.clamp(0.0, Self::LONGEST_STEP);
        self.seconds += dt;
        self.frames += 1;
        let count = (frame.slices * SLICE) as f32;
        let mut u = Uniforms {
            view_projection: view_projection(picture, frame.width / frame.height),
            frame: [frame.width, frame.height, dt as f32, count],
            happenings,
            ..Uniforms::default()
        };
        self.steer(&mut u, picture, frame.slices);
        self.field(&mut u, picture, dt as f32);
        self.gather(&mut u, picture);
        self.light(&mut u, picture, frame.fade_in);
        u
    }

    /// The satellites as they lie now.
    pub fn satellites_now(&self) -> [Satellite; SATELLITE_COUNT] {
        std::array::from_fn(|i| self.satellites[i].place(self.seconds, Self::SATELLITE_SHARES[i]))
    }

    fn steer(&self, u: &mut Uniforms, picture: &Picture, slices: u32) {
        let gathered = 1.0 - picture.spread;
        let slice = (self.frames % u64::from(slices)) as u32;
        // Powers of the golden ratio in three dimensions, whose multiples cover a cell evenly.
        let step = (self.frames % 100_000) as f64;
        let shift = [0.819_172_5, 0.671_043_6, 0.549_700_5].map(|x: f64| (x * step).fract() as f32);
        u.shift = with_w(shift, grid::SPHERE_CELLS / SLICE as f32);
        u.steer = [
            0.2 * gathered,
            0.95 + 5.7 * gathered,
            1.4 + 3.4 * picture.spread,
            picture.flow_strength,
        ];
        u.speed = [
            picture.top_speed,
            picture.lowest_speed * gathered,
            2.0,
            0.4 + 1.1 * picture.clumps,
        ];
        let heading = self.seconds / Self::NOISE_SECONDS;
        u.noise = [
            0.22 * picture.noise,
            heading.fract() as f32,
            0.35,
            0.45 * gathered,
        ];
        u.ticks = [heading as u64 as u32, slice * SLICE, SLICE, 0];
    }

    fn field(&self, u: &mut Uniforms, picture: &Picture, dt: f32) {
        // The flock at its most open feels the flow as finer and slower.
        u.flow = [
            picture.flow_scale * (1.4 + 1.6 * picture.spread),
            picture.flow_speed * (0.9 - 0.65 * picture.spread),
            0.95,
            0.52,
        ];
        u.flow_phase = [self.phase(0.11), self.phase(0.07), self.phase(0.05), 0.0];
        u.cloud_phase = [self.phase(0.033), self.phase(0.021), self.phase(0.015), 0.0];
        u.wind = with_w(
            scaled(picture.wind_axis, picture.wind_speed),
            picture.haze_steer,
        );
        u.layers = with_w(picture.layer_axis, 4.8);
        u.phases = [
            self.phase(0.05),
            self.phase(-0.035),
            self.phase(0.18),
            self.phase(0.18 * 1.73),
        ];
        let drift = [0.03 * self.seconds, 0.0111 * self.seconds];
        u.filaments = [
            drift[0].fract() as f32,
            drift[1].fract() as f32,
            0.0,
            0.6 - 1.3 * picture.sheets,
        ];
        u.filament_cell = [drift[0] as i64 as i32, drift[1] as i64 as i32, 0, 0];
        u.cells = [0.3 * picture.cells, 0.4, 0.4 * picture.cells, 1.4];
        u.slime = [
            0.15 * picture.slime,
            (-dt / picture.slime_seconds).exp(),
            1.0 / picture.slime_seconds,
            0.0,
        ];
        u.sway = [self.phase(0.1), 0.055, self.phase(0.04), 0.0];
        u.sheets = with_w(picture.layer_axis, 35.0 * picture.sheets);
    }

    /// `rate` radians a second since the start, less whole turns.
    fn phase(&self, rate: f64) -> f32 {
        (self.seconds * rate % TAU) as f32
    }

    fn gather(&self, u: &mut Uniforms, picture: &Picture) {
        u.orb_force = [0.31 * picture.clumps, 13.8, 1.4 * picture.clumps, 0.0];
        u.orbs = std::array::from_fn(|index| self.orb(index as f64));
        u.satellites = self.satellites_now();
    }

    /// The orbs circle the center on paths whose rates share no simple ratio.
    fn orb(&self, own: f64) -> Orb {
        let seconds = self.seconds;
        let start = 2.39996 * own;
        let (turn_sin, turn_cos) = (0.021 * seconds + TAU / 3.0 * own).sin_cos();
        let swing = 1.0 + 0.3 * (0.13 * (1.0 + 0.29 * own) * seconds + start).sin();
        let place = [turn_cos, 0.5 * (0.017 * seconds + start).sin(), turn_sin];
        let pace = (1.0 + 0.31 * own) * seconds;
        let axis = [
            (0.037 * pace + start).sin(),
            (0.029 * pace + 2.0 * start).cos() + 1e-6,
            0.6 + (0.043 * pace + start + 1.0).sin(),
        ];
        Orb {
            center: with_w(place.map(|x| (x * 0.72 * swing) as f32), 0.073),
            axis: with_w(normalized(axis.map(|x| x as f32)), 0.3),
        }
    }

    fn light(&self, u: &mut Uniforms, picture: &Picture, fade_in: f32) {
        let (hue, band, share) = (picture.base_hue, picture.hue_band, picture.palette_share);
        let (to, from) = (picture.palette, picture.last_palette);
        u.palette = PaletteColors::new(to, hue, band, picture.saturation);
        u.last_palette = PaletteColors::new(from, hue, band, picture.saturation);
        let (near, far) = depth_tints(to, hue, band);
        let (last_near, last_far) = depth_tints(from, hue, band);
        u.near_tint = mixed(last_near, near, share);
        u.far_tint = mixed(last_far, far, share);
        let (low, high) = stack(to, hue, band);
        let (last_low, last_high) = stack(from, hue, band);
        // The same light whatever the count and the size of the frame, and more the wider the
        // flock is spread.
        let pixels = u.frame[0] * u.frame[1] / (2560.0 * 1440.0);
        // Only a flying viewer comes this near, and the few particles around them would look dim.
        let inside = 1.0 + 1.5 * (1.0 - picture.camera_distance).max(0.0);
        let light = picture.light
            * inside
            * Self::EXPOSURE
            * (1_000_000.0 / u.frame[3])
            * pixels
            * (1.2 + picture.spread);
        u.stack_low = with_w(mixed(last_low, low, share), light);
        u.stack_high = with_w(mixed(last_high, high, share), fade_in);
        u.look = [
            share,
            1.3 * picture.satellites,
            0.5 + 4.5 * picture.clumps,
            picture.camera_distance.max(1.0) - 1.0,
        ];
        let shown = picture.tracers;
        u.tracer_tint = with_w(linear_color(hue + 0.48, 1.0), shown);
        u.tracers = [
            0.0125 + 0.0145 * shown,
            0.1 + 0.19 * shown,
            0.0,
            7.5 + 2.5 * shown,
        ];
    }
}
