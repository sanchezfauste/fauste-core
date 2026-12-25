# Testing

```sh
cargo test --workspace                          # no audio device needed
cargo test -p <crate> --test it <file>::<name>  # focused run
python3 -m unittest discover -s scripts/tests   # the scripts
scripts/check-consumer.sh                       # an application that uses the crates by git
scripts/check-release-bump.sh                   # a release keeps Cargo.lock consistent (needs node)
```

- **One integration binary per crate.** A new test file goes into
  `crates/<crate>/tests/it/` with a `mod` line in `tests/it/main.rs`. Only a
  test that installs process-wide state gets its own file in `tests/`.
- **Backends.** `tests/it/conformance.rs` runs the same checks against every
  backend. Null and Offline run in CI. On a computer with real devices, run
  `cargo test -p fc-backends --test it conformance:: -- --ignored`, with the
  features you built, before a release that touches a backend.
- **Time.** Tests use the Offline backend, whose devices are rendered on
  demand. Never sleep to wait for audio.
- **Decoding.** Files are generated or encoded inside the tests. No recorded
  music is stored here.
- **Speed.** Ignored tests measure decoding speed; run them with `--release`.
- **Applications.** `scripts/check-consumer.sh` builds and runs a small
  application that takes the crates from this repository by git, and checks
  that it gets the patched libraries. It also builds the example of
  [Using Fauste Core](using.md).

CI runs the tests on Linux, Windows and macOS, and clippy for Android
(`arm64-v8a`), whose code the desktop systems never compile.

## Disk space

Cargo never deletes what it built before, and `target/` grows by gigabytes a
day. `scripts/prune_target.py` deletes the executables and incremental caches
that no build has written for an hour, and all that belongs to crates that no
build has used for two days. It touches nothing else, and what is missing is
built again when it is needed. `--minutes` and `--days` change the times.

With the git hooks on, `pre-push` runs it when `target/` is over 10 GB.
