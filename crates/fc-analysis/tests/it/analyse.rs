use std::cell::Cell;
use std::path::{Path, PathBuf};

use fc_analysis::analyse;
use fc_decode::FileDecoder;

fn tone(folder: &Path, secs: u32) -> PathBuf {
    let file = folder.join("tone.wav");
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&file, spec).unwrap();
    for n in 0..48_000 * secs {
        let turn = f64::from(n) * 997.0 / 48_000.0 * std::f64::consts::TAU;
        // At -23 dBFS each side: -23 LUFS, by EBU Tech 3341.
        let sample = (turn.sin() * 0.070_79 * 32_767.0).round() as i16;
        writer.write_sample(sample).unwrap();
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();
    file
}

#[test]
fn one_reading_gives_the_shape_and_the_loudness() {
    let folder = tempfile::tempdir().unwrap();
    let mut decoder = FileDecoder::open(&tone(folder.path(), 3)).unwrap();
    let analysis = analyse(&mut decoder, 5, &|| true).unwrap().unwrap();
    assert_eq!(analysis.damage, None);
    assert_eq!(analysis.envelope.secs, 3.0);
    assert_eq!(analysis.envelope.peaks.len(), 600);
    let loudness = analysis.loudness.unwrap();
    assert!((loudness.integrated_lufs.unwrap() + 23.0).abs() < 0.1);
    assert!((loudness.true_peak_dbtp + 23.0).abs() < 0.2);
}

#[test]
fn it_stops_when_it_is_no_longer_wanted() {
    let folder = tempfile::tempdir().unwrap();
    let mut decoder = FileDecoder::open(&tone(folder.path(), 3)).unwrap();
    let left = Cell::new(3);
    let goes_on = || {
        left.set(left.get() - 1);
        left.get() > 0
    };
    assert_eq!(analyse(&mut decoder, 5, &goes_on), Ok(None));
    assert_eq!(left.get(), 0);
}
