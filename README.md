<h1 align="center">Fauste Core</h1>

<p align="center"><strong>The audio libraries that the Fauste applications share.</strong></p>

<p align="center">
  <a href="https://github.com/sanchezfauste/fauste-core/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/sanchezfauste/fauste-core?display_name=tag&sort=semver"></a>
  <a href="https://github.com/sanchezfauste/fauste-core/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sanchezfauste/fauste-core/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence: GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue.svg"></a>
  <img alt="Platforms: Linux, Windows, macOS, Android" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Android-lightgrey.svg">
</p>

<p align="center">
  <a href="https://github.com/sanchezfauste/fauste-core/releases/latest"><strong>Latest release</strong></a>
  &middot;
  <a href="docs/technical/README.md"><strong>Technical documentation</strong></a>
</p>

**Fauste Core** is a set of Rust libraries: audio output on every system,
decoding of many file formats, and loudness measurement. The code was born in
[Fauste Player](https://github.com/sanchezfauste/fauste-player) and keeps its
history. It is not an application: there is nothing here to install.

> **Built with AI assistance, provided as is.** Fauste Core and its
> documentation were developed with substantial help from AI tools. It comes
> without any warranty and you use it at your own risk: see the
> [Disclaimer](#disclaimer).

## Contents

[The crates](#the-crates) · [Platform support](#platform-support) · [Use it](#use-it) · [Develop](#develop) · [How it is built](#how-it-is-built) · [Versioning and releases](#versioning-and-releases) · [Documentation](#documentation) · [Working with AI agents](#working-with-ai-agents) · [The Fauste family](#the-fauste-family) · [Contributing](#contributing) · [Security](#security) · [Disclaimer](#disclaimer) · [Licence](#licence)

## The crates

- **`fc-backends`:** audio output behind one trait. The systems of each
  platform, exclusive access with unconverted samples, DSD output, a silent
  backend, and an offline one for tests that check every sample.
- **`fc-decode`:** WAV, AIFF, CAF, FLAC, MP1/2/3, AAC, ALAC, Vorbis, Opus,
  Matroska, WavPack, Monkey's Audio and DSD files into stereo `f32`, with
  seeking to the frame wherever the file allows it. More than two channels are downmixed.
- **`fc-analysis`:** what a file is like, from one reading: its waveform to
  draw, where it sounds, its loudness. And a cache of it on disk.
- **`fc-dsp`:** gain ramps, sample-rate conversion, K-weighting, true peak
  and integrated loudness (ITU-R BS.1770). The ramps and filters are safe on
  the audio thread.

No crate has `unsafe` code. Code enters this repository when two or more
Fauste applications use it, or when one uses it and others could reuse it.

## Platform support

| System | Audio systems |
|---|---|
| Linux | ALSA, PulseAudio; PipeWire and JACK as optional features |
| Windows | WASAPI, shared and exclusive; ASIO and JACK as optional features |
| macOS | Core Audio, with exclusive access; JACK as an optional feature |
| Android | AAudio |

## Use it

The crates are used from this repository, by release tag:

<!-- x-release-please-start-version -->
```toml
[dependencies]
fc-analysis = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.3.1" }
fc-backends = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.3.1" }
fc-decode = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.3.1" }
fc-dsp = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.3.1" }

# Matroska files seek to the right place only with this patched copy. Cargo
# does not take patches from a dependency, so the application repeats it.
[patch.crates-io]
symphonia-format-mkv = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.3.1" }
```
<!-- x-release-please-end -->

If the application checks its sources with `cargo deny`, allow this one:

```toml
[sources]
unknown-git = "deny"
allow-git = ["https://github.com/sanchezfauste/fauste-core"]
```

To work on both at once, point the application to a local copy in its
`.cargo/config.toml`, and do not commit it:

```toml
[patch."https://github.com/sanchezfauste/fauste-core"]
fc-decode = { path = "../fauste-core/crates/fc-decode" }
```

[Using Fauste Core from an application](docs/technical/using.md) has the whole
set-up, an example, and what to do to update or to bring code here.

## Develop

On Linux, install `pkg-config`, `libasound2-dev` and `libdbus-1-dev` first.
The Rust version is pinned in `rust-toolchain.toml`.

```sh
cargo fmt --all                                        # format
cargo clippy --workspace --all-targets -- -D warnings  # lint (CI fails on any warning)
cargo test --workspace                                 # all tests: no sound card needed
cargo deny check                                       # licences, advisories, sources
scripts/check-consumer.sh                              # an application that uses the crates by git
git config core.hooksPath .githooks                    # enable the hooks (see CONTRIBUTING.md)
```

### Rules the code follows

- **No `unsafe`** (`forbid` workspace-wide), and no `unwrap`, `expect` or
  `panic` outside tests. Every crate denies `clippy::indexing_slicing`.
- **The real-time thread never allocates, frees, locks, logs or panics.**
- **No application behaviour:** no player rules, cues or screens.
- **TDD:** write the failing test first.
- **English** for all code, identifiers, comments, commits and docs.

## How it is built

The [design spec](docs/superpowers/specs/2026-12-24-fauste-core-design.md)
says what enters the repository and how applications use it. Work is split
into plans in [`docs/superpowers/plans`](docs/superpowers/plans), executed
with test-driven development and reviewed, and reaches `master` through a
pull request once CI is green on every system.

## Versioning and releases

- [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
  Every crate has the same version.
- [release-please](https://github.com/googleapis/release-please) keeps a
  release PR that bumps the version and writes the changelog. Merging it
  tags `vX.Y.Z`.

See [Release process](docs/technical/release-process.md).

## Documentation

- [Technical documentation](docs/technical/README.md)
- [Design spec](docs/superpowers/specs/2026-12-24-fauste-core-design.md) and [implementation plans](docs/superpowers/plans)

## Working with AI agents

The project is developed with Claude Code and the **superpowers** skills.
[`CLAUDE.md`](CLAUDE.md) is the canonical guide for agents (rules, commands,
workflow). [`AGENTS.md`](AGENTS.md) points other agents to it. The `.claude/`
folder adds hooks and two read-only review agents; see "Hooks and project
agents" in `CLAUDE.md`.

## The Fauste family

- [**Fauste Player**](https://github.com/sanchezfauste/fauste-player): radio playout for the desktop.
- [**Fauste Keys**](https://github.com/sanchezfauste/fauste-keys): an arranger keyboard for the desktop.
- [**Fauste Live**](https://github.com/sanchezfauste/fauste-live): sound cues for theatre, dance and events (no release yet).
- [**Fauste Audio Inspector**](https://github.com/sanchezfauste/fauste-audio-inspector): what an audio file really holds, explained (no release yet).
- **Fauste Core**: the audio libraries they share.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

See [SECURITY.md](SECURITY.md). The libraries make no network connections,
other than to an audio server when the system uses one, and send no
telemetry.

## Disclaimer

Fauste Core and its documentation were developed with substantial help from
AI tools and may contain errors.

The program is provided "AS IS", without warranty of any kind, express or
implied, including the warranties of merchantability, fitness for a
particular purpose and non-infringement. You use it entirely at your own
risk. To the maximum extent permitted by applicable law, the author and the
contributors are not liable for any damages of any kind, whether direct,
indirect, incidental or consequential, including silence or interruptions in
a broadcast or a show, loss of data, and damage to equipment or hearing
caused by audio levels.

This notice summarises, and does not replace, sections 15 and 16 of the
[GNU General Public License](LICENSE) (disclaimer of warranty and limitation
of liability).

## Licence

Fauste Core is free software, released under the
[GNU General Public License](LICENSE) version 3 or (at your option) any later
version (`GPL-3.0-or-later`). Copyright (C) 2026 Marc Sánchez Fauste.

[`NOTICE`](NOTICE) adds one term, under section 7(b) of the licence: anyone
who conveys the program, modified or not, must keep this attribution, with
its link, in the About window of the application that uses it (or the
equivalent screen that shows credits to users):

> [Fauste Core](https://github.com/sanchezfauste/fauste-core) by Marc Sánchez Fauste

The libraries in `vendor/` keep their own licences.
