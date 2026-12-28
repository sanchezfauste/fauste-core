# Fauste Core — Technical documentation

For developers and maintainers. The binding design is the spec,
[`docs/superpowers/specs/2026-12-24-fauste-core-design.md`](../superpowers/specs/2026-12-24-fauste-core-design.md).

| Document | Content |
|---|---|
| [Using Fauste Core](using.md) | For applications: what to take, the set-up, an example, how to bring code here |
| [Backends](backends.md) | `fc-backends`: the backend trait, the implemented backends, exclusive access, DSD output |
| [Decoding](decoding.md) | `fc-decode`: formats, downmix, seeking, DSD to PCM |
| [Analysis](analysis.md) | `fc-analysis`: waveform, audible part, loudness, the cache |
| [Shared signal processing](dsp.md) | `fc-dsp`: ramps, resampling, K-weighting, true peak, integrated loudness |
| [Testing](testing.md) | Test layers, on-device checks, the application check |
| [Release process](release-process.md) | Versioning, releases, how an application updates |

The implementation plans in [`docs/superpowers/plans`](../superpowers/plans)
record how each part was built.
