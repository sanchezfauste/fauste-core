# CLAUDE.md

The canonical guide for AI agents and people working on Fauste Core, the
libraries that the Fauste applications share. The binding design is
[`docs/superpowers/specs/2026-12-24-fauste-core-design.md`](docs/superpowers/specs/2026-12-24-fauste-core-design.md).

## Rules

1. **Language.** All code, identifiers, comments, docs, specs, plans and
   commit messages are in **English**. Answer the maintainer in the language
   they write in (usually Spanish).
2. **Product names.** Never name a third-party product anywhere: code,
   comments, docs, specs, plans, commits, branches, issues, PRs, releases,
   images or metadata. Describe behaviour in its own terms. The only
   exceptions, where they are needed: dependencies; standards, protocols and
   formats; operating systems, audio systems and stores; development tools
   needed to build or contribute; and legal notices, always complete. Other
   applications and hardware brands or models are never allowed. If the
   maintainer mentions one in a conversation, it does not reach a file.
3. **Admission.** Code enters when two or more applications use it, or when
   one uses it and others could reuse it as it is (spec §2). No application
   behaviour and no application types.
4. **Conventions over invention.** Use established names: audio, the Rust
   API guidelines, Conventional Commits, SemVer.
5. **No hardcoded product limits.** What an application may want to change is
   a parameter.
6. **Real-time safety.** Code that can run on the device callback never
   allocates, frees, locks, logs, does I/O or panics.
7. **Safety lints.** `unsafe_code` is forbidden. `unwrap`, `expect` and
   `panic` are denied outside tests. Every crate denies
   `clippy::indexing_slicing`: use `get`.
8. **Never crash on bad data.** Audio files are untrusted: they give an
   error, never a panic.
9. **The public API is a contract.** Several applications depend on it. A
   breaking change is marked with `!`, explains the migration, and needs a
   reason that no application could solve on its own.
10. **Licence.** `GPL-3.0-or-later` plus the attribution term in `NOTICE`.
    New crates inherit `license.workspace = true`.

## Commands

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                          # no audio device needed
cargo test -p <crate> --test it <file>::<name>  # focused run
cargo deny check                                # after dependency changes
scripts/prune_target.py                         # free disk: old builds (`pre-push` runs it over 10 GB)
python3 -m unittest discover -s scripts/tests   # script tests
scripts/check_names.py range origin/master..HEAD  # rule 2, on every commit of the branch
scripts/check-commits.sh origin/master          # commit subjects vs Conventional Commits
scripts/check-consumer.sh [<url> <tag>]         # an application that uses the crates by git (needs jq)
scripts/check-release-bump.sh                   # a release keeps Cargo.lock consistent (needs node)
```

Only commit when fmt, clippy and the whole test suite pass.

## Workflow and skills

The project uses the **superpowers** skills in Claude Code:

| When | Skill |
|---|---|
| New crate or behaviour change | `superpowers:brainstorming` → update the spec in `docs/superpowers/specs/` |
| Turning a spec into work | `superpowers:writing-plans` → `docs/superpowers/plans/YYYY-MM-DD-phaseN-planM-<topic>.md` |
| Implementing a plan | `superpowers:executing-plans` (inline, the default here) or `superpowers:subagent-driven-development` |
| Any code | `superpowers:test-driven-development`: watch every new test fail first |
| Any bug or unexpected output | `superpowers:systematic-debugging` |
| Before saying "done" | `superpowers:verification-before-completion` |
| End of a plan | `superpowers:requesting-code-review` with a fresh reviewer; fix Critical and Important findings test-first, and defer the Minor ones in the ledger |
| Merging | `superpowers:finishing-a-development-branch` |

Progress ledgers live in `.superpowers/sdd/<plan>/progress.md` (git-ignored).
Record every deviation from a plan as
`Ruling: <decision> — <why> — <cost if wrong>`.

### Hooks and project agents

- **Git hooks** (`.githooks`, on with `git config core.hooksPath .githooks`):
  `pre-commit`, `commit-msg` and `pre-push` run `scripts/check_names.py`
  (rule 2), and `commit-msg` checks Conventional Commits. They fail without
  the local list of names (see [CONTRIBUTING.md](CONTRIBUTING.md#product-names)).
- **Claude Code hooks** (`.claude/settings.json`, bash and `jq`):
  `rustfmt-on-edit.sh` formats edited Rust files; `guard-protected-files.sh`
  protects what release-please owns and asks before an edit in `vendor/`;
  `guard-product-names.sh` requires the git hooks to be on and checks the
  text that `gh` sends.
- **Review agents** (`.claude/agents/`, read-only): `rt-safety-reviewer` when
  a diff touches code on the device callback, `docs-sync-checker` before a PR.

### Pull requests

Every change reaches `master` through a pull request.

1. Branch from an up-to-date `master`: `feat/…`, `fix/…`, `docs/…`, `ci/…`,
   `chore/…`.
2. Commit with fmt, clippy and the whole suite green.
3. Open the PR with `gh pr create`, following
   `.github/pull_request_template.md`. The title is a Conventional Commit.
4. Wait for CI (`gh pr checks --watch`). A red check is fixed on the branch,
   never bypassed.
5. When it is reviewed and green, `gh pr merge --merge --delete-branch`.

A change that an application needs is finished when that application uses the
release with it, in its own PR.

### Documentation is part of every change

`README.md`, `docs/technical/`, the spec and the plan, this file, and
`vendor/*/VENDORED.md` say the same as the code, in the same PR.
`CHANGELOG.md` is never edited by hand.

## Commits and releases

- Conventional Commits: `type(scope)!: summary`. Scopes are crate or area
  names (`backends`, `decode`, `dsp`, `deps`, `ci`, `docs`). The body
  explains *why*. Agent commits end with the trailer the harness provides.
- SemVer. release-please owns `CHANGELOG.md`, the version in `Cargo.toml` and
  `Cargo.lock`, and `.release-please-manifest.json`. See
  [the release process](docs/technical/release-process.md).
- Commits before the first release come from Fauste Player: their
  `sanchezfauste/fauste-player#N` references are pull requests there.

## Where things are

| Path | Content |
|---|---|
| `crates/fc-backends` | `AudioBackend` trait, the system backends, Null, Offline |
| `crates/fc-decode` | File decoding and downmix |
| `crates/fc-analysis` | Waveform, audible part and loudness of a file, and a cache on disk |
| `crates/fc-dsp` | Ramps, resampling, K-weighting, true peak, loudness |
| `vendor/opus-decoder` | A patched copy (a real FFT), a path dependency |
| `vendor/symphonia-format-mkv` | A patched copy (seeking), through `[patch.crates-io]`, repeated by each application |
| `docs/technical` | Technical documentation |
| `docs/superpowers` | Specs and plans |
| `scripts` | The checks that CI and the hooks run |
