---
title: The Rust loop sleeps until a file event, the poll or its next deadline
depends_on: ["373", "375"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-storage, rust-init, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 032 section 4 says the Rust loop sleeps between passes and wakes on a
`notify` file event under `openspec/` or a running change's worktree
`.run/`, on a poll from config for what events miss, and exactly at the
next deadline it knows, such as a pause's end. A wake signal carries no
data, and wakes during a pass coalesce into one more pass. Since change 375
the loop runs one pass when called and nothing repeats it. This change adds
the wait: a `[watch] pollSeconds` setting, 30 seconds by default; a `Wake`
source over `notify` whose watched `.run` folders follow the running
changes; the pure `wake_after` rule; and `Loop::run`, which repeats pass and
wait until its caller says stop. The watch service that calls it is a later
item.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, rustdoc and every Rust test, including the
new config, wake, run and direct-dependents tests and the notify corpus
test, then cargo-mutants on the changed lines. The `check` runs `pnpm
verify` at archive and land, which holds `tests/rust-adrs.test.ts` for ADR
032's new checks.

## Non-goals

- Making an empty pass cheaper than it is; measure first.
- The watch service and an `osq watch` command (rust-watch-service).
- Deadlines other than a pause's end, such as a retry's backoff or a hard cap; each item that adds one reports it through `deadline_ms`.
- Watching the default branch's ref; the poll catches main moving.
- Waking on a running task's output, which belongs to stall detection (rust-loop-supervise).

## Surface

- Added: `osq.toml` `[watch]` table with `pollSeconds`, 30 by default.

## Decisions

- ADR 032: the loop sleeps until a file event, the poll or the next deadline; a signal carries no data and signals during a pass coalesce into one more pass. `notify` is a workspace dependency only the loop kernel uses, and a corpus test proves it.
- ADR 031: waiting stays the fifth step and outside `Loop::pass`; `Loop::run` only repeats pass and wait, and adds no behaviour to the pass.
- ADR 029: the poll interval is a typed key the config kernel reads, with a typed error naming a bad value.
- ADR 022: the loop kernel still depends on no feature crate; the linter reads the workspace without a TOML dependency.
- ADR 023: the event filter and `wake_after` are pure leaves; `Wake` and `Loop::run` hold the IO.
- ADR 024: every public item ends with `Implements: <capability>/<requirement>` and every test names `Covers:`.
- ADR 025: nothing on disk changes shape; `osq.toml` gains one optional table.
- ADR 026: no OpenSpec change.
- ADR 027: no scheduling change; the pass's starts decide which `.run` folders are watched.
- ADR 028: no feature changes; the loop still runs features through `run_command` only.
- ADR 030: delivery is unchanged; its own lock and cursor writes are filtered out so they never wake the loop.

## Assumptions

- `notify` 8.2.1, the latest stable release, builds on the workspace's Rust 1.89 (it needs 1.85); on Linux it pulls `inotify`, `mio` and `walkdir` and no async runtime.
- The `[watch]` table name is ADR 012's, so the Rust watch service adds `restartDelaySeconds` and its other keys to it later.
- Each pass writes `.run/delivery.lock` and may write `.run/delivered/<feature>`; filtering those two keeps a pass from waking the next one forever. Any other write a pass makes, such as a `conflict_found` line, happens once, so it wakes one extra pass at most.
- Tests may wait on real `notify` events for up to 10 seconds; inotify delivers within milliseconds on Linux and in CI.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: ADDED "Watch settings"; MODIFIED "Config file" (the `watch` key and field).
- `specs/rust-loop/spec.md`: ADDED "Pass wake inputs", "Wake timing", "Wake source", "Loop run" and "Notify in the loop only".
- `specs/rust-linter/spec.md`: ADDED "Direct dependents".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 032's sentence and row).

`crates/kernel/loop/src/lib.rs` is shared: task 2 writes it first and task 3 extends it.
