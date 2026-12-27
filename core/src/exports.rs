//! What the page calls, through `src/core/core.ts`. Numbers cross as plain values; the uniforms
//! and the clumps are read straight out of this module's memory, so nothing is copied twice.

use crate::glance::Glance;
use crate::grid;
use crate::happenings::{MOST_GROUPS, MOST_PREDATORS};
use crate::mood::Mood;
use crate::motion::SLICE;
use crate::run::{Request, Run};
use crate::start::{Clump, MOST_CLUMPS};
use crate::uniforms::{ORB_COUNT, SATELLITE_COUNT, Uniforms};

/// The page keeps the pointer for as long as it is open, so nothing frees it.
#[unsafe(no_mangle)]
pub extern "C" fn create_run(seed: u32, flock_seed: u32) -> *mut Run {
    Box::into_raw(Box::new(Run::new(seed, flock_seed)))
}

/// # Safety
/// `run` comes from `create_run`, and so for every function here that takes one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn form(run: *mut Run, slices: u32) {
    unsafe { &mut *run }.form(slices);
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn step(
    run: *mut Run,
    dt: f64,
    moves: bool,
    width: f32,
    height: f32,
    slices: u32,
) {
    unsafe { &mut *run }.step(Request {
        dt,
        moves,
        width,
        height,
        slices,
    });
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_still(run: *const Run) -> bool {
    unsafe { &*run }.is_still()
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_mood(run: *mut Run, energy: f32, division: f32) {
    unsafe { &mut *run }.set_mood(Mood { energy, division });
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skip(run: *mut Run) {
    unsafe { &mut *run }.skip();
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uniforms(run: *const Run) -> *const Uniforms {
    unsafe { &raw const (*run).uniforms }
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn clumps(run: *const Run) -> *const Clump {
    unsafe { (&raw const (*run).clumps).cast() }
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn glance(run: *const Run) -> *const Glance {
    unsafe { &raw const (*run).glance }
}

#[unsafe(no_mangle)]
pub extern "C" fn glance_bytes() -> usize {
    size_of::<Glance>()
}

#[unsafe(no_mangle)]
pub extern "C" fn uniforms_bytes() -> usize {
    size_of::<Uniforms>()
}

#[unsafe(no_mangle)]
pub extern "C" fn clumps_bytes() -> usize {
    size_of::<[Clump; MOST_CLUMPS]>()
}

#[unsafe(no_mangle)]
pub extern "C" fn most_clumps() -> usize {
    MOST_CLUMPS
}

#[unsafe(no_mangle)]
pub extern "C" fn most_groups() -> usize {
    MOST_GROUPS
}

#[unsafe(no_mangle)]
pub extern "C" fn most_predators() -> usize {
    MOST_PREDATORS
}

#[unsafe(no_mangle)]
pub extern "C" fn orb_count() -> usize {
    ORB_COUNT
}

#[unsafe(no_mangle)]
pub extern "C" fn satellite_count() -> usize {
    SATELLITE_COUNT
}

#[unsafe(no_mangle)]
pub extern "C" fn slice_length() -> u32 {
    SLICE
}

#[unsafe(no_mangle)]
pub extern "C" fn grid_cells() -> u32 {
    grid::CELLS
}

#[unsafe(no_mangle)]
pub extern "C" fn grid_half_width() -> f32 {
    grid::HALF_WIDTH
}
