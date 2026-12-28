# Fauste Core — Design Spec

- **Date:** 2026-12-24
- **Status:** Draft for review
- **Scope of this document:** what Fauste Core is, the rule for what enters it, the first extraction from Fauste Player, and how applications use it.

---

## 1. Purpose

Fauste Core holds the Rust libraries that the Fauste applications share. It is not an application: it has no window, no installer and no website of its own.

Without it, each application would copy the audio code of Fauste Player and every fix would have to be made several times. Fauste Keys already carries adapted copies of small parts of Fauste Player.

### Goals

- One place, one test suite and one version for the shared audio code.
- An application chooses when to move to a new version; a change here never reaches an application by itself.
- Fauste Player keeps behaving exactly as before.

### Non-goals

- Application behaviour: player rules, cue rules, sessions, screens.
- Publishing to a package registry. The crates are used from this repository.

### Anti-goals (a failure even if it works)

- Becoming a drawer for code that only one application uses.
- A change made for one application that breaks another.

## 2. The admission rule

Code enters Fauste Core in one of two cases:

- **Two or more applications use it.** The pull request names them, and the second one adopts it in its next plan.
- **One application uses it and others could reuse it as it is.** It does something general with audio, such as choosing the channels of a file, and not something of that application. The pull request names who uses it and who could, and what for.

Code that no application uses does not enter: nobody would try it.

Code that needs one application's domain types does not enter until those types are replaced by plain parameters.

## 3. Rules shared with the family

Fauste Core follows the same `CLAUDE.md` rules as Fauste Player: English, established names, no hardcoded product limits, real-time safety, safety lints, never crash on bad data, Conventional Commits, SemVer, TDD, review, and pull requests with CI on Linux, Windows and macOS. Specs live in `docs/superpowers/specs`, plans in `docs/superpowers/plans`.

Licence: `GPL-3.0-or-later` with a `NOTICE`, as in Fauste Player. The copyright holder is the same.

### Product names

Never name a third-party product anywhere: code, comments, docs, specs, plans, commits, branches, issues, pull requests, releases, images or metadata. Describe behaviour in its own terms. Only these are allowed, and only where they are needed:

- dependencies, in manifests and in the technical documentation that explains them;
- standards, protocols and formats;
- operating systems, audio systems and the stores where an application is published;
- development tools needed to build or contribute;
- legal notices and licences, always complete.

Other applications, even auxiliary ones, and hardware brands and models are not allowed.

**Checks.** The list of names is never committed.

- `scripts/check-names.sh` checks text, a diff or a commit range against the list. It reports the file and line, never the name.
- `.githooks` runs it in `pre-commit`, `commit-msg` and `pre-push` (which also checks the branch name). Without a list the hooks **fail** and say how to set one.
- The list is read from `$FAUSTE_FORBIDDEN_NAMES`, else `~/.config/fauste/forbidden-names.txt`, one list for the new repositories, in the format Fauste Player uses.
- The Claude Code hook covers `gh` text (pull requests, issues, releases), which git hooks do not see.
- CI runs it on every pull request (diff, commits, title, body, branch) with the list in the `FORBIDDEN_NAMES` secret. Pull requests from forks and Dependabot get no secrets: there the job says "not checked" and the maintainer runs the script before merging.
- Images cannot be checked by a script. Screenshots come only from scripted scenes with invented content.

## 4. First extraction

| Fauste Player | Fauste Core | Content |
|---|---|---|
| `fp-backends` | `fc-backends` | The `AudioBackend` trait, the system backends, the Null and Offline backends, exclusive access, Android output identities |
| `fp-dsp` | `fc-dsp` | K-weighting, true peak, BS.1770 loudness |
| `fp-decode` | `fc-decode` | Decoding of every format, downmix, thread priority |
| `vendor/opus-decoder` | `vendor/opus-decoder` | The patched copy |
| `vendor/symphonia-format-mkv` | `vendor/symphonia-format-mkv` | The patched copy |

Checked in the source of Fauste Player 0.16.0: none of the three crates depends on another crate of the workspace, in the code or in the tests.

**What stays out for now:** the resampler and the ramps in `fp-engine`. They are good candidates: they move in when Fauste Live's engine uses them, in the same plan. The bus mixer, the conductor, the analysis and the interface stay in Fauste Player.

**`fc-analysis`** (2026-12-29) is not an extraction: it is what Fauste Player's analysis does that has nothing of a player, written again with plain parameters for Fauste Live, which uses it. Fauste Player could take it for its waveforms, its trimming and its cache; its segue and outro points stay there, because they are rules of a player. It adds no behaviour to the other crates.

- **C11** One reading of the file gives everything. It can be stopped between blocks.
- **C12** What a listener hears in any channel is never taken for silence: the threshold is applied to each channel, not to their sum.
- **C13** The cache may be deleted at any moment and nothing but time is lost. An entry that is damaged, of another version or of a file that changed is never used. Writing is atomic, and sweeping touches only its own files.

### Rules of the extraction

- **C1** The behaviour and the public API do not change. Only crate names, the names of threads (`fp-…` to `fc-…`) and references to specs change.
- **C2** The history of the extracted paths is kept. References such as `#331` in old commit messages are rewritten to `sanchezfauste/fauste-player#331`, so they do not point to unrelated pull requests here.
- **C3** Every test of the three crates moves with them and passes on the three systems.
- **C4** The names check runs on the whole imported history before the first push.

## 5. How applications use it

- **C5** Applications depend on a release tag:
  `fc-decode = { git = "https://github.com/sanchezfauste/fauste-core", tag = "v0.1.0" }`.
  Never on a branch.
- **C6** All the crates share one version, released by release-please. A release is a tag, notes and a changelog; there are no binaries. Before 1.0, a breaking change bumps the minor version.
- **C7** `[patch.crates-io]` of a dependency is not applied to the application that uses it. So:
  - `opus-decoder` becomes a normal path dependency of `fc-decode`, and applications get the patched copy with nothing to do;
  - `symphonia-format-mkv` is pulled in by `symphonia`, so each application repeats that one patch line, pointing to the same tag. Without it only seeking in Matroska files is worse. `README.md` documents the line.
- **C8** An application's `deny.toml` allows this one git source and keeps `unknown-git = "deny"`.
- **C9** To work on both at once, a developer overrides the source with a local path in an uncommitted Cargo configuration.
- **C10** CI builds the libraries for Android too (`arm64-v8a`), since Fauste Player and later Fauste Live need it.

## 6. Migration

1. **Create Fauste Core** with §4, the family's CI, hooks and documents. Release `v0.1.0`.
2. **Fauste Live** uses that tag from its first commit with code.
3. **Fauste Player** changes the origin of the three crates in one pull request with no change of behaviour. It must pass its whole suite, its Android build and every package build (the Flatpak sources generator must accept a git dependency). **It needs the maintainer's separate approval.** Done on 2026-12-25 with v0.3.0, ramps and resampler included.
4. **Later, by the admission rule:** the resampler and ramps; the process link of Fauste Live if Fauste Player adopts it; Fauste Keys if it wants the backends. Fauste Audio Inspector plans to need `fc-dsp` in its Phase 3 and may share the theme and translations code; it has a decoder of its own, for good reasons, and does not use `fc-decode`.

[Using Fauste Core](../../technical/using.md) is the guide for the next application.

## 7. Approaches considered

- **Everything in Fauste Player's repository.** One place and atomic changes, but one version and one release for unrelated applications, and the heaviest CI for every change.
- **Fauste Live depends on Fauste Player's repository.** Nothing to migrate, but Fauste Live's needs would change a published application, and each update brings the whole repository.
- **A shared repository (chosen by the maintainer).** Independent versions and a clear owner for shared code. The cost is a second pull request for each shared fix.

## 8. README and documentation

The README has the skeleton of the family's: name and one-line description, badges, links, the AI-assistance notice, contents, what each crate offers, platform support, how to use it, develop, how it is built, versioning, documentation, working with AI agents, contributing, security, disclaimer, licence, and the shared **The Fauste family** section. It has no screenshot and no install section.

`docs/technical` receives the pages of Fauste Player about backends, decoding and signal processing.

## 9. Testing

The existing suites, unchanged: conformance of the backends, formats and seeking, filter coefficients, `assert_no_alloc` where it is used. CI has the same required checks as Fauste Player except the package build, which is replaced by a build of an example application that uses the crates by git, to prove C5 and C7.

## 10. Left to the builder

- The tool used to filter the history.
- The split of the CI jobs.
- The exact wording of the thread names and error texts affected by C1.
