# Security policy

## Reporting a vulnerability

Please report vulnerabilities **privately** through GitHub's
[*Report a vulnerability*](https://github.com/sanchezfauste/fauste-core/security/advisories/new)
form, not in a public issue. Include the version, the platform, and the
steps or file that trigger the problem. We aim to acknowledge reports within
a week.

Only the latest release is supported with fixes.

## Threat model

- Audio files are untrusted input. A malformed file gives an error, never a
  crash.
- The libraries open files only for reading, write none, and make no network
  connections other than to an audio server when the system uses one.
- The crates have no `unsafe` code. Dependencies are checked by `cargo deny`
  (advisories, licences, sources) in CI.
