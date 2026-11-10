## ADDED Requirements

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
as "Stray groups" says, and `deadline_ms: Option<i64>`, the earliest
`startedAt` plus `stale` of the locks it keeps, or none. `ReapedLock` SHALL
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

### Requirement: Stray groups
After the locks, `reap_change` SHALL read each
`.run/running/<task>.process.json` of the change with rust-harnesses
`read_process_record`, in name order, and act on each record that reads:

- When `process_record_alive(check.proc_root, record)` is false, it
  removes the record file and appends nothing.
- When the record is alive and the task has no lock this call keeps,
  because its `.pid` is missing or was reaped in this call, the group is a
  stray: it SHALL stop it with rust-harnesses `stop_process_group` and
  `check.grace`, append `Event::StrayStopped` with the task, pid and pgid
  to `.run/events/<task>.jsonl` as "Lock reaping" appends, remove the
  record file, and list it in `stopped` as `StoppedGroup` holding
  `folder`, `task`, `pid: u32` and `pgid: u32`.
- When the task's lock is kept, the record is left alone.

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

## MODIFIED Requirements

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
   a reaped lock is never started again; otherwise try its change lock with
   rust-loop "Change lock" `WhenBusy::Skip` and a `command` holder of this
   process. A `Skipped` lock leaves the change for the next pass and never
   waits; a held lock is dropped at once and a lane starts for the change,
   so the lane's commands take the lock themselves.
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

### Requirement: Pass wake inputs
`PassReport` SHALL also hold what the caller needs to wait, read during the
pass: `poll`, the rust-config `watch.poll` of the config the pass read;
`deadline_ms: Option<i64>`, the earliest deadline the pass knows in epoch
milliseconds, the earlier of the `until` of the holds' `pause` read with
rust-storage `timestamp_ms` and every change's `ChangeReap` `deadline_ms`,
and none when neither has one; and `runs: Vec<PathBuf>`, the `.run` folder
of each change whose state is `Running` or whose lane started in this
pass, in listing order.

#### Scenario: Wake inputs of a pass
- **WHEN** a test runs a pass at `2026-11-04T10:00:00.000Z` on each row's root, with `osq.toml` holding `[watch]\npollSeconds = 7`
- **THEN** the report's `poll` is 7 seconds and its `deadline_ms` and `runs` are the row's:

| Root | Deadline | Runs |
|---|---|---|
| approved `001-a` with one task, ready | none | `001-a/.run` |
| approved `001-a`, and `002-b/.run/paused.md` until `2026-11-04T11:00:00.000Z` | `2026-11-04T11:00:00.000Z` in epoch milliseconds | none |
| approved `001-a` with `.run/done/1` of two tasks | none | `001-a/.run` |
