//! Signal processing shared by the audio engine (the level meters, meters
//! spec M1) and the analysis (loudness normalization spec N4): the ITU-R
//! BS.1770 K-weighting, the true-peak interpolator and the gated
//! integrated-loudness meter; and what the mixers use, the gain ramps and the
//! streaming resampler. Pure computation: no I/O, no threads, no
//! dependency on other workspace crates.
//!
//! Comments that cite a spec, a plan or a feedback round without a path mean
//! those of Fauste Player, where this crate was born:
//! <https://github.com/sanchezfauste/fauste-player/tree/master/docs/superpowers>.

#![deny(clippy::indexing_slicing)]

pub mod kweight;
pub mod loudness;
pub mod ramp;
pub mod resample;
pub mod truepeak;
