## MODIFIED Requirements

### Requirement: Stray groups
After the locks, `reap_change` SHALL read each process record in the
change's `.run/running/` with rust-harnesses `read_process_record`, in name
order, and act on each record that reads. A file named
`<task>.verify.process.json` is the record of a verify the change's run is
running for that task (rust-run "Recorded verifies"), and a file named
`<task>.format.process.json` that of a format command (rust-run "Format
step"); both are command records. Any other `<task>.process.json` is the
record of that task's harness.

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
- A command record is left alone while the change keeps any lock that was
  not left for adoption, whatever task that lock names, since that lock's
  run is running the command and it may verify another task. When a command
  record is alive and the change keeps no such lock, because it has no
  lock or each was reaped or left for adoption in this call, the group is
  a stray: the run that started it is gone, and an adopting run starts
  the command again. It is stopped, recorded and listed as a harness stray is,
  with the task its file names.

Removing a record file SHALL never fail `reap_change`: the run that wrote it
removes it too, as soon as its command ends, so it may be gone first. A file
that cannot be removed stays, and the next pass tries again.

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

#### Scenario: Format records
- **WHEN** a test starts the "Stray groups by lock" program in its own process group, writes its record with its start ticks to `.run/running/1.format.process.json`, writes the row's `.run/running/1.pid`, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's, and the test stops any program still running:

| Lock `1.pid` | Lane live | Result |
|---|---|---|
| the test's pid, started now | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| none | false | `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with task `1` |

#### Scenario: A record its own program removes
- **WHEN** a test starts `/bin/sh` in its own process group with a program that waits in a counted loop and, on `SIGTERM`, removes `.run/running/1.process.json` and exits, waits until the program is ready, writes its record with its start ticks to that file, and calls `reap_change` with `/proc` and no lock
- **THEN** it succeeds, `stopped` holds task `1`, and the record file is gone
