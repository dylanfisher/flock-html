//! The core gives the shaders the numbers the macOS screensaver's Swift gives its own.
//!
//! `fixtures/screensaver.bin` was written by the Swift: for each seed, its start clumps, then the
//! uniforms of every 1250th of 20,000 steps, all as little-endian 32-bit values. One unused slot, the gray
//! palette's first w, was set to 0 there as it is here.

use std::mem::offset_of;

use flock_core::happenings::Happenings;
use flock_core::mood::Mood;
use flock_core::motion::{Frame, Motion};
use flock_core::rest_sequence::Visits;
use flock_core::start::clumps;
use flock_core::uniforms::Uniforms;
use flock_core::wander::Wander;

/// The seeds the fixture was made with, and how many clumps each starts as.
const SEEDS: [(u32, usize); 3] = [(1, 8), (2, 3), (7, 7)];

fn words<T>(value: &T) -> Vec<u32> {
    let start = std::ptr::from_ref(value).cast::<u32>();
    // SAFETY: only used on `repr(C)` structs made of whole 32-bit values.
    unsafe { std::slice::from_raw_parts(start, size_of::<T>() / 4) }.to_vec()
}

/// The largest gap allowed: the two languages' sines differ in an f32's last places, and the
/// brightest color is about 12.
const CLOSE: f32 = 2e-4;

fn expect_close(ours: &[u32], theirs: &mut impl Iterator<Item = u32>, what: &str) {
    for (index, &own) in ours.iter().enumerate() {
        let other = theirs.next().expect("the fixture is long enough");
        let gap = (f32::from_bits(own) - f32::from_bits(other)).abs();
        // The few whole numbers among them have to be the same.
        assert!(
            own == other || gap < CLOSE,
            "{what}, value {index}: {} here, {} in the fixture",
            f32::from_bits(own),
            f32::from_bits(other)
        );
    }
}

#[test]
fn the_uniforms_are_the_screensavers() {
    let bytes = include_bytes!("fixtures/screensaver.bin");
    let mut theirs = bytes.as_chunks().0.iter().copied().map(u32::from_le_bytes);
    let frame = Frame {
        width: 1600.0,
        height: 1000.0,
        slices: 4,
        fade_in: 1.0,
    };
    for (seed, count) in SEEDS {
        for clump in &clumps(seed)[..count] {
            expect_close(&words(clump), &mut theirs, "a clump");
        }
        let mut wander = Wander::with_visits(seed, Visits::SCREENSAVER);
        let mut motion = Motion::new(seed + 100);
        for step in 1..=20_000 {
            let picture = wander.step(0.25, Mood::RESTING);
            let uniforms: Uniforms =
                motion.step(&picture, Happenings::default(), 1.0 / 30.0, frame);
            if step % 1250 == 0 {
                let what = format!("seed {seed}, step {step}");
                let shared = offset_of!(Uniforms, happenings) / 4;
                expect_close(&words(&uniforms)[..shared], &mut theirs, &what);
            }
        }
    }
    assert_eq!(theirs.next(), None);
}
