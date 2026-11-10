## ADDED Requirements

### Requirement: Reaped lock
`RunFeature` SHALL react to `lock_reaped` and to no other event: its
`reacts_to` gives `EventKind::LockReaped` alone. For a `lock_reaped` event
of a task, in the change folder the reaction names, the reaction SHALL:

1. do nothing when `.run/running/<task>.pid` is missing, or holds a `pid`
   or `startedAt` other than the event's; a lock whose text does not read
   as rust-loop "Lock reaping" reads it matches only an event with pid 0;
2. only remove the lock when the task is done, `.run/done/<task>` exists,
   or dead, `.run/dead/<task>.md` exists;
3. otherwise record the task dead with the event's reason as "Dead record"
   writes it, with TypeScript's `formatReapedMarker` text as the marker:
   `---\nreason: <reason>\npid: <pid>\nstarted_at: <startedAt>\nreaped_at:
   <timestamp>\n---\nTask execution terminated by watcher reaper
   (<reason>).\n`, `<startedAt>` written as UTC `YYYY-MM-DDTHH:MM:SS.mmmZ`
   and `<timestamp>` the event's own; in an osq worktree commit it as
   "Dead task commit" says, the tree being the folder that holds
   `openspec/changes/<folder>`; then remove the lock.

A recorded death gives empty output. A failed dead commit halts the change
as "Dead task commit" says and the reaction fails with the error that
requirement gives, leaving the lock. A rerun after a recorded death finds
the task dead and only removes a lock left behind, so the reaction is safe
to deliver again (ADR 030).

#### Scenario: Run reacts to reaped locks
- **WHEN** a test reads `RunFeature`'s `reacts_to`
- **THEN** it is `EventKind::LockReaped` alone

#### Scenario: Reaped lock reaction
- **WHEN** a test calls `RunFeature`'s `react` on a checkout root with approved `001-a` holding the row's files, for the event `{"type":"lock_reaped","timestamp":"2026-11-05T10:05:00.000Z","data":{"task":"1","reason":<reason>,"pid":<pid>,"startedAt":1793872800000}}` with the row's reason and pid
- **THEN** it gives empty output and the change's files are the row's:

| Files | Reason, pid | Result |
|---|---|---|
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` | `crashed`, 4243 | `.run/dead/1.md` is `---\nreason: crashed\npid: 4243\nstarted_at: 2026-11-05T10:00:00.000Z\nreaped_at: 2026-11-05T10:05:00.000Z\n---\nTask execution terminated by watcher reaper (crashed).\n`, `.run/events/1.jsonl` ends with a `dead` line for task `1` with reason `crashed`, and the lock is gone |
| `.run/running/1.pid` holding `not json` | `timeout`, 0 | `.run/dead/1.md` is the marker with `reason: timeout`, `pid: 0` and `(timeout).`, and the lock is gone |
| no lock | `crashed`, 4243 | no file is written or removed |
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1}` | `crashed`, 4243 | the lock is unchanged and no dead marker is written |
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `.run/done/1` | `crashed`, 4243 | the lock is gone and no dead marker or `dead` line is written |

#### Scenario: Reaped lock in a worktree
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, writes `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `src/a.txt` in its worktree, and calls `react` with the project root and the worktree's change folder for the "Reaped lock reaction" event with `crashed` and 4243
- **THEN** it gives empty output, the worktree no longer holds `src/a.txt`, the lock is gone, and the tip of `osq/001-a`'s message starts with `osq: 001 task 1 dead, reason crashed\n\n`
