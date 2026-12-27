//! What the page calls, through `src/core/core.ts`. Numbers cross as plain values; the uniforms
//! and the clumps are read straight out of this module's memory, so nothing is copied twice.

use crate::glance::Glance;
use crate::grid;
use crate::hands::FINGERS;
use crate::happenings::{MOST_GROUPS, MOST_PREDATORS};
use crate::hearing::WINDOW;
use crate::mood::Mood;
use crate::motion::SLICE;
use crate::pilot::Keys;
use crate::play::Part;
use crate::run::{Request, Run};
use crate::score::{Score, ScoreReader, Section};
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

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fly(run: *mut Run, is_flying: bool) {
    unsafe { &mut *run }.fly(is_flying);
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hold(run: *mut Run, forward: f32, right: f32, up: f32, is_boosted: bool) {
    unsafe { &mut *run }.hold(Keys {
        forward,
        right,
        up,
        is_boosted,
    });
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn roam(run: *mut Run, is_on: bool) {
    unsafe { &mut *run }.roam(is_on);
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zoom(run: *mut Run, amount: f32) {
    unsafe { &mut *run }.zoom(amount);
}

/// `index` is under `fingers`, and `x` and `y` go from -1 to 1 across the frame and up it.
///
/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn touch(run: *mut Run, index: usize, x: f32, y: f32, is_down: bool) {
    unsafe { &mut *run }.touch(index, [x, y], is_down);
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tip(run: *mut Run, right: f32, top: f32) {
    unsafe { &mut *run }.tip([right, top]);
}

#[unsafe(no_mangle)]
pub extern "C" fn fingers() -> usize {
    FINGERS
}

/// `part` is a place in `Part::ALL`.
///
/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn play(run: *mut Run, part: usize, is_down: bool) {
    unsafe { &mut *run }.play(Part::ALL[part], is_down);
}

/// Where the page writes the newest sound before `hear`.
///
/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sound(run: *mut Run) -> *mut f32 {
    unsafe { (&raw mut (*run).sound).cast() }
}

#[unsafe(no_mangle)]
pub extern "C" fn sound_length() -> usize {
    WINDOW
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hear(run: *mut Run, rate: f32, dt: f32, song_seconds: f32) {
    unsafe { &mut *run }.hear(rate, dt, song_seconds);
}

/// # Safety
/// As for `form`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hush(run: *mut Run) {
    unsafe { &mut *run }.hush();
}

/// Takes the score, or null for music without one.
///
/// # Safety
/// As for `form`, and `score` is null or from `finish_score`, and isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_music(run: *mut Run, score: *mut Score) {
    let score = (!score.is_null()).then(|| *unsafe { Box::from_raw(score) });
    unsafe { &mut *run }.change_music(score);
}

/// A track being read, and the samples the page hands over next.
pub struct Reading {
    reader: ScoreReader,
    part: Vec<f32>,
}

#[unsafe(no_mangle)]
pub extern "C" fn start_score(rate: f32, part_length: usize) -> *mut Reading {
    Box::into_raw(Box::new(Reading {
        reader: ScoreReader::new(rate),
        part: vec![0.0; part_length],
    }))
}

/// # Safety
/// `reading` is from `start_score` and wasn't given to `finish_score`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn score_part(reading: *mut Reading) -> *mut f32 {
    unsafe { &mut *reading }.part.as_mut_ptr()
}

/// Reads the first `length` samples of the part.
///
/// # Safety
/// As for `score_part`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_score(reading: *mut Reading, length: usize) {
    let Reading { reader, part } = unsafe { &mut *reading };
    reader.read(&part[..length]);
}

/// # Safety
/// As for `score_part`, and `reading` isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn finish_score(reading: *mut Reading) -> *mut Score {
    let reading = unsafe { Box::from_raw(reading) };
    Box::into_raw(Box::new(reading.reader.finish()))
}

/// # Safety
/// As for `sections`, and `score` isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn drop_score(score: *mut Score) {
    drop(unsafe { Box::from_raw(score) });
}

/// # Safety
/// `score` is from `finish_score` and wasn't given to `change_music` or `drop_score`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sections(score: *const Score) -> *const Section {
    unsafe { &*score }.sections.as_ptr()
}

/// # Safety
/// As for `sections`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn section_count(score: *const Score) -> usize {
    unsafe { &*score }.sections.len()
}
