use serde::{Deserialize, Serialize};

/// A stretch of the sound, where full scale is `i16::MAX`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peak {
    /// The lowest sample of either channel, and the highest.
    pub min: i16,
    pub max: i16,
    /// The level of both channels together.
    pub rms: i16,
}

impl Peak {
    /// The furthest from silence of its samples, from 0 to 1.
    fn loudest(self) -> f32 {
        let furthest = self.min.unsigned_abs().max(self.max.unsigned_abs());
        f32::from(furthest) / f32::from(i16::MAX)
    }

    fn join(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
            rms: self.rms.max(other.rms),
        }
    }
}

/// The shape of a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub secs: f64,
    /// How long a stretch is. The last one may be shorter.
    pub bucket_secs: f64,
    pub peaks: Vec<Peak>,
}

impl Envelope {
    /// All that is between two moments, in seconds. It is never less than one
    /// stretch, except out of the file, where it is silence.
    pub fn between(&self, from: f64, to: f64) -> Peak {
        let bucket = self.bucket_secs.max(f64::MIN_POSITIVE);
        // A rounding must not take it to the stretch before.
        let at = |secs: f64| (secs.max(0.0) / bucket + 1.0e-6) as usize;
        let start = at(from).min(self.peaks.len());
        let end = at(to).max(start + 1).min(self.peaks.len());
        let peaks = self.peaks.get(start..end).unwrap_or_default();
        peaks.iter().copied().fold(Peak::default(), Peak::join)
    }

    /// From where to where it sounds, in seconds: from the first to the last
    /// stretch that reaches `threshold_db` (dBFS) in either channel, with
    /// `margin_secs` more at each side. `None`: it never does.
    pub fn audible(&self, threshold_db: f32, margin_secs: f64) -> Option<(f64, f64)> {
        let threshold = 10_f32.powf(threshold_db / 20.0);
        let sounds = |peak: &Peak| peak.loudest() >= threshold;
        let first = self.peaks.iter().position(sounds)?;
        let last = self.peaks.iter().rposition(sounds)?;
        let from = first as f64 * self.bucket_secs - margin_secs;
        let to = (last + 1) as f64 * self.bucket_secs + margin_secs;
        Some((from.max(0.0), to.min(self.secs)))
    }
}

/// Makes an [`Envelope`] from the blocks of a file.
#[derive(Debug, Clone)]
pub struct EnvelopeBuilder {
    rate: f64,
    /// The frames of a stretch.
    bucket: usize,
    frames: u64,
    min: f32,
    max: f32,
    energy: f64,
    in_bucket: usize,
    peaks: Vec<Peak>,
}

fn small(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16
}

impl EnvelopeBuilder {
    /// `bucket_ms`: how long a stretch is.
    pub fn new(sample_rate: u32, bucket_ms: u32) -> Self {
        let rate = f64::from(sample_rate.max(1));
        Self {
            rate,
            bucket: ((rate * f64::from(bucket_ms.max(1)) / 1000.0).round() as usize).max(1),
            frames: 0,
            min: 0.0,
            max: 0.0,
            energy: 0.0,
            in_bucket: 0,
            peaks: Vec::new(),
        }
    }

    /// Takes whole frames of interleaved stereo. A sample that is not a
    /// number is silence.
    pub fn push(&mut self, stereo: &[f32]) {
        for frame in stereo.as_chunks::<2>().0 {
            for sample in frame {
                let sample = if sample.is_finite() { *sample } else { 0.0 };
                self.min = self.min.min(sample);
                self.max = self.max.max(sample);
                self.energy += f64::from(sample) * f64::from(sample) / 2.0;
            }
            self.frames += 1;
            self.in_bucket += 1;
            if self.in_bucket == self.bucket {
                self.close();
            }
        }
    }

    fn close(&mut self) {
        let rms = (self.energy / self.in_bucket.max(1) as f64).sqrt();
        self.peaks.push(Peak {
            min: small(self.min),
            max: small(self.max),
            rms: small(rms as f32),
        });
        (self.min, self.max, self.energy, self.in_bucket) = (0.0, 0.0, 0.0, 0);
    }

    pub fn finish(mut self) -> Envelope {
        if self.in_bucket > 0 {
            self.close();
        }
        Envelope {
            secs: self.frames as f64 / self.rate,
            bucket_secs: self.bucket as f64 / self.rate,
            peaks: self.peaks,
        }
    }
}
