# Fauste Core Extraction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publish `v0.1.0` of Fauste Core: the backends, signal processing and decoding crates of Fauste Player, with their history, tests, CI and releases.

**Architecture:** The history of five paths is filtered out of a scratch clone of Fauste Player and becomes `master`. Everything else (workspace, checks, CI, documents) arrives on top through a pull request.

**Tech Stack:** Rust 1.98.1 (edition 2024), Python 3 for the names check, GitHub Actions, release-please.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-core-design.md`

## Global Constraints

- Behaviour and public API do not change (C1). Only crate names, thread names (`fp-…` to `fc-…`) and references change.
- Fauste Player's repository is read only: work on a scratch clone.
- Never name a third-party product outside the exceptions of spec §3; the list of names is never committed and a found name is never printed.
- English everywhere. Conventional Commits. `unsafe_code` forbidden; `unwrap`, `expect`, `panic` denied outside tests.
- Licence `GPL-3.0-or-later`. Toolchain pinned to 1.98.1.

## Review Focus

- A contributor with no names list commits: the hook fails and says how to set a list or that hooks are optional, not a stack trace. (Task 2)
- A name inside a commit that a later commit of the branch removes: still reported. (Task 2)
- A name in a file path or branch name, not in the content. (Task 2)
- An application that uses the crates by git without the Matroska patch line: it still builds. (Task 4)
- An old commit message with `#331`: links to Fauste Player, not to a pull request here. (Task 1)

---

### Task 1: Import the history

**Files:** `crates/fc-{backends,dsp,decode}`, `vendor/{opus-decoder,symphonia-format-mkv}`

- [ ] Clone Fauste Player's `master` into the scratch folder; filter it to the five paths with `git-filter-repo`, renaming `crates/fp-X` to `crates/fc-X` and rewriting `(?<![\w/])#(\d+)` in messages to `sanchezfauste/fauste-player#\1`.
- [ ] Verify: the tree of each path equals `git show v0.16.0-or-later master:<old path>`; no other path exists in any commit; no bare `#n` is left in messages.
- [ ] Check every message and added line of the history against the local names list. Expected: no match outside `vendor/`.
- [ ] Fetch it into this repository as `master` and push. This is the only direct push.

### Task 2: The names check

**Files:** Create `scripts/check_names.py`, `scripts/tests/test_check_names.py`, `.githooks/{pre-commit,commit-msg,pre-push}`, `scripts/check-commits.sh`

**Interfaces — produces:**
- `check_names.py staged | message FILE | range BASE..HEAD | text FILE|- | ref NAME`, option `--optional`.
- Exit 0: clean (or, with `--optional`, no list: prints `not checked: no list`). Exit 1: found, prints `<where>:<line>: names a third-party product`, never the name. Exit 2: no list, prints how to set it.
- List: `$FAUSTE_FORBIDDEN_NAMES`, else `~/.config/fauste/forbidden-names.txt`. One per line, whole words, case-insensitive; `=` case-sensitive; `#` comment. `vendor/`, `LICENSE` and `Cargo.lock` are skipped.

- [ ] Write the failing tests, on a temporary repository and an invented name (`Zorblax`): `finds_a_name_in_any_case`, `an_equals_line_is_case_sensitive`, `whole_words_only`, `never_prints_the_name`, `staged_reports_file_and_line`, `a_name_removed_by_a_later_commit_is_still_reported`, `a_name_in_a_path_is_reported`, `a_name_in_a_message_is_reported`, `a_name_in_a_branch_is_reported`, `no_list_fails_and_says_how`, `optional_without_a_list_passes_and_says_so`, `vendor_is_skipped`.
- [ ] Run `python3 -m unittest discover -s scripts/tests`: they fail. Implement. They pass.
- [ ] Hooks: `pre-commit` runs `staged` and `ref`; `commit-msg` runs `message` and the Conventional Commits check of Fauste Player; `pre-push` runs `range` over what the remote lacks and `ref`.
- [ ] Enable `core.hooksPath` before the first commit of this branch; commit.

### Task 3: The workspace

**Files:** Create `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `.gitignore`; modify the three crates' `Cargo.toml` and names.

**Interfaces — produces:** crates `fc-backends`, `fc-dsp`, `fc-decode`, version `0.0.0` until the release; features `pulseaudio` (default), `pipewire`, `jack`, `asio` of `fc-backends`, as before.

- [ ] Rename `fp_backends`, `fp_dsp`, `fp_decode` and the thread names. Make `opus-decoder` a path dependency; keep `[patch.crates-io]` for `symphonia-format-mkv`. Start from Fauste Player's `Cargo.lock` so that versions do not move.
- [ ] Point references to specs and documents of Fauste Player to that project explicitly.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`: green, with the same number of tests as in Fauste Player for the three crates.
- [ ] Commit.

### Task 4: The consumer check

**Files:** Create `scripts/check-consumer.sh`

- [ ] The script writes an application in a temporary folder that depends by git (`file://` this repository, `rev` HEAD) on the three crates and calls one function of each; it builds it twice, without and with the Matroska patch line, and checks with `cargo metadata` that `opus-decoder` comes from this repository in both and `symphonia-format-mkv` in the second.
- [ ] Run it: both builds pass. Commit.

### Task 5: CI, releases and repository files

**Files:** Create `.github/**` (`ci.yml`, `commits.yml`, `release-please.yml`, `actions/apt-install`, `dependabot.yml`, templates), `.claude/**`, `release-please-config.json`, `.release-please-manifest.json`, `scripts/check-release-bump.sh`

- [ ] `ci.yml` jobs: `test (<os>)`, `deny`, `consumer`, `android` (clippy of the libraries for `arm64-v8a`), `release-config`. `commits.yml` jobs: `title`, `commits`, `names`.
- [ ] `names` receives title, body and branch through environment variables, never interpolated into the script, and uses `--optional` when the secret is absent.
- [ ] release-please starts after the imported history (`bootstrap-sha`).
- [ ] Commit.

### Task 6: Documents

**Files:** Create `README.md`, `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `LICENSE`, `NOTICE`, `docs/technical/{README,backends,decoding,dsp,testing,release-process}.md`; the spec and this plan.

- [ ] README with the sections of spec §8, the patch line of C7 and **The Fauste family**.
- [ ] `docs/technical` pages from Fauste Player's, corrected where they describe its engine.
- [ ] Commit, push the branch, open the pull request.

### Task 7: Merge and release

- [ ] CI green on every job; a fresh review of the branch; fix what matters; merge.
- [ ] Add the required checks to the `protect-master` ruleset: `test` on the three systems, `deny`, `commits`, `title`, `names`, `consumer`.
- [ ] Turn on code scanning. Merge the release pull request once its checks are green. Verify the tag `v0.1.0`.
- [ ] Run `check-consumer.sh` against the published tag.
