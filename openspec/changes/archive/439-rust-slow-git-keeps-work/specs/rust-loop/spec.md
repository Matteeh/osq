## MODIFIED Requirements

### Requirement: Lanes
A lane SHALL be one OS thread per running change, named
`osq-lane-<folder>`, as ADR 032 section 1 says. It builds its own features
by calling the loop's `Registry`, a `fn() -> Vec<Box<dyn Feature>>`, on its
thread, and runs the change's commands through `run_command`, one at a
time. Each command is the invocation of `run` with the change's id and its
next task, at the loop's root; the first command's task is the one the
schedule gave the lane when it started it for an adoptable task (rust-loop
"Loop pass"), since a change's next task is none while a running lock
exists. `LaneMode::OneTask` SHALL run one command.
`LaneMode::UntilStopped` SHALL run again while, read again after each
command, the change's next task is some and differs from the task just
run, and `read_holds` with the current time does not hold starts.

A lane SHALL send exactly one `LaneReport` over the loop's channel, holding
the change's `folder`, its `errors` and an outcome. `errors` is one
`LaneError` for each of its `run` commands that gave an error, in order, with
the command's `task` and the error's display as `message`; the land, cut and
autopilot lanes give none. The outcome is `LaneOutcome::Finished` when its
commands returned, whatever their results, since what happened is in the
change's files, or `LaneOutcome::Failed` holding the panic's message, or
`lane panicked` when it holds no text, when its body panicked. A panic SHALL
fail only that lane.

#### Scenario: Lanes by mode
- **WHEN** a test runs a lane for an approved change with three tasks, with a registered `run` feature that writes `.run/done/<task>` and records each task it runs, in the row's mode
- **THEN** the tasks run are the row's, and the lane reports `Finished` for the change:

| Mode | Tasks run |
|---|---|
| `OneTask` | `1` |
| `UntilStopped` | `1`, `2`, `3` |

#### Scenario: Lane stops when a task does not finish
- **WHEN** a test runs a lane in `UntilStopped` for a change with three tasks, with a `run` feature that writes `.run/done/1` for task 1 and `.run/dead/2.md` for task 2
- **THEN** it runs tasks `1` and `2` only, and reports `Finished`

#### Scenario: Panicking lane
- **WHEN** a test runs two lanes, one for `001-a` whose `run` feature panics with `boom`, one for `002-b` whose `run` feature writes `.run/done/1`
- **THEN** `001-a`'s lane reports `Failed` with a message holding `boom`, `002-b`'s reports `Finished` with `.run/done/1` written, and the test's thread does not panic

#### Scenario: Failed adoption waits one poll
- **WHEN** a test runs passes at `N`, `N` plus 1, 20.999, 21 and 22 seconds, waiting for the lanes after each, on a root with `pollSeconds = 20` under `[watch]` and an approved `001-a` with one task whose lock is adoptable, with a `run` feature that fails with `git is slow` until the test removes `.run/slow` after the third pass, and marks the task done from then on
- **THEN** the first pass starts `001-a`; the second gives its lane as `Finished` with one error, task `1` and `run failed: git is slow`, starts nothing and names `001-a` in `busy`; the third starts nothing; the fourth starts `001-a`; the fifth gives its lane with no error; and `run` was called twice

### Requirement: Loop pass
`Loop::new(setup: LoopSetup) -> Loop` in `osq-kernel-loop` SHALL build the
loop from a `LoopSetup` holding the project `root`, the `registry` and the
`lane_mode`, and `Loop::pass(&mut self, now_ms: i64) -> Result<PassReport,
PassError>` SHALL run one pass, in ADR 031 section 2's order and nothing
else:

1. Housekeeping: take every `LaneReport` sent since the last pass, end
   those lanes, and append an `Event::LaneFailed` with the message, timestamped
   `now_ms` as rust-loop "Pass conflicts" writes it, to the
   `.run/events/change.jsonl` of each change whose lane failed; read the
   config with rust-config `load_config`; rebuild missing worktrees with
   `rebuild_worktrees`, as rust-loop "Worktree rebuild" says, with the
   process's `HOME`, empty when unset, before any change is read; read the
   changes with `pass_changes`; reap each change in listing order with `reap_change`,
   checking `/proc` with this process's pid, whether the loop has a live
   lane for the change, the config's `timeouts.stale_lock` as `stale` and
   `timeouts.harness_kill_grace` as `grace`, at `now_ms`; and read the
   conflicts with `find_conflicts` at `now_ms`.
2. Holds: `read_holds` at `now_ms`.
3. Schedule: unless the holds hold starts, for each change in listing order
   whose id is in `start` or whose state is `Running`, which has a next
   task and no live lane, leave the change in `busy` when its
   `.run/running/<next task>.pid` exists, so a task another process runs or
   a reaped lock is never started again, unless this pass's `reap_change`
   listed that task in the change's `adoptable` and one `watch.poll` has
   passed since the pass that took the change's last lane report, when that
   report held an error, so a task whose end keeps failing is tried once a
   poll and not in a hot loop; otherwise try its change
   lock with rust-loop "Change lock" `WhenBusy::Skip` and a `command` holder
   of this process. A `Skipped` lock leaves the change for the next pass and
   never waits; a held lock is dropped at once and a lane starts for the
   change, so the lane's commands take the lock themselves. A change whose
   only waiting task holds a running lock counts that task as its next
   task, and a lane started for an adoptable task is given that task as
   its first (rust-loop "Lanes"), so the run feature adopts it.
4. Deliver: deliver new events for the root as rust-loop "Event delivery"
   says, with the registry's features.

The fifth step, waiting, belongs to the caller. `PassReport` SHALL hold
`steps`, the `PassStep`s run in order, `Housekeeping`, `Holds`, `Schedule`
and `Deliver`; the `holds`; the `conflicts`; `started`, the folders whose
lanes started; `busy`, the folders left for a running lock or a held
change lock; `lanes`, the reports taken in housekeeping; `reaped` and
`stopped`, every change's `ChangeReap` lists joined in listing order;
`worktrees`, the `WorktreeRebuild`s of this pass that are `Rebuilt`, or
whose display differs from the one this `Loop` last reported for the same
folder, so a branch that stays without a worktree is reported once and a
pass with nothing missing reports none; and the delivery `failures` and
`warnings`. `Loop::wait_lanes(&mut self,
timeout: Duration) -> bool` SHALL wait until every live lane has sent its
report, keeping the reports for the next pass, and give whether all did
before `timeout`.

#### Scenario: Pass steps
- **WHEN** a test runs a pass of a `Loop` with registered features on each row's root, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `steps` are `Housekeeping`, `Holds`, `Schedule`, `Deliver`, and its `started`, `busy` and the second pass's `lanes` are the row's:

| Root | Started | Busy | Lanes on the second pass |
|---|---|---|---|
| approved `001-a` with one task, ready | `001-a` | none | `001-a` finished |
| approved `001-a`, and `002-b/.run/paused.md` until an hour after `now_ms` | none | none | none |
| approved `001-a` whose `.run/delivery.lock` the test holds | none | `001-a` | none |
| approved `001-a` with `.run/dead/1.md` | none | none | none |

#### Scenario: Pass records a failed lane
- **WHEN** a test runs a pass on a root with approved `001-a`, whose registered `run` feature panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `001-a` failed, and `001-a/.run/events/change.jsonl` ends with one `lane_failed` line whose `message` holds `boom`

#### Scenario: Pass delivers while held
- **WHEN** a test runs a pass with a feature reacting to `rejected` on a root whose approved `001-a` holds a `rejected` line and whose `002-b/.run/paused.md` holds starts
- **THEN** no lane starts, and the reacting feature is called once for `001-a`

#### Scenario: Pass reaps a crashed lock
- **WHEN** a test runs a pass, with a registered feature reacting to `lock_reaped`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`
- **THEN** the pass's `reaped` holds `001-a` task `1` as `crashed`, `started` is empty, `busy` holds `001-a`, `001-a/.run/events/1.jsonl` holds one `lock_reaped` line, and the reacting feature is called once for `001-a` in the same pass

#### Scenario: Pass keeps a live lock
- **WHEN** a test runs a pass on a root with `osq.toml` holding `[timeouts]\nstaleLockSeconds = 60`, whose approved `001-a` with one task holds `.run/running/1.pid` with the pid of a program the test runs and `startedAt` `now_ms`
- **THEN** the pass's `reaped` and `stopped` are empty, `started` is empty, `busy` holds `001-a`, and `deadline_ms` is `now_ms` plus 60000

#### Scenario: Pass starts a lane for an adoptable lock
- **WHEN** a test runs a pass, with a registered `run` feature that records its arguments and writes `.run/done/<task>`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`, with the row's `.run/output/1.jsonl`, then `wait_lanes` with 10 seconds
- **THEN** the pass's `reaped`, `started` and `busy` and the `run` calls are the row's:

| `.run/output/1.jsonl` | Reaped | Started | Busy | `run` calls |
|---|---|---|---|---|
| an empty file | none | `001-a` | none | one, with the change's id and task `1` |
| missing | `001-a` task `1` as `crashed` | none | `001-a` | none |

#### Scenario: Pass rebuilds a missing worktree
- **WHEN** a test builds the repository of "Missing worktrees are rebuilt" with only the worktree on `osq/001-a`, whose approved change has one ready task, and a branch `osq/009-x` at `main` with no worktree, removes the folder of `001-a`'s worktree, and runs a pass with a registered `run` feature that writes `.run/done/<task>`, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `worktrees` hold, in this order, `001-a` as `Rebuilt` at the path the worktree had and `009-x` as `NoSeal`, its `started` holds `001-a`, the worktree's folder exists again and holds `openspec/changes/001-a/.run/done/1`, and the second pass's `worktrees` are empty
