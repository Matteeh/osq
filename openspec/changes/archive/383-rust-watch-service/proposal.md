---
title: osq watch runs the Rust loop under its own supervisor
depends_on: ["379", "381", "382"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
creates:
  - name: rust-watch
    group: rust
features:
  reads: [rust-loop, rust-storage, rust-harnesses, rust-init, cli-foundation, spec-lint-and-approve]
---
## Goal

The Rust loop can run passes, wake, reap and adopt, but nothing starts it:
Rust has no `watch` command. This change adds the `osq-feature-watch`
crate, its own capability `rust-watch`, and registers it in the CLI. ADR
032 section 6 carries ADR 012's watch service over:

- `osq watch` runs the loop in the foreground until a new build;
- `osq watch --background` starts a detached supervisor, which starts the
  loop, restarts it after a crash with a doubling backoff, and at once
  when the loop exits 75 for a new build;
- `osq watch --stop` stops the supervisor and the loop and never a task;
  the next loop adopts what still runs.

The records under `~/.osq/watch/<hash>/` keep TypeScript's file names and
fields, so Rust status, Rust sync and TypeScript's own `osq watch` and
`osq status` read them as they are, and a TypeScript watcher and a Rust
loop refuse to run side by side on one project.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy and every Rust
test. It proves the four new `[watch]` keys, the records against
rust-storage's reader, the log and its cap, the pass lines, the build key,
the restart table, the command's arguments and refusals, a loop that
stops with code 75 when its program file changes, a supervisor that
restarts a fake loop at once on exit 75 and with a backoff after a crash,
a service start with a fake supervisor, a stop that ends a supervisor's
stand-in while a task's stand-in lives on, and the registry. The watcher
also runs cargo-mutants on the touched lines. `pnpm verify`, the check,
proves ADR 032's check list.

## Non-goals

- Retiring the TypeScript watcher; the switch is its own item.
- The server.
- TypeScript's `--once`, `--dev`, `--allow-stale`, `--verbose` and
  `--quiet`, its worktree recreation when the watcher starts, and
  autopilot.
- Printing lines in the terminal while a foreground `osq watch` runs: a
  Rust feature's text prints when its command returns (368's non-goal), so
  the loop's lines go to `watch.log`.
- Finishing a task whose run had taken its lock but not started pi when
  the loop stopped or restarted. 382 adopts a task only once its output
  file exists; before that the next loop reaps the lock as `crashed`, as
  it does today after a crash.
- Starting at login, and systemd or launchd units (ADR 012).

## Surface

- Added: `osq-rs watch` (command), the loop in the foreground.
- Added: `osq-rs watch --background` (flag), starts the service.
- Added: `osq-rs watch --stop` (flag), stops the service.
- Added: `watch.restartDelaySeconds`, `watch.restartMaxDelaySeconds`,
  `watch.stopWaitSeconds` and `watch.logMaxBytes` (osq.toml keys), with
  ADR 012's names and TypeScript's defaults.

## Decisions

- ADR 022: watch is its own feature crate on the config, storage, harnesses and loop kernels. It calls no other feature: the app hands it the registry, and the loop kernel calls the features.
- ADR 023: the records, the log, the pass lines, the build key and the restart rule are small named functions, pure where they can be; the loop, the supervisor, the start and the stop are thin orchestrators, each in its own file.
- ADR 024: every public item ends its doc with `Implements: rust-watch/<requirement>`, and each test names `Covers: rust-watch/<scenario>`.
- ADR 025: `service.json`, `watcher.json` and `watch.log` keep TypeScript's names, fields and folder, so both versions read them.
- ADR 026: no OpenSpec parsing changes.
- ADR 027: no scheduling change; the loop's pass decides what runs.
- ADR 028: `WatchFeature` lists one command as data. `--worker` and `--supervisor` are accepted but listed nowhere, since only the service passes them.
- ADR 029: the four service keys join the `[watch]` table with TypeScript's defaults; `buildSettleSeconds` is not ported and is an unknown key.
- ADR 030: watch appends no event and reacts to none; `run_cli` runs it like every command, and the loop it starts delivers events each pass.
- ADR 031: the feature only starts `Loop::run`; it adds nothing to a pass.
- ADR 032: section 6 is built as written. The loop stops for a new build between passes with code 75, and stopping the loop stops no task.

## Assumptions

- A stop or a new build ends the loop's process while its lanes may be mid-task. A started pi is adopted by the next loop and its verify runs again (382); a run that had not started pi yet is reaped as `crashed` and needs a retry. TypeScript's stop waited for the running task instead.
- `osq watch --stop` stops the supervisor by removing its record, which the supervisor checks every 100 milliseconds; only when it has not ended after `stopWaitSeconds` does stop signal its process group. Rust osq handles no signal itself, since that needs `unsafe` or a new dependency.
- The supervisor is detached by a new process group, not a new session, as 382 detaches pi; the standard library has no `setsid` without `unsafe`.
- A foreground `osq watch` prints nothing until it ends; follow `watch.log`, whose path `osq status` prints.
- The loop exits 75 as soon as the program file's size or modified time differs, in a terminal too. A half-written binary then fails to start and the supervisor retries after its backoff.
- The log is capped whenever a line is appended, not only before the loop starts as in TypeScript, and keeps one older copy, `watch.log.1`.
- The watcher record's `version` is the crate's version, `0.0.0` today, and its `commit` is the text `rust`, so status says `osq v0.0.0 (rust)`.
- The four service keys take whole seconds; TypeScript also accepts fractions.
- A loop under the supervisor also stops when no live service record is left, so a loop whose supervisor was killed does not run on unsupervised.

## Contract

### Requirement: Watch service

See `specs/rust-watch/spec.md`, `specs/rust-config/spec.md`,
`specs/rust-cli/spec.md` and `specs/rust-core/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-watch/spec.md`: new capability; ADDED "Code ownership", "Watch records", "Watch log", "Pass lines", "Build key", "Restart rule", "Watch command", "Watch loop", "Watch supervisor", "Background start" and "Background stop".
- `specs/rust-config/spec.md`: MODIFIED "Watch settings"; four service keys.
- `specs/rust-cli/spec.md`: MODIFIED "Feature registry" and "CLI reference table"; `watch` is registered after `init`.
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions"; ADR 032 names the watch feature's tests.
- Shared files: `crates/features/watch/src/lib.rs` (tasks 2 and 3), `crates/features/watch/src/supervise.rs` (tasks 3 and 4), and `crates/features/watch/src/start.rs` and `crates/features/watch/src/stop.rs` (tasks 3 and 5), and `crates/features/watch/tests/watch_feature.rs` (tasks 3 and 5, where task 5 drops task 3's `--stop` probe row). Task 3 writes the last three as one-function files that fail with `not built yet`; the later task writes the function's body.
