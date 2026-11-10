---
title: A running task outlives a Rust loop restart, and the next loop adopts it and finishes it from files
depends_on: ["380", "381"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-storage, rust-init, rust-vcs, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 032 section 3 says a task outlives a loop restart. Today it does not.
pi's stdout is a pipe into the osq process, so when the loop dies pi dies on
its next write, the reaper (381) records the task `crashed`, and the work is
thrown away. A restart for a new build would cost every running task.

This change lets the next loop adopt the task:

- pi's output and exit code go to files in the change's `.run/output/`, so
  pi keeps running when osq stops. The run feature reads its events from
  those files, on a poll from config, whether it started pi or found it.
- A `run` of a task whose lock's osq is gone, and whose output files exist,
  takes the lock over and finishes the task: it follows a pi that is still
  running, or reads what an ended pi left, then audits, verifies and
  records done exactly as the first run would have.
- The loop's reaper leaves such a lock alone, and the pass starts a lane
  for it, so adoption needs no human.
- A verify is not adopted. Each verify is recorded while it runs, the
  reaper stops the old verify group when its run is gone, and the adopting
  run starts verify again.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, rustdoc and every Rust test, including the
new detached process, process follow, recorded verify, pi output, lock
adoption, pass adoption, run output and run adoption tests, then
cargo-mutants on the changed lines. The `check` runs `pnpm verify` at
archive and land, which holds `tests/rust-adrs.test.ts` for ADR 032's new
checks.

## Non-goals

- The watch service (rust-watch-service) and retiring the TypeScript watcher.
- Adopting a running verify; it is stopped and run again.
- A pidfd; the poll is enough, and ADR 032 is amended to say so.
- Adopting a task whose osq died before pi started; it is reaped as `crashed`, as 381 does.
- Removing duplicates when osq dies in the few milliseconds while it appends pi's events; the adopting run then appends them again.
- Any change to TypeScript, to the change lock or to the schedule rule.

## Surface

- Added: config key `timeouts.outputPollMs`, 200 by default.
- Added: files `.run/output/<task>.jsonl`, `.stderr`, `.exit` and `.before.json` while a started task has not ended, and `.run/output/.gitignore`.
- Added: file `.run/running/<task>.verify.process.json` while a verify runs.
- Changed: `osq run <id> <task>` adopts a task whose lock's process is gone and whose output files exist, instead of failing as already running.
- Added: run failure `task <task> of <folder> cannot be adopted: .run/output/<task>.before.json does not read`.
- Changed: ADR 032 section 3 names the poll instead of a pidfd and says a verify is run again, not adopted.

## Decisions

- ADR 032: section 3 is carried out and amended by task 10. The task's harness writes to files, the adopting run polls the record and the files on `outputPollMs`, and a verify is rerun; the pidfd wording goes. Section 5's reaping leaves an adoptable lock alone.
- ADR 031: the loop gains no step. Reaping stays housekeeping, the schedule only starts a lane for an adoptable task, and finishing the task is the run feature's command.
- ADR 030: no event type is added; an adopted task appends the same events a first run appends, and `started` once.
- ADR 029: `outputPollMs` is a typed key in `[timeouts]` with a typed error.
- ADR 025: the new files are under `.run/output/`, ignored by its own `.gitignore` as `.run/logs/` is, and `.run/running/`, which git already ignores. Locks, markers and event lines keep their shape.
- ADR 022: no new crate dependency between kernels or features; the run feature gains `serde_json` for the snapshot file.
- ADR 023: the follow rule, the exit file reading and the adoptable check are small pure functions; the runner and the run feature hold the IO.
- ADR 024: every public item ends with `Implements: <capability>/<requirement>` and every test names `Covers:`.
- ADR 026: no OpenSpec change.
- ADR 027: the schedule rule is unchanged; the pass only lets an adoptable task's lane start.
- ADR 028: `RunFeature` keeps its `Feature` shape.
- ADR 007: pi still gets only its declared environment; the wrapping shell adds no variable.

## Assumptions

- The brief says a pi that ended while no osq watched "is finished from its files as a crash". This plan judges it by its exit file instead: exit code 0 with a result goes on to verify and done, and only a pi with no exit file, so one a signal ended, is `crashed`. A pi that finished during a restart is then not thrown away.
- The brief says the reaper leaves a lock "whose process record is alive". This plan leaves every lock whose osq is gone and whose `.run/output/<task>.jsonl` exists, so a pi that already ended and a run that died during verify are adopted too. A lock past `staleLockSeconds` is still reaped as `timeout`.
- pi runs under a small `/bin/sh` wrapper that writes its exit code. A pi that a signal ends leaves no exit file and counts as exit code 1, or 124 after a timeout, as a signalled pi counts today.
- pi's raw stream sits in `.run/output/` while the task runs. It can hold model text and file contents, as the events do; git ignores it and the run removes it when it ends.
- An adopting run writes a new lock, so `staleLockSeconds` counts from the adoption, while the task timeout and the stall still count from pi's start and its last output.
- 200 milliseconds is a fine default poll: it adds at most that delay to each event and costs one file size check per poll.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: MODIFIED "Timeouts and concurrency" (the `outputPollMs` row, its sentence and scenario values).
- `specs/rust-harnesses/spec.md`: ADDED "Process follow", "Detached process", "Recorded verify" and "Pi output files".
- `specs/rust-runners/spec.md`: ADDED "Output and adoption settings".
- `specs/rust-loop/spec.md`: MODIFIED "Lock reaping" (locks left for adoption, `adoptable`), "Stray groups" (verify records), "Loop pass" (a lane for an adoptable task), "Lanes" (the lane's first task) and "Wake source" (`.run/output/` does not wake).
- `specs/rust-run/spec.md`: MODIFIED "Run lock" (the takeover); ADDED "Task output files", "Recorded verifies" and "Task adoption".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 032's sentence and row).

Shared files: `crates/kernel/harnesses/src/lib.rs` (task 2 exports the process items, task 3 exports `run_verify_recorded`), `crates/features/run/src/feature/start.rs` (task 4 adds the two fields, task 8 sets the output and splits the start) and `crates/features/run/src/feature/run.rs` (task 8 splits the run at pi's exit, task 9 adds the adopted path).
