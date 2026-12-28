use fc_decode::FileDecoder;
use fc_dsp::loudness::{Loudness, LoudnessMeter};

use crate::{Envelope, EnvelopeBuilder};

/// What a file is like.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    pub envelope: Envelope,
    /// `None`: it is too short to be measured (0.4 s), or damaged.
    pub loudness: Option<Loudness>,
    /// Why the reading ended before the file did. What is before is good.
    pub damage: Option<String>,
}

/// Reads from where the decoder is to the end. `goes_on` is asked between
/// blocks; with `false` it stops and gives `Ok(None)`. It is an error when
/// nothing at all can be read.
pub fn analyse(
    decoder: &mut FileDecoder,
    bucket_ms: u32,
    goes_on: &dyn Fn() -> bool,
) -> Result<Option<Analysis>, String> {
    let rate = decoder.sample_rate();
    let mut envelope = EnvelopeBuilder::new(rate, bucket_ms);
    let mut meter = LoudnessMeter::new(rate);
    let mut block = Vec::new();
    let mut damage = None;
    let mut any = false;
    loop {
        if !goes_on() {
            return Ok(None);
        }
        block.clear();
        match decoder.next_block(&mut block) {
            Ok(more) => {
                any |= !block.is_empty();
                envelope.push(&block);
                meter.push(&block);
                if !more {
                    break;
                }
            }
            Err(error) if any => {
                damage = Some(error);
                break;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(Some(Analysis {
        envelope: envelope.finish(),
        loudness: meter.finish(),
        damage,
    }))
}
