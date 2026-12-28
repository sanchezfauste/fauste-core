//! What an audio file is like, from one reading of it to its end: its shape
//! to be drawn, where it sounds, and its loudness. And a cache on disk, so
//! that it is read only once.
//!
//! It is for a thread of low priority, never for the device callback.
#![deny(clippy::indexing_slicing)]

mod analyse;
mod cache;
mod envelope;

pub use analyse::{Analysis, analyse};
pub use cache::{Cache, Key};
pub use envelope::{Envelope, EnvelopeBuilder, Peak};
