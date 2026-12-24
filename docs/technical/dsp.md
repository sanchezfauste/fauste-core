# Shared signal processing (`fc-dsp`)

> The engine, the buses, Settings and the `fp-…` crates that this page
> mentions are those of
> [Fauste Player](https://github.com/sanchezfauste/fauste-player), the first
> application that used this crate, and so are the specs it cites.

`fc-dsp` holds the signal processing that both the audio engine and the
analysis use. It does no I/O, forbids `unsafe` and
denies `clippy::indexing_slicing`.

| Module | What | Used by |
|---|---|---|
| `kweight` | The ITU-R BS.1770 K-weighting: the pre-filter (high shelf) and the RLB high-pass, as two biquads derived for any rate from the standard's analogue prototypes. Filter states are flushed below 1e-20. | The mixer (per slot, on the device callback) and `loudness` |
| `truepeak` | The BS.1770-5 Annex 2 true-peak interpolator: 4× oversampling with the published order-48 FIR, in floating point. | The mixer and `loudness` |
| `loudness` | `LoudnessMeter`: the integrated loudness of a whole programme, gated (absolute −70 LUFS, relative −10 LU) over 400 ms blocks with a 100 ms hop, both channels weighted 1.0, and the largest true peak of both channels. | The analysis (loudness normalization spec N4) |

`KWeighting::process` and `TruePeak::push` use fixed arrays only and are
real-time safe. `LoudnessMeter` keeps the energy of every 100 ms hop
(about 36 000 numbers per hour of audio) and is never used on the device
callback.

The hop is the file's rate divided by ten, rounded down to whole frames
(at least one), so rates such as 11 025 Hz work; a gating block is four
hops (`gating_block_frames`), never longer than 400 ms, so a file of
400 ms or more always holds one. The analysis uses the same function to
tell a file too short to measure.
A trailing part shorter than one hop (100 ms, rounded down to whole frames) is not measured.

A programme shorter than one gating block (400 ms) gives no measurement;
one with no block above the absolute gate has no integrated loudness. The
true peak of digital silence is reported as `SILENCE_DBTP` (−200 dBTP)
so that it is always a finite number. Samples that are not finite count
as silence. A push may end mid-frame: the half frame is carried to the
next push, so the channels never swap, and one never completed is
ignored. A true peak above
+60 dBTP (`MAX_PLAUSIBLE_DBTP`) means a corrupt file, and gives no
measurement rather than one that would silence the track.

## Ramps and resampling

| Module | What |
|---|---|
| `ramp` | `Ramp`: a gain that moves to a target sample by sample, linear or equal power, and can change its target at any moment from where it is. Real-time safe. |
| `resample` | `StreamResampler`: interleaved stereo from one rate to another in blocks of any size, with the filter delay removed in whole frames (a constant shift of up to one output frame, about 20 µs, is left) and an output of exactly `input × ratio` frames. `aligned_preroll` says how much earlier to start so that a start in the middle gives the samples of a continuous stream. It allocates: for the threads that read files, never for the device callback. |

They came from the engine of Fauste Player when Fauste Live needed them.

Tests: `crates/fc-dsp/tests/it/resample.rs`, the unit tests in `ramp.rs`,
`crates/fc-dsp/tests/it/filters.rs` (the standard's coefficients, EBU
Tech 3341 true-peak cases 15–23) and `crates/fc-dsp/tests/it/loudness.rs`
(EBU Tech 3341 cases 1–5 for integrated loudness, rates from 8 to 96 kHz,
short and silent programmes, non-finite input).
