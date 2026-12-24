#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

//! The streaming resampler: exact length, the right signal, and a start in
//! the middle that matches a continuous stream.

use std::f64::consts::TAU;

use fc_dsp::resample::{StreamResampler, aligned_preroll};

fn sine(rate: u32, from: usize, frames: usize) -> Vec<f32> {
    (from..from + frames)
        .flat_map(|i| {
            let s = (i as f64 / f64::from(rate) * 1000.0 * TAU).sin() as f32 * 0.5;
            [s, -s]
        })
        .collect()
}

fn convert(input: &[f32], from: u32, to: u32, block: usize) -> Vec<f32> {
    let mut resampler = StreamResampler::new(from, to).unwrap();
    let mut out = Vec::new();
    for chunk in input.chunks(block * 2) {
        resampler.push(chunk, &mut out).unwrap();
    }
    resampler.finish(&mut out).unwrap();
    out
}

#[test]
fn the_length_is_exact_whatever_the_blocks() {
    for (from, to) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000)] {
        for block in [1, 333, 5000] {
            let out = convert(&sine(from, 0, from as usize / 4), from, to, block);
            assert_eq!(out.len(), to as usize / 4 * 2, "{from} to {to} by {block}");
        }
    }
}

/// The filter delay is removed in whole frames, so what is left of it is a
/// constant shift of one output frame at most (about 20 µs).
#[test]
fn a_sine_stays_the_same_sine_within_a_frame() {
    for (from, to) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000)] {
        let out = convert(&sine(from, 0, from as usize / 2), from, to, 1024);
        let error_at = |shift: f64| {
            (4000..8000)
                .map(|i| {
                    let t = (i as f64 + shift) / f64::from(to);
                    let expected = (t * 1000.0 * TAU).sin() * 0.5;
                    let left = (f64::from(out[i * 2]) - expected).abs();
                    left.max((f64::from(out[i * 2 + 1]) + expected).abs())
                })
                .fold(0.0, f64::max)
        };
        let best = (-100..=100)
            .map(|hundredths| error_at(f64::from(hundredths) / 100.0))
            .fold(f64::MAX, f64::min);
        assert!(best < 1e-3, "{from} to {to}: {best}");
    }
}

#[test]
fn a_start_after_the_preroll_matches_a_continuous_stream() {
    let whole = convert(&sine(44_100, 0, 44_100), 44_100, 48_000, 1024);
    let warmup = StreamResampler::new(44_100, 48_000)
        .unwrap()
        .warmup_input_frames();
    let (skip_in, skip_out) = aligned_preroll(44_100, 48_000, warmup);
    // From 0.25 s: 11 025 frames in, 12 000 out.
    let late = convert(
        &sine(44_100, 11_025 - skip_in, 22_050),
        44_100,
        48_000,
        1024,
    );
    let (late, whole) = (&late[skip_out * 2..], &whole[12_000 * 2..]);
    for (a, b) in late.iter().zip(whole).take(4000) {
        assert!((a - b).abs() < 1e-4, "{a} {b}");
    }
}
