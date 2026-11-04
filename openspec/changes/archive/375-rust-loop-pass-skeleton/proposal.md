---
title: The Rust loop runs one pass of housekeeping, holds, schedule and delivery, with one lane thread per running change
depends_on: []
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-storage, rust-vcs, rust-config, rust-run, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 031 says a loop pass is housekeeping, read holds, schedule, deliver and
wait, and the loop holds no feature's behaviour. ADR 032 gives each running
change one lane thread that reports only finished or failed. The loop kernel
has the parts, `active_schedule`, `take_change_lock` and `run_command`, but
no pass. This change builds the pass and the lanes, so later items add
waking, supervision and reaping into fixed places.

A pass reads changes from every tree, the checkout and the osq worktrees, so
a change approved into its worktree is seen. Housekeeping trial-merges each
running change with the default branch and the running changes ahead of it,
and records a found conflict once as a `conflict_found` event. A usage pause
holds starts while delivery goes on. Each start or running change with a
next task gets a lane that runs `run <id> <task>` through `run_command`,
once in `LaneMode::OneTask` or task after task in `LaneMode::UntilStopped`.
A lane that panics fails only its change, recorded as a `lane_failed`
event.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, rustdoc and every Rust test, including the
new core event tests and the loop kernel's pass, lane, conflict and
dependency tests, then cargo-mutants on the changed lines. The `check` runs
`pnpm verify` at archive and land, which holds `tests/rust-adrs.test.ts` for
ADR 031's and ADR 032's new checks.

## Non-goals

- Waking, the poll and timers (rust-loop-wake); the caller of `pass` waits.
- Adoption, stall detection, hard caps and kills (rust-loop-supervise); reaping (rust-loop-reap).
- An `osq watch` command and its lane-mode flag (rust-watch-service).
- Any reaction, such as retry reopening tasks on `conflict_found`; each is its own item.
- The provider-outage hold, which has no Rust record yet, and the new-build hold, which belongs to the watch service.
- Delivery across worktrees beyond what rust-loop "Delivered changes" already does.

## Surface

- Added: `conflict_found` event, with `against` and `paths`, written by the Rust loop to `change.jsonl`.
- Added: `lane_failed` event, with `message`, written by the Rust loop to `change.jsonl`.

## Decisions

- ADR 031: the pass runs housekeeping, holds, schedule and deliver in that order and nothing else; waiting is the caller's. Trial merges are housekeeping, the later change in land order yields, and the loop never waits on a change lock.
- ADR 032: one OS thread per running change, reporting only finished or failed over a channel; a panic fails only its lane. Lanes build their own features from a registry function, so nothing is shared between threads.
- ADR 022: the loop kernel depends on core and kernel crates only, and a test proves no feature crate is a dependency.
- ADR 023: reading, deciding and writing stay in small named functions; the next-task rule and the hold rule are pure.
- ADR 024: every public item ends with `Implements: rust-loop/<requirement>` or `rust-core/<requirement>`, and every test names `Covers:`.
- ADR 025: the two new events are JSON lines in today's envelope; nothing else on disk changes shape.
- ADR 026: no OpenSpec change.
- ADR 027: the schedule step uses `active_schedule`'s rules, over every tree.
- ADR 028: the pass runs features through `run_command` only and calls no feature directly.
- ADR 029: the pass reads `osq.toml` with `load_config` and adds no key.
- ADR 030: delivery is the existing delivery, run once per pass with the registry's features.

## Assumptions

- TypeScript readers pass over event types they do not know, as they have for Rust's `approved` since 325, so `conflict_found` and `lane_failed` break no TypeScript command.
- Land order is listing order, by change number.
- An autopilot stop holds only autopilot's own reactions, so it never holds a start; it is read into the holds for those later reactions.
- No feature takes the change lock yet, so the schedule step only probes it with `WhenBusy::Skip` and drops it before the lane starts; the lane's commands will take it themselves once run does.
- The lane mode is a parameter for now; `osq watch` gains the flag with rust-watch-service.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Event types" (two rows, one sentence and the new scenario "Loop event lines") and "Rust rebuild decisions" (ADR 031's and ADR 032's sentences and rows).
- `specs/rust-loop/spec.md`: ADDED "Pass changes", "Next task", "Pass holds", "Pass conflicts", "Lanes", "Loop pass" and "Loop dependencies".

`crates/kernel/loop/src/lib.rs` is shared: task 2 writes it first and task 3 extends it.
