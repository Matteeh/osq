---
title: Rust features print progress and notes on stderr
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-loop, rust-vcs, version-control]
---
## Goal

A Rust feature returns one text for stdout, so lines TypeScript prints on
stderr were dropped: the sync's progress line and `osq message`'s
`Branch: osq/<folder>`. A feature can now return stderr lines, on its
output or on its error, and the CLI prints them. Scripts that read stdout
keep working, and humans see progress again.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints, every Rust test and the mutation check on the lines this change
touches. It proves the new stderr lines and that every existing golden of
stdout still passes.

## Non-goals

- Streaming lines while a long command runs; lines print when the command returns.
- Logging levels.
- `osq land`'s own progress lines, such as the sync line during a land and `Running after-land command:`; a later item can use the same stderr lines.
- TypeScript, which already prints both lines.

## Surface

- Changed: Rust `osq sync` prints `<default branch> has <n> new commit(s); merging into osq/<folder>` and its verify suffix on stderr, as TypeScript does.
- Changed: Rust `osq message` prints `Branch: osq/<folder>` on stderr, as TypeScript does.

## Decisions

- ADR 022: the sync kernel reports through a callback its caller passes; the land feature collects the lines, and no feature calls another.
- ADR 023: the progress line and its suffix are small named functions in the sync kernel's text module.
- ADR 024: each new public function carries `Implements:` tags, and each test names its scenario.
- ADR 025: no file or event format changes; stdout stays byte for byte.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: `Output` and `FeatureError` stay `#[non_exhaustive]` and gain builders, so no feature crate that sets no stderr lines changes.
- ADR 029: no config changes.
- ADR 030: delivery is unchanged; stderr lines print before delivery warnings.
- ADR 031: no loop changes.
- ADR 032: the callback runs synchronously on the caller's thread.

## Assumptions

- Only a `Failed` error carries stderr lines; usage and unknown-command errors never follow progress.
- The progress line comes after the Rust sync's own requirements check and task pick, where TypeScript's `prepareSync` prints it, so a sync that stops at its checks prints no progress, as in TypeScript.

## Contract

The deltas below hold the contract: stderr lines on `Output` and
`FeatureError` in rust-core, their printing in rust-cli, the progress line
in rust-sync, and the sync and message lines in rust-land.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Stderr lines".
- `specs/rust-cli/spec.md`: ADDED "Stderr lines on the command line".
- `specs/rust-sync/spec.md`: ADDED "Sync progress line".
- `specs/rust-land/spec.md`: ADDED "Sync and message stderr lines".

No two tasks share a file.
