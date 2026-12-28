# Using Fauste Core from an application

For whoever starts a Fauste application, or brings one of its parts here.

## What there is

| You need | Take | Read |
|---|---|---|
| To play through a sound card, list the devices, survive an unplugged one, bit-perfect or DSD output | `fc-backends` | [Backends](backends.md) |
| To test an audio engine with no sound card, sample by sample | `fc-backends`, `OfflineBackend` | [Backends](backends.md) |
| To read an audio file, seek in it, choose its channels | `fc-decode` | [Decoding](decoding.md) |
| To give a thread that decodes or analyses its priority | `fc-decode`, `priority` | [Decoding](decoding.md) |
| To draw the waveform of a file, find where it sounds, measure its loudness, and keep that on disk | `fc-analysis` | [Analysis](analysis.md) |
| Fades, sample-rate conversion, loudness, true peak | `fc-dsp` | [Signal processing](dsp.md) |

`fc-decode` is for playing: it gives stereo `f32`, skips a damaged packet and
goes on. An application that must see every channel, the original samples or
the damage needs a decoder of its own, as Fauste Audio Inspector has.

What is not here belongs to each application: the mixer, the cues or the
playlists, the sessions and the screens.

Who uses it today: Fauste Player and Fauste Live, all but `fc-analysis`, which
is for Fauste Live and comes from what Fauste Player does.

## Set it up

1. **`Cargo.toml` of the workspace:** copy the lines of the
   [README](../../README.md#use-it), for the crates that you need. Every line
   names the same release.
2. **The patch line:** only with `fc-decode`. Cargo does not take patches from
   a dependency, and without it seeking in some Matroska files is wrong.
   Nothing warns you: check it with
   `cargo tree -i symphonia-format-mkv`, which must show this repository.
3. **`deny.toml`:** allow this git source, as in the README. The licence of
   these crates is `GPL-3.0-or-later`; with `[licenses.private] ignore = true`
   the check skips them, since they are not published.
4. **Dependabot:** ignore `fc-*` and `symphonia-format-mkv`. It would move one
   line at a time, and the build would have two versions of the same crate.

   ```yaml
   ignore:
     - dependency-name: fc-*
     - dependency-name: symphonia-format-mkv
   ```
5. **System packages** (Linux): `pkg-config`, `libasound2-dev` and
   `libdbus-1-dev`, in CI too.
6. **Other audio systems:** `pipewire`, `jack` and `asio` are features of
   `fc-backends`. Forward them from the crate of the binary
   (`jack = ["fc-backends/jack"]`), so that each package chooses.
   [Backends](backends.md) says what each one needs to build.
7. **Panics:** keep `panic = "unwind"` (the default) if the application
   isolates the panics of its threads.

The packages that build with no network work too: the usual generator of
Flatpak sources reads this repository, its tag and its patched copies from
`Cargo.lock`.

## An example

It plays a file on the default output. `scripts/check-consumer.sh` builds it
from this page.

```rust
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use fc_backends::{Renderer, StreamConfig, StreamErrorKind, StreamErrorSink, system_backends};
use fc_decode::FileDecoder;

/// Runs on the audio thread: it never allocates, locks, logs or panics.
struct Play {
    samples: Vec<f32>,
    at: usize,
}

impl Renderer for Play {
    fn render(&mut self, out: &mut [f32], channels: usize) {
        for frame in out.chunks_mut(channels.max(1)) {
            for (side, sample) in frame.iter_mut().enumerate() {
                // The decoder always gives stereo; other channels are silent.
                *sample = match side {
                    0 | 1 => self.samples.get(self.at + side).copied().unwrap_or(0.0),
                    _ => 0.0,
                };
            }
            self.at = self.at.saturating_add(2);
        }
    }
}

struct Errors;

impl StreamErrorSink for Errors {
    fn report(&self, _kind: StreamErrorKind) {
        // An application sets an atomic here, and another thread reads it.
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("which file?")?;
    let mut file = FileDecoder::open(Path::new(&path))?;
    let rate = file.sample_rate();
    let mut samples = Vec::new();
    while file.next_block(&mut samples)? {}
    let secs = samples.len() as f64 / 2.0 / f64::from(rate);

    let (backend, device) = system_backends()
        .into_iter()
        .find_map(|b| b.default_device().map(|d| (b, d)))
        .ok_or("no audio output")?;
    let config = StreamConfig {
        sample_rate: rate,
        buffer_frames: 512,
        channels: 2,
        exclusive: false,
        dsd: None,
        exact_buffer: false,
        shared_buffer_us: 0,
    };
    let play = Box::new(Play { samples, at: 0 });
    let _stream = backend.open_output(&device, config, play, Arc::new(Errors))?;
    // The sound stops when the stream is dropped.
    std::thread::sleep(Duration::from_secs_f64(secs + 0.2));
    Ok(())
}
```

A real application reads the file on another thread while it plays, and
resamples it to the rate of the device (`fc_dsp::resample`). The engines of
Fauste Player (`crates/fp-engine`) and Fauste Live (`crates/fl-engine`) do.

## What it asks of the application

- **A renderer never allocates, frees, locks, logs, does I/O or panics.**
  `Ramp`, `KWeighting` and `TruePeak` are safe there; the decoders,
  `StreamResampler`, `LoudnessMeter` and `fc-analysis` are not.
- **`OutputStream::config` is what is in use**, not what was asked for.
- **A lost device is reported to the `StreamErrorSink`**, on the audio thread
  or on one of the system. Dropping the stream and opening another one is up
  to the application.
- **A file that cannot be read is an error, never a panic.** Show it.

## Move to a new version, or change something here

- [How an application updates](release-process.md#how-an-application-updates).
- To work on both at once, use the local copy of the
  [README](../../README.md#use-it), and do not commit it.
- **To bring code here:** it enters when two applications use it, or when one
  uses it and others could reuse it as it is (spec §2). Replace the types of
  the application with plain parameters, bring its tests, and say in the pull
  request who uses it and who could. The work ends when the application uses
  the release with it and its own copy is gone.
- Before you write something general with audio in an application, look here
  first.
