# Spec Delta: rust-loop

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

- never when it reads, `pid` is `own_pid` and `lane_live` is true, whatever its
  age: the lane ends its task itself, by a clock that stands still while the
  machine sleeps;
- otherwise as `timeout` when `startedAt` is more than `stale` before `now_ms`;
- otherwise as `crashed` when `<proc_root>/<pid>` does not exist, or when
  `pid` is `own_pid` and `lane_live` is false.

A lock that would be reaped as `crashed` SHALL instead be left for adoption
when the change's `.run/output/<task>.jsonl` exists, the file rust-run "Task
output files" keeps while a started task has not ended: it is not reaped,
no event is appended, it counts as a kept lock, and its task is listed in
`adoptable`. The run feature then finishes the task from its files (rust-run
"Task adoption"). A lock of no live lane that is past `stale` is reaped as
`timeout` whether or not that file exists.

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
earliest `startedAt` plus `stale` of the locks it keeps, or none. A lock that a
live lane holds gives no deadline, because nothing is due then. `ReapedLock` SHALL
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
| `{"pid":4300,"startedAt":N-60000}` | true | none | none |
| `{"pid":4300,"startedAt":N-2701000}` | true | none | none |
| `{"pid":4300,"startedAt":N-2701000}` | false | task `1`, `timeout`, pid 4300, started `N-2701000` | none |
| `{"pid":4242,"startedAt":N-2701000}` | true | task `1`, `timeout`, pid 4242, started `N-2701000` | none |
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
