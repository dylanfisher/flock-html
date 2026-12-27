use std::f32::consts::PI;

use crate::cycle::Cycle;
use crate::drift::Drift;
use crate::glance::Glance;
use crate::happenings::Happenings;
use crate::mood::Mood;
use crate::picture::Picture;
use crate::rest_sequence::{RestSequence, Visits};
use crate::seeded_random::SeededRandom;

/// Decides the picture for each frame, forever. The flock goes from rest to rest while its
/// color, spread and camera drift, each on its own time. The same seed gives the same run.
#[derive(Clone)]
pub struct Wander {
    rests: RestSequence,
    breath: Cycle,
    hue: Cycle,
    azimuth: Cycle,
    /// Which way round the wheel this seed's hue goes, 1 or -1.
    hue_way: f64,
    // None of these times is close to a simple ratio of another, so no two drifts keep step.
    hue_rate: Drift,
    hue_band: Drift,
    saturation: Drift,
    spread: Drift,
    distance: Drift,
    elevation: Drift,
    orbit: Drift,
    light: Drift,
    wind: Drift,
    wind_yaw: Drift,
    wind_tilt: Drift,
    center_across: Drift,
    center_up: Drift,
}

impl Wander {
    /// The most one step moves on by. After the tab was hidden, the time since the last frame can
    /// be hours, and moving on by all of it would jump the picture.
    pub const LONGEST_STEP: f64 = 0.25;

    const BREATH_SECONDS: f64 = 14.0;
    /// The hue goes once around in this long at its middle rate, and half to twice that rate.
    const HUE_TURN_SECONDS: f64 = 1500.0;
    /// The orbit's speed at its fastest, in turns a second: 0.025 radians.
    const FASTEST_ORBIT: f64 = 0.025 / std::f64::consts::TAU;

    pub fn new(seed: u32) -> Self {
        Self::with_visits(seed, Visits::LIVELY)
    }

    pub fn with_visits(seed: u32, visits: Visits) -> Self {
        let mut random = SeededRandom::new(seed ^ 0x3C6E_F372);
        Self {
            breath: Cycle::new(f64::from(random.draw())),
            hue: Cycle::new(f64::from(random.draw())),
            azimuth: Cycle::new(f64::from(random.draw())),
            hue_way: if random.draw() < 0.5 { -1.0 } else { 1.0 },
            rests: RestSequence::new(seed ^ 0x51EE_9001, visits),
            hue_rate: Drift::new(seed ^ 0x1F83_D9AB, 211.0),
            hue_band: Drift::new(seed ^ 0x5BE0_CD19, 167.0),
            saturation: Drift::new(seed ^ 0xA54F_F53A, 241.0),
            spread: Drift::new(seed ^ 0x510E_527F, 97.0),
            distance: Drift::new(seed ^ 0x9B05_688C, 131.0),
            elevation: Drift::new(seed ^ 0xBB67_AE85, 181.0),
            orbit: Drift::new(seed ^ 0x6A09_E667, 151.0),
            light: Drift::new(seed ^ 0xCBBB_9D5D, 109.0),
            wind: Drift::new(seed ^ 0x629A_292A, 73.0),
            wind_yaw: Drift::new(seed ^ 0x9159_015A, 317.0),
            wind_tilt: Drift::new(seed ^ 0x152F_ECD8, 263.0),
            center_across: Drift::new(seed ^ 0x6733_2667, 89.0),
            center_up: Drift::new(seed ^ 0x8EB4_4A87, 113.0),
        }
    }

    /// Eases to the next rest in `seconds`, without waiting for the visit to end.
    pub fn skip(&mut self, seconds: f64) {
        self.rests.skip(seconds);
    }

    /// `picture`, the last one stepped to, at a glance.
    pub fn glance(&self, picture: &Picture, happenings: Happenings) -> Glance {
        Glance::new(
            picture,
            happenings,
            self.rests.kind(),
            self.rests.last_kind(),
        )
    }

    /// Moves on by `dt` seconds and returns what to draw.
    pub fn step(&mut self, dt: f64, mood: Mood) -> Picture {
        let dt = dt.clamp(0.0, Self::LONGEST_STEP);
        let rest = self.rests.step(dt * mood.tempo());
        self.breath.advance(dt / Self::BREATH_SECONDS);
        let hue_rate = self.hue_rate.step(dt).exp2();
        self.hue
            .advance(self.hue_way * hue_rate * dt / Self::HUE_TURN_SECONDS);
        // The drift passes through 0 to change sign, so the orbit stops before it turns back.
        self.azimuth
            .advance(self.orbit.step(dt) * Self::FASTEST_ORBIT * dt);

        let breathing = (2.0 * PI * self.breath.fraction()).sin();
        // The resting flock moves at 0.28 of its pace, and 0.04 either way with the breath.
        let pace = (0.28 + 0.04 * breathing) * mood.pace();
        // The drift only gathers, and the breath takes no more than the room left: the open
        // rests are close to 1 already, and a clamp there would hold the breath still.
        let open = rest.spread - 0.03 * (1.0 - self.spread.step(dt) as f32);
        let (yaw_sin, yaw_cos) = (1.5 * PI * self.wind_yaw.step(dt) as f32).sin_cos();
        let (tilt_sin, tilt_cos) = (self.wind_tilt.step(dt) as f32).sin_cos();
        Picture {
            spread: open + (1.0 - open).min(0.06) * breathing,
            top_speed: rest.top_speed * pace / 0.28,
            lowest_speed: 0.15 * pace,
            flow_speed: 0.552 * pace,
            flow_strength: rest.flow_strength,
            flow_scale: rest.flow_scale,
            wind_speed: 0.42 * (0.8 + 0.2 * self.wind.step(dt) as f32),
            wind_axis: [tilt_cos * yaw_cos, tilt_sin, tilt_cos * yaw_sin],
            layer_axis: [-tilt_sin * yaw_cos, tilt_cos, -tilt_sin * yaw_sin],
            haze_steer: rest.haze_steer,
            noise: rest.noise * mood.pace(),
            slime: rest.slime,
            slime_seconds: rest.slime_seconds,
            cells: rest.cells,
            sheets: rest.sheets,
            clumps: rest.clumps,
            satellites: rest.satellites,
            tracers: rest.tracers,
            light: (1.45 + 0.1 * self.light.step(dt) as f32) * (1.0 + 0.12 * breathing),
            camera_distance: rest.camera_distance + 0.25 * (1.0 + self.distance.step(dt) as f32),
            camera_azimuth: 2.0 * PI * self.azimuth.fraction(),
            camera_elevation: 1.1 * self.elevation.step(dt) as f32,
            camera_turn: 0.0,
            camera_focus: [0.0; 3],
            center_across: 0.3 * self.center_across.step(dt) as f32,
            center_up: 0.15 * self.center_up.step(dt) as f32,
            palette: rest.palette,
            last_palette: rest.last_palette,
            palette_share: rest.palette_share,
            base_hue: self.hue.fraction(),
            hue_band: 0.1342 * (0.9 * self.hue_band.step(dt) as f32).exp2(),
            saturation: 0.832 + 0.12 * self.saturation.step(dt) as f32,
        }
    }
}
