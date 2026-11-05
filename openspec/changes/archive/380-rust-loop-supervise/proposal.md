---
title: Rust osq runs each task in its own process group, records it, and stops a stalled task's whole group
depends_on: ["373", "375", "379"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-storage, rust-init, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 032 section 3 says a lane supervises the processes it starts: each
runs in its own process group, every kill reaches the whole group, every
run has a hard cap, a task whose output stops growing is killed as
stalled, and each process is recorded with its pid and start time so a
reused pid is never mistaken for it. Today the harness runner signals only
pi's own pid, a child pi starts can outlive it, no stall is detected, and
the running lock holds osq's pid, not pi's.

This change does the supervision part of the queue item. The runner starts
every program in its own group and signals the group; when the program
exits its group is killed. A new `timeouts.taskStallSeconds`, 900 by
default, stops a harness that writes no output that long, and the run
feature records that death as `timeout` with a marker naming the stall.
The runner writes `.run/running/<task>.process.json` with pi's pid, group
and start ticks while it runs, and `process_record_alive` tells a live
record from a pid the system reused, for rust-loop-reap and adoption to
use.

Adopting a running task after a loop restart is split out to the queue
item rust-task-adoption, by the human's choice on 2026-11-04: pi's output
is piped into osq today, so it cannot outlive the loop until it goes to a
file.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, rustdoc and every Rust test, including the
new process group, stall, record and run stall tests, then cargo-mutants on
the changed lines. The `check` runs `pnpm verify` at archive and land, which
holds `tests/rust-adrs.test.ts` for ADR 032's new checks.

## Non-goals

- Adopting a task or verify after a loop restart, and writing pi's output to a file (rust-task-adoption).
- Process records for verify runs; the verify runner already kills its group on a timeout.
- Reaping stale locks and stray groups from records (rust-loop-reap).
- A new dead reason for a stall; it dies as `timeout`, which TypeScript readers know.
- cgroups or containers.

## Surface

- Added: `osq.toml` `[timeouts]` key `taskStallSeconds`, 900 by default.
- Added: `.run/running/<task>.process.json`, pi's process record while a task runs.
- Changed: a stalled task's dead marker text, `Task stalled: no output for <n> seconds; osq stopped its process group.`, with reason `timeout`.

## Decisions

- ADR 032: one process group per program; every signal goes to the group, and the group is killed when the program exits. A stall and the task timeout are the hard caps, with `TERM` then `KILL` after the configured grace. The record holds pid and start time so a reused pid counts as gone.
- ADR 031: the loop gains no step; supervision lives in the process runner on the lane's thread, under the run feature's command.
- ADR 029: `taskStallSeconds` is a typed key in `[timeouts]` with a typed error; the grace stays `harnessKillGracePeriodMs`.
- ADR 025: the new record is a JSON file under `.run/running/`, which git already ignores; `.pid` locks keep their shape, and readers that list `*.pid` skip it.
- ADR 022: the harnesses kernel gains a dependency on the storage kernel for `write_durable`, kernel to kernel.
- ADR 023: the stall rule, the record text and the liveness check are small pure functions; the runner holds the IO.
- ADR 024: every public item ends with `Implements: <capability>/<requirement>` and every test names `Covers:`.
- ADR 026: no OpenSpec change.
- ADR 027: no scheduling change.
- ADR 028: the run feature keeps its `Feature` shape; only its start and death texts change.
- ADR 030: no event type changes; a stall is a `task_dead` with reason `timeout`.

## Assumptions

- 900 seconds without one stdout line means pi is stuck; pi streams JSON events while it thinks and calls tools, so a healthy task writes far more often.
- Killing a program's group when it exits breaks nothing: no harness or verify relies on a background child outliving its run.
- `/proc/<pid>/stat` field 22 is the start time on Linux; elsewhere the record holds `null` and liveness falls back to the pid alone.
- `.run/running/` holds only `<task>.pid` files today, and every reader, TypeScript's included, skips names that do not end in `.pid`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: MODIFIED "Timeouts and concurrency" (the `taskStallSeconds` row, its sentence and scenario values).
- `specs/rust-harnesses/spec.md`: ADDED "Process groups", "Process stall", "Process records", "Process record liveness" and "Pi stall"; MODIFIED "Process runner" (groups and `stalled`).
- `specs/rust-runners/spec.md`: ADDED "Supervision settings".
- `specs/rust-run/spec.md`: ADDED "Stalled task".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 032's sentence and row), written over 379's text.

Shared files: `crates/kernel/harnesses/src/pi/harness.rs` (task 3 adds `stalled: false`, task 4 runs pi watched) and `crates/features/run/src/feature/start.rs` (task 3 passes stall and record, task 5 carries `stalled` to the death).
