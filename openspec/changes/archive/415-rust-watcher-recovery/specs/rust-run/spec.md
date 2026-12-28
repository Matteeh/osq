## MODIFIED Requirements

### Requirement: Task adoption
A `run` that took a lock over (rust-run "Run lock") SHALL finish the task
the earlier run started instead of starting it again, as ADR 032 section 3
decides. The refusals SHALL leave out the commit catch-up and the worktree
checks for an adoptable task, since the executor's files are expected in
its worktree, and the done and dead marker refusals, since a task that
ended before its run did is finished as "Ended task recovery" says. For
every other task the adopting run:

1. Checks the approval as "Run approval check" says, and reads the before
   snapshot from `.run/output/<task>.before.json`. A snapshot that does not
   read fails the run as `task <task> of <folder> cannot be adopted:
   .run/output/<task>.before.json does not read`.
2. Does not sync, audit done tasks, run the pre-spawn verify, build a
   prompt or append `started`.
3. When `.run/events/<task>.jsonl` holds an `exited` line after its last
   `started` line, the harness's part is over and it appends nothing for
   it. Otherwise it SHALL call `run_task` as "Executor start" says with
   `adopt` true and the same `output`, `record`, stall and timeout, append
   each harness event and then `exited`, and judge the exit as "Executor
   start" and "Stalled task" say, where the result file counts as written
   during the start when it was written at or after the taken-over lock's
   `startedAt`. A pi that is still running is followed until it ends; a pi
   that ended while no osq watched is judged from its files: by its exit
   code when `.run/output/<task>.exit` holds one, and as exit code 1, so
   `crashed` without a result, when it holds none.
4. Goes on as any run: the scope audit against that snapshot, the verdict
   with both verifies run anew, the done record and, in a worktree, the
   verified task commit.

It SHALL end as any run ends: the output files and the lock are removed.

#### Scenario: Adopted task finishes
- **WHEN** a test starts `run` of task 1 in a child process with the committed fake pi `adopt-pi` in its `slow` mode, which appends a line to `<root>.runs` beside the project, prints one pi `message_end` line, waits 1.5 seconds in a counted `sleep` loop and then writes `src/a.txt` and the result; kills the child with `SIGKILL` once `.run/running/1.process.json` exists; and then runs task 1 again in its own process
- **THEN** the second run gives `Task 1 of 001-a done\n`; `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, with exit code 0, and the event types from `started` to `done` equal those an undisturbed run of the same fake pi gives in another scratch project; `<root>.runs` holds one line; `.run/done/1` exists; `.run/running/` holds no file; and `.run/output/` holds only `.gitignore`

#### Scenario: Ended pi is finished from its files
- **WHEN** a test starts and kills the first run as "Adopted task finishes" does, then does what the row says, and then runs task 1 again
- **THEN** the second run ends as the row says, and afterwards `.run/running/` holds no file and `.run/output/` holds only `.gitignore`:

| After the first run is killed | Second run |
|---|---|
| the test waits until `.run/output/1.exit` holds `0\n` | `Task 1 of 001-a done\n`, with one `started` line and one `exited` line with exit code 0 |
| the test kills the process group the record names with `SIGKILL` and waits until it is gone | `run failed: task 1 of 001-a died: crashed`, `.run/dead/1.md` is `---\nreason: crashed\n---\nTask execution ended abnormally (exit code 1).\n`, with one `started` line and one `exited` line with exit code 1 |

#### Scenario: Run killed during verify is adopted
- **WHEN** a test starts `run` of task 1 in a child process with `adopt-pi` in its `quick` mode, which writes at once, on a change whose task verify is `sleep 2 && test -f src/a.txt` with `verify_starts: red`; kills the child with `SIGKILL` once `.run/events/1.jsonl` holds an `exited` line and `.run/running/1.verify.process.json` exists; and then runs task 1 again
- **THEN** the second run gives `Task 1 of 001-a done\n`, `<root>.runs` holds one line, `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, and `.run/done/1` exists

#### Scenario: Adopted task in a worktree commits
- **WHEN** a test does what "Adopted task finishes" does for a change in its osq worktree
- **THEN** the second run gives `Task 1 of 001-a done\n`, the branch `osq/001-a` gains one commit that holds `src/a.txt`, and the change has no `.run/regressed/` marker

#### Scenario: Adoption without a snapshot fails
- **WHEN** a test writes `.run/running/1.pid` holding a pid that has exited started now and an empty `.run/output/1.jsonl`, with no `.run/output/1.before.json`, and runs task 1
- **THEN** the run fails as `run failed: task 1 of 001-a cannot be adopted: .run/output/1.before.json does not read`, writes no dead marker, and afterwards `.run/running/` holds no file and `.run/output/1.jsonl` does not exist

### Requirement: Run refusals
Before it writes anything, `run` SHALL load `osq.toml`, then find the first
active change matching the id as rust-approve "Approve lookup" does, and
refuse with `FeatureError::failed("run", ..)` and the text "Run refusal
texts" gives: a config error, no matching change, no `tasks/<task>.md`, an
executor harness other than `pi` and `opencode`, and a root outside git. For a change in
an osq worktree it then runs "Commit catch-up" and "Worktree checks".
It then refuses, with the texts "Run refusal texts" gives, a task holding
`.run/done/<task>`, `.run/dead/<task>.md` or `.run/regressed/<task>.md`,
and a lock another run holds. An adoptable task (rust-run "Run lock") SHALL
skip the catch-up, the worktree checks and these marker refusals, as "Task
adoption" says. `run` SHALL find the change with rust-storage
`find_change` with `slug` false and the active location, as rust-storage
"Change id lookup" says, in its worktree's listing or the root's, and the
no-matching-change refusal SHALL have the `find_change` error's display as
its text: rust-core "Change not found"'s text for the id as given, or, when
rust-core `parse_change_id` refuses the id, the `ChangeIdError`'s display.

#### Scenario: Run refusal texts
- **WHEN** `run` runs with the arguments `1`, `1` on a copy of the run fixture made as "Run outcomes" says, changed as the row says
- **THEN** it fails with the row's text after `run failed: `, and the change folder's files and the git status are as they were before the run:

| Change | Text |
|---|---|
| `osq.toml` holds `[vcs]` with `enabled = "yes"` | `vcs.enabled must be a boolean` |
| arguments `9`, `1` | `no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` |
| arguments `1`, `7` | `Task 7 not found in 001-a` |
| `osq.toml` names the executor harness `claude` | `Rust run supports only the pi and opencode harnesses, not claude` |
| `.git` removed | `Rust run needs a git repository at <root>` |
| `.run/done/1` exists | `Task 1 of 001-a is done; nothing to run` |
| `.run/dead/1.md` exists | `Task 1 of 001-a is dead; nothing to run` |
| `.run/regressed/1.md` exists | `Task 1 of 001-a is regressed; nothing to run` |
| `.run/running/1.pid` exists | `Task 1 of 001-a is already running` |

#### Scenario: Run refuses an id that is not a change id
- **WHEN** `run` runs with the row's arguments on a copy of the run fixture made as "Run outcomes" says
- **THEN** it fails with the row's text after `run failed: `, and the change folder's files and the git status are as they were before the run:

| Arguments | Text |
|---|---|
| `1]`, `1` | `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `001-a-x`, `1` | `no change matches "001-a-x"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Reaped lock
`RunFeature` SHALL react to `lock_reaped` and to no other event: its
`reacts_to` gives `EventKind::LockReaped` alone. For a `lock_reaped` event
of a task, in the change folder the reaction names, the reaction SHALL:

1. do nothing when `.run/running/<task>.pid` is missing, or holds a `pid`
   or `startedAt` other than the event's; a lock whose text does not read
   as rust-loop "Lock reaping" reads it matches only an event with pid 0;
2. finish the record as "Ended task recovery" says when the task is done,
   `.run/done/<task>` exists, or dead, `.run/dead/<task>.md` exists; then
   remove the lock, whether or not that failed, and fail with its error when
   it did;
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
the task dead, adds only what its record lacks and removes the lock, so the
reaction is safe to deliver again (ADR 030).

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
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `.run/done/1` | `crashed`, 4243 | the lock is gone, `.run/events/1.jsonl` holds one line, a `done` line for task `1`, `tasks.md` reads `- [x] 1. When run, it works`, and no dead marker is written |

#### Scenario: Reaped lock in a worktree
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, writes `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `src/a.txt` in its worktree, and calls `react` with the project root and the worktree's change folder for the "Reaped lock reaction" event with `crashed` and 4243
- **THEN** it gives empty output, the worktree no longer holds `src/a.txt`, the lock is gone, and the tip of `osq/001-a`'s message starts with `osq: 001 task 1 dead, reason crashed\n\n`

## ADDED Requirements

### Requirement: Ended task recovery
A task has ended once `.run/done/<task>` or `.run/dead/<task>.md` exists, but
its run writes more after that marker: the event, a done task's checkbox and,
in an osq worktree, the commit. When osq stops in between, `run` with an
adoptable lock (rust-run "Task adoption") and the reaped lock reaction
(rust-run "Reaped lock") SHALL write what is missing and nothing else:

1. The task's `done` event, or its `dead` event with the marker's frontmatter
   `reason`, `no_result` when that names no dead reason, unless
   `.run/events/<task>.jsonl` holds one after its last `started` line.
2. For a done task, the checkbox in `tasks.md`, as "Done record" ticks it.
3. In an osq worktree, when rust-vcs `status` lists the task's marker, so no
   commit holds it, the commit "Verified task commit" or "Dead task commit"
   makes, except that a `.run/dead/<task>.patch` that already exists is kept.
   A commit git refuses halts the change and fails as that requirement says.

It SHALL not check the approval, start a harness, audit the scope or run
verify again, since the marker says all of that is over. A `run` then ends as
the task did: with "Done record"'s output, or failing with "Dead record"'s
text. It removes the output files and the lock as every run does, so the
change goes on, and `osq retry` finds no lock of a dead task in its way.

"A crash after `<step>`" is the repository "Worktree run finds its tree"
builds, whose worktree holds `src/a.txt` with the text `a`, a
`.run/events/1.jsonl` with one `started` and one `exited` line, an empty
`.run/output/1.jsonl`, a `.run/output/.gitignore` with `*`, a
`.run/running/1.pid` holding a pid that has exited, and what the run of task 1
writes up to and including the step: `marker` is `.run/done/1`, or
`.run/dead/1.md` with the reason `verify_red`; `event` adds the `done` or
`dead` line; `commit` adds the ticked checkbox and commits everything.

#### Scenario: Run finishes an ended task
- **WHEN** a test makes a crash after the row's step and runs `run` with `1` and `1` from the checkout
- **THEN** a done task gives `Task 1 of 001-a done\n` and a dead one fails as `run failed: task 1 of 001-a died: verify_red`; `.run/events/1.jsonl` holds one `started` line and one line of the ending's type; the branch `osq/001-a` gained the row's number of commits; the worktree's git status is empty; `.run/running/1.pid`, `.run/output/1.jsonl` and `.run/regressed/` do not exist; after a done task `src/a.txt` exists and `tasks.md` reads `- [x] 1. When run, it works`; and after a dead task whose step is not `commit`, `src/a.txt` is gone and `.run/dead/1.patch` holds `+a`:

| Marker | Step | New commits |
|---|---|---|
| done | `marker` | 1 |
| done | `event` | 1 |
| done | `commit` | 0 |
| dead | `marker` | 1 |
| dead | `event` | 1 |
| dead | `commit` | 0 |

#### Scenario: Reaction finishes an ended task
- **WHEN** a test makes each row of "Run finishes an ended task" and calls `RunFeature`'s `react` with the checkout's root and the worktree's change folder for a `lock_reaped` event with the reason `timeout` and the lock's pid and start time
- **THEN** it gives empty output for every row, and everything the row expects of the files and the branch holds

#### Scenario: Refused recovery commit lets go of the lock
- **WHEN** a test makes a crash after `marker` of a done task with an executable `.git/hooks/pre-commit` in the repository that prints `refused by hook` and exits 1, and calls `react` as "Reaction finishes an ended task" does
- **THEN** it fails with a message that starts with `task 1 of 001-a is done, but osq could not commit it: ` after `run failed: `, `.run/regressed/change.md` names `commit_failed`, and the lock is gone
