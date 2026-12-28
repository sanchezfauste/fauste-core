use fc_analysis::{Envelope, EnvelopeBuilder, Peak};

const RATE: u32 = 8000;

fn envelope(stereo: &[f32]) -> Envelope {
    let mut builder = EnvelopeBuilder::new(RATE, 10);
    builder.push(stereo);
    builder.finish()
}

fn silence(secs: f64) -> Vec<f32> {
    vec![0.0; (secs * f64::from(RATE)) as usize * 2]
}

/// A tone in each side, with its peak at `db`.
fn tone(secs: f64, db: f32, sides: [f32; 2]) -> Vec<f32> {
    let level = 10_f32.powf(db / 20.0);
    let frames = (secs * f64::from(RATE)) as usize;
    let frame = |n: usize| {
        let sample = level * (n as f32 * std::f32::consts::FRAC_PI_4).sin();
        sides.map(|side| side * sample)
    };
    (0..frames).flat_map(frame).collect()
}

#[test]
fn a_stretch_holds_the_extremes_of_both_channels_and_its_level() {
    // 80 frames each.
    let mut samples = vec![0.5; 160];
    samples.extend(vec![0.0; 160]);
    samples[2 * 90] = 1.0;
    samples[2 * 100 + 1] = -0.5;
    let envelope = envelope(&samples);
    assert_eq!(envelope.secs, 0.02);
    assert_eq!(envelope.bucket_secs, 0.01);
    let [first, second] = envelope.peaks[..] else {
        unreachable!("two stretches");
    };
    assert_eq!((first.min, first.max, first.rms), (0, 16384, 16384));
    assert_eq!((second.min, second.max), (-16384, i16::MAX));
    // The square root of (1 + 0.25) / 160.
    assert!((f32::from(second.rms) / 32767.0 - 0.0884).abs() < 0.001);
}

#[test]
fn the_size_of_the_blocks_changes_nothing() {
    let samples = [tone(1.0, -6.0, [1.0, 0.3]), silence(0.123)].concat();
    let mut builder = EnvelopeBuilder::new(RATE, 10);
    for block in samples.chunks(2 * 333) {
        builder.push(block);
    }
    assert_eq!(builder.finish(), envelope(&samples));
}

#[test]
fn what_is_not_a_number_is_silence() {
    let envelope = envelope(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0]);
    assert_eq!(envelope.peaks, [Peak::default()]);
}

#[test]
fn silence_is_left_out_with_a_margin() {
    let samples = [silence(1.0), tone(2.0, -20.0, [1.0; 2]), silence(1.5)].concat();
    let envelope = envelope(&samples);
    let near = |found: Option<(f64, f64)>, from: f64, to: f64| {
        let (a, b) = found.unwrap();
        // Up to a stretch more, and never less.
        let more = -1.0e-9..0.011;
        let is_near = more.contains(&(from - a)) && more.contains(&(b - to));
        assert!(is_near, "{a} {b}");
    };
    near(envelope.audible(-60.0, 0.0), 1.0, 3.0);
    near(envelope.audible(-60.0, 0.2), 0.8, 3.2);
    // Never out of the file.
    assert_eq!(envelope.audible(-60.0, 10.0), Some((0.0, 4.5)));
    assert_eq!(envelope.audible(-10.0, 0.0), None);
}

#[test]
fn one_side_alone_or_both_against_each_other_sound() {
    let against = tone(1.0, -20.0, [1.0, -1.0]);
    let right = tone(1.0, -20.0, [0.0, 1.0]);
    let samples = [silence(1.0), against, silence(1.0), right, silence(1.0)].concat();
    let (from, to) = envelope(&samples).audible(-60.0, 0.0).unwrap();
    assert!((from - 1.0).abs() < 0.011 && (to - 4.0).abs() < 0.011);
}

#[test]
fn a_file_with_nothing_has_no_sound() {
    assert_eq!(envelope(&[]).audible(-60.0, 0.0), None);
    assert_eq!(envelope(&[]).between(0.0, 1.0), Peak::default());
    assert_eq!(Envelope::default().between(0.0, 1.0), Peak::default());
}

#[test]
fn between_two_moments_there_is_always_a_stretch() {
    let samples = [silence(0.5), tone(0.5, 0.0, [1.0; 2])].concat();
    let envelope = envelope(&samples);
    assert_eq!(envelope.between(0.1, 0.4), Peak::default());
    assert!(envelope.between(0.4, 0.6).max > 32_000);
    assert!(envelope.between(0.6, 0.600_01).max > 32_000);
    assert_eq!(envelope.between(1.0, 2.0), Peak::default());
}

#[test]
fn a_rounding_never_shows_the_stretch_before() {
    let mut builder = EnvelopeBuilder::new(48_000, 5);
    for n in 0..20_000 {
        builder.push(&[(n % 100) as f32 / 100.0; 480]);
    }
    let envelope = builder.finish();
    for (n, peak) in envelope.peaks.iter().enumerate() {
        let start = n as f64 * 0.005;
        assert_eq!(envelope.between(start, start), *peak, "{n}");
    }
}
