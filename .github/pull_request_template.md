## What and why

<!-- One paragraph: the change and the reason. Link the spec and plan. Name the applications that use it and those that could. -->

## How it was verified

<!-- Tests added (watched failing first), manual checks, platforms. -->

## Checklist

- [ ] Conventional Commit title; commits explain *why*; a breaking change has `!`
- [ ] `cargo fmt`, `cargo clippy -D warnings` and `cargo test --workspace` green locally
- [ ] New behaviour has tests that failed before the change
- [ ] Docs match the change: README, `docs/technical/`, spec/plan, `CLAUDE.md`, `VENDORED.md`
- [ ] New code is used by two or more applications, or by one and others could reuse it as it is
- [ ] No third-party product names anywhere, except those that `CLAUDE.md` rule 2 allows
- [ ] CI green on Linux, Windows and macOS
