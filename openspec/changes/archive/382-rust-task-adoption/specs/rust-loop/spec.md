## MODIFIED Requirements

### Requirement: Lock reaping
`reap_change(change: &Path, check: &ReapCheck<'_>) -> Result<ChangeReap,
PassError>` in `osq-kernel-loop` SHALL reap a change folder's stale running
locks, as ADR 032 section 5 says. `ReapCheck` SHALL hold `proc_root:
&Path`, `own_pid: u32`, `lane_live: bool`, whether this loop has a live
lane for the change, `stale: Duration`, `grace: Duration` and `now_ms:
i64`.

It SHALL read each `.run/running/<task>.pid` of the change, in name order,
as the JSON object `{"pid":<pid>,"startedAt":<epoch ms>}` that rust-run
"Run lock" writes, and reap it:

- as `timeout` when `startedAt` is more than `stale` before `now_ms`;
- otherwise as `crashed` when `<proc_root>/<pid>` does not exist, or when
  `pid` is `own_pid` and `lane_live` is false.

A lock that would be reaped as `crashed` SHALL instead be left for adoption
when the change's `.run/output/<task>.jsonl` exists, the file rust-run "Task
output files" keeps while a started task has not ended: it is not reaped,
no event is appended, it counts as a kept lock, and its task is listed in
`adoptable`. The run feature then finishes the task from its files (rust-run
"Task adoption"). A lock past `stale` is reaped as `timeout` whether or not
that file exists.

A lock whose text is not such an object counts as pid 0 started at its
file's modified time, and is reaped only as `timeout`, so a lock being
written is never reaped as crashed.

For each reaped lock it SHALL append `Event::LockReaped` with the task,
reason, pid and `startedAt`, timestamped `now_ms` as rust-loop "Pass
conflicts" formats it, to `.run/events/<task>.jsonl` through rust-storage
`append_line`, creating the folder, unless that file already holds a
`lock_reaped` line with the same `pid` and `startedAt`. It SHALL never
change or remove a lock; the run feature's reaction does (rust-run "Reaped
lock").

`ChangeReap` SHALL hold `reaped: Vec<ReapedLock>`, each reaped lock in
name order whether or not its event was new, `stopped: Vec<StoppedGroup>`
as "Stray groups" says, `adoptable: Vec<String>`, the tasks whose locks
were left for adoption, in name order, and `deadline_ms: Option<i64>`, the
earliest `startedAt` plus `stale` of the locks it keeps, or none. `ReapedLock` SHALL
hold `folder`, the change folder's name, `task`, `reason: DeadReason`,
`pid: u32` and `started_at: i64`. A missing `.run/running/` gives no locks.

#### Scenario: Locks by holder
- **WHEN** a test calls `reap_change` on a change whose `.run/running/1.pid` holds the row's lock, with a fake proc root holding the folder `4242`, `own_pid` 4300, the row's `lane_live`, `stale` 2700 seconds and `now_ms` `N`, 1793872800000
- **THEN** `reaped` and `deadline_ms` are the row's:

| Lock | Lane live | Reaped | Deadline |
|---|---|---|---|
| `{"pid":4242,"startedAt":N-60000}` | false | none | `N-60000+2700000` |
| `{"pid":4243,"startedAt":N-60000}` | false | task `1`, `crashed`, pid 4243, started `N-60000` | none |
| `{"pid":4242,"startedAt":N-2701000}` | false | task `1`, `timeout`, pid 4242, started `N-2701000` | none |
| `{"pid":4300,"startedAt":N-60000}` | true | none | `N-60000+2700000` |
| `{"pid":4300,"startedAt":N-60000}` | false | task `1`, `crashed`, pid 4300, started `N-60000` | none |
| `not json`, modified at `N` | false | none | the modified time plus 2700000 |
| `not json`, modified 2701 seconds before `N` | false | task `1`, `timeout`, pid 0, started at the modified time | none |

#### Scenario: A lock is reaped once
- **WHEN** a test calls `reap_change` twice on a change whose `.run/running/1.pid` holds `{"pid":4243,"startedAt":1793872740000}`, with the "Locks by holder" check
- **THEN** both calls give task `1` reaped as `crashed`, `.run/events/1.jsonl` holds exactly one line, `{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","reason":"crashed","pid":4243,"startedAt":1793872740000}}`, and the lock file's bytes are unchanged

#### Scenario: No running locks
- **WHEN** a test calls `reap_change` on a change with no `.run/running/` folder, and on one whose `.run/running/` holds only `1.process.json` with `not json`
- **THEN** both give no reaped locks, no stopped groups and no deadline, and write no event file

#### Scenario: Locks left for adoption
- **WHEN** a test calls `reap_change` with the "Locks by holder" check and `lane_live` false on a change whose `.run/running/1.pid` holds the row's lock and whose `.run/output/1.jsonl` is the row's
- **THEN** `reaped`, `adoptable` and `deadline_ms` are the row's, and a row that reaps nothing writes no event file and leaves the lock's bytes unchanged:

| Lock | `.run/output/1.jsonl` | Reaped | Adoptable | Deadline |
|---|---|---|---|---|
| `{"pid":4243,"startedAt":N-60000}` | an empty file | none | `1` | `N-60000+2700000` |
| `{"pid":4300,"startedAt":N-60000}` | an empty file | none | `1` | `N-60000+2700000` |
| `{"pid":4243,"startedAt":N-60000}` | missing | task `1`, `crashed`, pid 4243, started `N-60000` | none | none |
| `{"pid":4243,"startedAt":N-2701000}` | an empty file | task `1`, `timeout`, pid 4243, started `N-2701000` | none | none |
| `{"pid":4242,"startedAt":N-60000}` | an empty file | none | none | `N-60000+2700000` |

### Requirement: Stray groups
After the locks, `reap_change` SHALL read each process record in the
change's `.run/running/` with rust-harnesses `read_process_record`, in name
order, and act on each record that reads. A file named
`<task>.verify.process.json` is the record of a verify the change's run is
running for that task (rust-run "Recorded verifies"); any other
`<task>.process.json` is the record of that task's harness.

- When `process_record_alive(check.proc_root, record)` is false, it
  removes the record file and appends nothing.
- When a harness record is alive and its task has no lock this call keeps,
  because its `.pid` is missing or was reaped in this call, the group is a
  stray: it SHALL stop it with rust-harnesses `stop_process_group` and
  `check.grace`, append `Event::StrayStopped` with the task, pid and pgid
  to `.run/events/<task>.jsonl` as "Lock reaping" appends, remove the
  record file, and list it in `stopped` as `StoppedGroup` holding
  `folder`, `task`, `pid: u32` and `pgid: u32`.
- When a harness record's task has a kept lock, the record is left alone,
  so a harness whose lock was left for adoption keeps running.
- A verify record is left alone while the change keeps any lock that was
  not left for adoption, whatever task that lock names, since that lock's
  run is running the verify and it may verify another task. When a verify
  record is alive and the change keeps no such lock, because it has no
  lock or each was reaped or left for adoption in this call, the group is
  a stray: the run that started it is gone, and an adopting run starts
  verify again. It is stopped, recorded and listed as a harness stray is,
  with the task its file names.

A done or dead task's lock is gone, so its recorded group is a stray. A
record file that does not read is left alone, and no process without a
record is ever signalled; doctor's stray report still lists it.

#### Scenario: Stray groups by lock
- **WHEN** a test starts `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` in its own process group, writes its record to the change's `.run/running/1.process.json` with its start ticks from `/proc/<pid>/stat`, writes the row's lock, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's:

| Lock `1.pid` | Lane live | Result |
|---|---|---|
| none | false | `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with that task, pid and pgid |
| the test's pid, started now | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| a pid that has exited, started now | false | task `1` reaped as `crashed` and stopped, the program has exited within one second, and `.run/events/1.jsonl` holds a `lock_reaped` line and then a `stray_stopped` line |

#### Scenario: A gone record is removed
- **WHEN** a test starts `/bin/sh -c 'exit 0'`, waits for it, writes a record of its pid with no start ticks to `.run/running/1.process.json`, and calls `reap_change` with `/proc` and no lock
- **THEN** nothing is stopped, the record file is gone, and no event file is written

#### Scenario: An unrecorded stray survives
- **WHEN** a test starts the "Stray groups by lock" program in its own process group without writing a record, writes `.run/running/1.pid` holding a pid that has exited, and calls `reap_change` with `/proc`
- **THEN** task `1` is reaped as `crashed`, nothing is stopped, the program is still running after the call, and `.run/events/1.jsonl` holds no `stray_stopped` line

#### Scenario: Records of an adoptable lock
- **WHEN** a test starts the "Stray groups by lock" program in its own process group, writes its record with its start ticks to the row's file in the change's `.run/running/`, writes `.run/running/1.pid` holding the row's pid started now and an empty `.run/output/1.jsonl`, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's, and the test stops any program still running:

| Record file | Lock pid | Lane live | Result |
|---|---|---|---|
| `1.process.json` | a pid that has exited | false | nothing reaped or stopped, `adoptable` holds `1`, the program is still running, and the record file is unchanged |
| `1.verify.process.json` | a pid that has exited | false | nothing reaped, `adoptable` holds `1`, `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with task `1` |
| `1.verify.process.json` | the test's pid | true | nothing reaped or stopped, `adoptable` is empty, the program is still running, and the record file is unchanged |
| `2.verify.process.json` | the test's pid | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| `2.verify.process.json` | none, and no `.run/output/1.jsonl` | false | `stopped` holds task `2`, the program has exited within one second, the record file is gone, and `.run/events/2.jsonl` holds one `stray_stopped` line with task `2` |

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
   config with rust-config `load_config` and the changes with
   `pass_changes`; reap each change in listing order with `reap_change`,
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
   listed that task in the change's `adoptable`; otherwise try its change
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
`stopped`, every change's `ChangeReap` lists joined in listing order; and
the delivery `failures` and `warnings`. `Loop::wait_lanes(&mut self,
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
the change's `folder` and an outcome: `LaneOutcome::Finished` when its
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

### Requirement: Wake source
`Wake` in `osq-kernel-loop` SHALL be the only way the loop learns that
something changed between passes, and a wake signal SHALL carry no data.
`Wake::new() -> Wake` SHALL watch no file, and `Wake::watching(root:
&Path) -> Result<Wake, WakeError>` SHALL also watch `<root>/openspec/`
recursively through the `notify` crate's recommended watcher.
`Wake::sender(&self) -> WakeSender` SHALL give a cloneable handle whose
`wake(&self)` sends one signal, which is how tests fake an event source.

`Wake::watch_runs(&mut self, runs: &[PathBuf]) -> Result<(), WakeError>`
SHALL make the watched `.run` folders exactly the given ones that exist and
lie outside `<root>/openspec/`, which the root watch already covers: it
watches each new one recursively and stops watching each one no longer
given, so the watched set follows changes as they start and finish. A
folder that does not exist yet is left out until a later call finds it.
`Wake::watched(&self) -> Vec<PathBuf>` SHALL give `<root>/openspec` when
watched, then the watched `.run` folders, sorted. On a `Wake::new`, which
has no watcher, `watch_runs` records nothing and `watched` is empty.

A file event SHALL send a signal only when its kind is a create, a modify or
a remove, and not every path it names is the loop's own bookkeeping: a file
named `delivery.lock`, or a path under a `.run/delivered/` folder, since
each pass writes those itself, or a path under a `.run/output/` folder,
since a running task's harness writes there with every line (rust-run "Task
output files") and a pass has nothing to do until the run appends its
events. A watch that cannot be added SHALL be a
`WakeError` with the folder's `path` and the `notify` error's text as
`message`.

`Wake::wait(&mut self, timeout: Duration) -> Woke` SHALL block until a
signal arrives or `timeout` passes, giving `Woke::Signal` or
`Woke::Timeout`, and then drop every other signal already waiting, so the
signals sent during a pass give exactly one more pass. A zero `timeout`
SHALL give `Signal` when one waits and `Timeout` otherwise, without
blocking.

#### Scenario: Faked signals coalesce
- **WHEN** a test sends the row's number of signals through a `Wake::new()`'s sender, then calls `wait` with 50 milliseconds twice
- **THEN** the two waits give the row's results:

| Signals | First wait | Second wait |
|---|---|---|
| 0 | `Timeout` | `Timeout` |
| 1 | `Signal` | `Timeout` |
| 3 | `Signal` | `Timeout` |

#### Scenario: A file write wakes the loop
- **WHEN** a test builds `Wake::watching` on a root with an `openspec/changes/001-a/` folder, writes the row's file, then calls `wait` with 10 seconds
- **THEN** the wait gives the row's result, and a `Signal` comes in under 5 seconds:

| File | Result |
|---|---|
| `openspec/changes/001-a/tasks/1.md` | `Signal` |
| `openspec/changes/001-a/.run/delivery.lock` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |
| `openspec/changes/001-a/.run/delivered/run` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |

#### Scenario: Watched run folders follow the changes
- **WHEN** a test builds `Wake::watching` on a root, makes `.run` folders `a/.run` and `b/.run` in a second scratch folder outside the root, then calls `watch_runs` with the row's folders
- **THEN** `watched` gives `<root>/openspec` and then the row's folders, and a file written into a watched folder gives `Signal` on a `wait` of 10 seconds:

| Calls | Watched after the last call |
|---|---|
| `[a/.run, b/.run]` | `a/.run`, `b/.run` |
| `[a/.run, b/.run]`, then `[b/.run]` | `b/.run` |
| `[a/.run, c/.run]`, where `c/.run` does not exist | `a/.run` |
| `[<root>/openspec/changes/001-a/.run]` | none |

#### Scenario: Task output does not wake the loop
- **WHEN** a test builds `Wake::watching` on a root with an `openspec/changes/001-a/.run/output/` folder, appends a line to the row's file, then calls `wait` with the row's timeout
- **THEN** the wait gives the row's result:

| File | Timeout | Result |
|---|---|---|
| `openspec/changes/001-a/.run/output/1.jsonl` | 300 milliseconds | `Timeout` |
| `openspec/changes/001-a/.run/output/1.exit` | 300 milliseconds | `Timeout` |
| `openspec/changes/001-a/.run/events/1.jsonl` | 10 seconds | `Signal` in under 5 seconds |
