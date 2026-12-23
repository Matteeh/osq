---
title: Rust run formats a task's files with the tool that owns them
depends_on: ["404"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-harnesses, rust-specs, watcher-and-harness]
---
## Goal

TypeScript's `gates.formatCommand` formats a task's changed scoped files
before its verify, with one command for every file. Rust has no format
step, and `osq.toml` lists the setting as unread. One formatter for every
file also hurts: biome once rewrote copied Rust goldens and broke 305's
byte-exact tests.

This change gives each language its own format command:

- rust-core gains `Language` and `language_of`, the first piece of a Rust
  languages adapter (ADR 017), with TypeScript's presets.
- rust-config reads a `[format]` table, one command per language id.
- The run feature formats a task's changed scoped files after the scope
  audit and before verify, each language's files with that language's
  command only. A file no configured language owns is left alone.
- osq's own `osq.toml` sets biome for TypeScript and rustfmt for Rust.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove each scenario: the core tests call `language_of` on the
tables' paths, the config tests parse the tables' texts, the init test
reads the template, and the run tests run a task in a scratch git
repository with a fake pi and a fake formatter that appends a line to each
file it gets. Task 3's own verify runs `tests/osq-own-toml.test.ts`.

## Non-goals

- Formatting files outside the task's scope, or files the task deleted.
- Changing TypeScript's format step. TypeScript keeps `gates.formatCommand`.
- A format failure deciding the task. The verify that follows decides it.
- Moving other Rust code onto `language_of`, such as the dependency gate's
  manifest names.

## Surface

- Added: `[format]` table in `osq.toml`, with the keys `typescript`, `rust`, `python` and `go`, each a command holding `{files}` (config keys).
- Added: Rust `run` writes `format_ran` events to `.run/events/<task>.jsonl`, in TypeScript's shape.
- Added: Rust `run` writes the process record `.run/running/<task>.format.process.json` while a formatter runs.
- Changed: osq's own `osq.toml` gains `[format]`, and its unread list drops `gates.formatCommand`.

## Decisions

- ADR 017: a path's language comes from its nearest manifest. `language_of` in rust-core holds the presets and the rule, and the run feature only finds the manifests on disk and runs commands.
- ADR 022: core stays pure. `language_of` reads no file, the caller passes the manifests it found.
- ADR 023: the format step is its own module, `feature/format.rs`, called from `finish`.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: `format_ran` keeps the event shape TypeScript writes and core already parses.
- ADR 026: no OpenSpec CLI runs.
- ADR 027: unchanged. The format step runs inside a task that the scheduler already started.
- ADR 028: no command or feature is added; the step is part of `run`'s existing task finish.
- ADR 029: `[format]` is read in the config kernel, strict about unknown keys.
- ADR 030: no reaction is added, so nothing new is delivered.
- ADR 031: unchanged. The format step neither holds nor starts any lane.
- ADR 032: each formatter runs as the task's verify runs, in its own process group with a process record, killed at the verify timeout.
- ADR 033: unchanged. Autopilot's changes are formatted as any task is.

## Assumptions

- The brief says `cargo fmt` for Rust. `cargo fmt` formats whole packages and cannot be limited to a list of files, so osq's `osq.toml` sets `rustfmt --edition 2024 {files}` instead. It reads the same rustfmt settings and gives the same result on each file.
- A manifest or lock file belongs to its language for `language_of`, but only files with one of the language's extensions are formatted, so `Cargo.toml` never goes to rustfmt.
- A formatter that fails, times out or cannot start leaves the task to its verify, as TypeScript's format step does.
- 404 landed on 2026-12-23 (879c0de5). rust-config "Config file" and "Own repository config" and rust-init "Init config file" here were compared with main after it: they hold main's text, and differ only by this change's own additions.

## Contract

The deltas below hold the contract:

- rust-core: `Language` and `language_of`.
- rust-config: the `[format]` table, the `format` key, and osq's own `[format]`.
- rust-init: the template notes the format commands.
- rust-run: the format step.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Languages" and "Language of a path".
- `specs/rust-config/spec.md`: ADDED "Format settings"; MODIFIED "Config file" (the `format` key, on 404's text) and "Own repository config" (`[format]`, and a new row in "A changed setting is caught"), their scenarios kept.
- `specs/rust-init/spec.md`: MODIFIED "Init config file", on 404's text, its scenarios kept and "Config template notes the format commands" added.
- `specs/rust-run/spec.md`: ADDED "Format step".

No file is shared between tasks.
