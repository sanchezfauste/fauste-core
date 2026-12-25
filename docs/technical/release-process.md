# Release process

All the crates share one version, in `Cargo.toml`. A release is a tag
`vX.Y.Z`, its notes and the changelog. There are no binaries and nothing is
published to a package registry.

1. Every push to `master` makes release-please open or update a release pull
   request, with the version and `CHANGELOG.md` taken from the commits.
   `CHANGELOG.md`, the versions and `.release-please-manifest.json` are never
   edited by hand.
2. That pull request is opened with the default token, which starts no
   checks: close it and open it again to run them. A `RELEASE_PLEASE_TOKEN`
   secret avoids it.
3. Merge it when the checks are green. The tag and the release are created.
4. Check the published release:
   `scripts/check-consumer.sh https://github.com/sanchezfauste/fauste-core.git vX.Y.Z`.

## Versions

The version in the README follows the release too: release-please writes it
between its two marks.

SemVer. Before 1.0 a breaking change of the public API bumps the minor
version, and a feature too; a fix bumps the patch version. A breaking change
is marked with `!` in the commit.

## How an application updates

An application names a tag, so nothing changes until it asks for it. To
update, change the tag in **every** line that names this repository, the patch
line included, run `cargo update -p fc-decode`, and run its whole suite.

A bug fixed here reaches an application in two pull requests: one here with
its release, one in the application with the new tag.

## Names check

The `names` job reads the list of third-party product names from the
`FORBIDDEN_NAMES` secret, with the content of the local file (see
[CONTRIBUTING.md](../../CONTRIBUTING.md#product-names)). Pull requests from
forks do not get secrets, and those from Dependabot read the Dependabot
secrets: without a list the job says "not checked", and the maintainer runs
`scripts/check_names.py range origin/master..<branch>` before merging.
