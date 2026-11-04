## ADDED Requirements

### Requirement: Pass changes
`pass_changes(root: &Path, config: &Config) -> Result<PassChanges, PassError>`
in `osq-kernel-loop` SHALL read the changes a pass works on from every tree
that holds them: the entries rust-loop "Delivered changes" lists for a root
and a config it reads, the root's own `list_changes` with git off, and the
worktrees' `list_tree_changes` with git on. It SHALL give each active
change its state and the changes to start by the rules of rust-loop "Active
schedule", over those entries instead of `list_changes` alone, so a change
approved into its worktree is seen. `active_schedule` keeps its
behaviour.

`PassChanges` SHALL hold `changes: Vec<PassChange>`, one per active change
in listing order, and `start: Vec<String>`, the ids core's `schedule`
starts. A `PassChange` SHALL hold the change's `id`, its `folder`, the
`path` of its change folder in the tree that holds it, its `ActiveState`,
and `next_task: Option<String>` as rust-loop "Next task" gives it.

A failing worktree listing SHALL give `PassError::Vcs` holding the
`VcsError`, and an error reading a change `PassError::Read` holding the
`LoopError`. `PassError` SHALL also have `Config`, holding the
`ConfigError` of a refused `osq.toml`, and `Io { file, message }` for a
file the pass could not write. Each displays as the error or message it
holds.

#### Scenario: Changes across trees
- **WHEN** a test builds a git repository whose checkout holds active `001-a`, unapproved, and an osq worktree on `osq/002-b` holding approved `002-b` with `.run/done/1` and two tasks, and runs `pass_changes` with the default config
- **THEN** the changes are `001-a` with state `needs approval` and no next task, then `002-b` with state `running`, next task `2`, and a `path` inside the worktree, and `start` is empty

#### Scenario: Changes with git off
- **WHEN** a test runs `pass_changes` on a copy of `crates/kernel/loop/tests/fixtures/repo/` that is no git repository
- **THEN** the ids, folders and states equal those `active_schedule` gives for that copy, and `start` is `006`, `009`

### Requirement: Next task
A change's next task SHALL be the id of its first task, in `TaskId` order,
that is not `done`, and none when every task is done. It SHALL be none
also when the change is not approved, when the snapshot's status is
`Regressed` or `Dead`, or when any task has a dead marker, a regressed
marker or a running lock, since those wait for a human, a retry or the
supervisor.

#### Scenario: Next task by markers
- **WHEN** a test reads the next task of an approved change with tasks `1`, `2` and `3` and the row's markers
- **THEN** it is the row's:

| Markers | Next task |
|---|---|
| none | `1` |
| `.run/done/1` | `2` |
| `.run/done/1`, `.run/done/2`, `.run/done/3` | none |
| `.run/done/1`, `.run/dead/2.md` | none |
| `.run/regressed/change.md` | none |
| `.run/done/1`, `.run/running/2.pid` | none |

### Requirement: Pass holds
`read_holds(root: &Path, changes: &[PassChange], now_ms: i64) -> Holds`
in `osq-kernel-loop` SHALL read the conditions that hold starts into one
value, as ADR 031 section 2 says. `Holds` SHALL hold `pause:
Option<HeldPause>`, the first change in listing order whose rust-storage
`read_usage_pause` gives a record whose `until`, read with
`timestamp_ms`, is after `now_ms`, with that change's `folder`, the
record's `task` and its `until`; and `autopilot_stop:
Option<AutopilotStop>`, what rust-storage `read_autopilot_stop` gives.
`Holds::starts_held(&self) -> bool` SHALL be true exactly when `pause` is
some. The autopilot stop holds only autopilot's own reactions, a later
item, so it never holds a start.

#### Scenario: Holds by records
- **WHEN** a test writes the row's records into a root with active `001-a` and `002-b`, and reads the holds at `2026-11-04T10:00:00.000Z`
- **THEN** `pause`, `autopilot_stop` and `starts_held` are the row's:

| Records | Pause | Autopilot stop | Starts held |
|---|---|---|---|
| none | none | none | no |
| `002-b/.run/paused.md` with task `1`, until `2026-11-04T11:00:00.000Z`, source `harness` | `002-b`, task `1`, until `2026-11-04T11:00:00.000Z` | none | yes |
| `001-a/.run/paused.md` with task `1`, until `2026-11-04T09:00:00.000Z`, source `harness` | none | none | no |
| `openspec/.run/autopilot-stop.md` with reason `halted`, item `x` | none | some, reason `halted` | no |

### Requirement: Pass conflicts
`find_conflicts(root: &Path, config: &Config, changes: &[PassChange], now_ms:
i64) -> Result<Vec<Conflict>, PassError>` in `osq-kernel-loop` SHALL trial-merge
each running change, as ADR 031 section 4 says, writing no branch, index or
worktree. With git off it SHALL give none. With git on, for each running
change in listing order, which is land order, whose branch `osq/<folder>`
names a commit by rust-vcs `commit_of`, it SHALL call rust-vcs
`trial_merge` with that branch as `ours` and, as `theirs`, first the
default branch, as rust-run "Run sync" names it, then the branch of each
running change before it in listing order that names a commit. Each
non-empty result SHALL be a `Conflict` holding the later change's
`folder`, `against`, the other branch's name, and `paths`, the conflicted
paths, since the later change yields.

For each `Conflict`, it SHALL append one line, an `Event::ConflictFound`
with `against` and `paths`, timestamped `now_ms` in the fixed form
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, to the change's
`.run/events/change.jsonl`, unless the last `conflict_found` line of that
file has the same `against` and `paths`, so a conflict that stays is
recorded once. A git error SHALL give `PassError::Vcs`, and a failing
append `PassError::Io` with the file and the error's text.

#### Scenario: Conflicts found by trial merge
- **WHEN** a test builds a git repository whose `main` holds `src/a.txt`, with osq worktrees for running `001-a` and `002-b`, each committing the row's change, and runs `find_conflicts` twice
- **THEN** the conflicts are the row's, each `change.jsonl` gains the row's `conflict_found` lines only on the first run, and HEAD, the index, `git status` and every branch tip are as before:

| `main` after branching | `001-a` commits | `002-b` commits | Conflicts |
|---|---|---|---|
| nothing | `src/b.txt` | `src/c.txt` | none |
| `src/a.txt` holding `main` | `src/a.txt` holding `one` | `src/c.txt` | `001-a` against `main`: `src/a.txt` |
| nothing | `src/a.txt` holding `one` | `src/a.txt` holding `two` | `002-b` against `osq/001-a`: `src/a.txt` |

#### Scenario: Conflicts with git off
- **WHEN** a test runs `find_conflicts` on a root that is no git repository, with one running change
- **THEN** it gives no conflict and writes nothing

### Requirement: Lanes
A lane SHALL be one OS thread per running change, named
`osq-lane-<folder>`, as ADR 032 section 1 says. It builds its own features
by calling the loop's `Registry`, a `fn() -> Vec<Box<dyn Feature>>`, on its
thread, and runs the change's commands through `run_command`, one at a
time. Each command is the invocation of `run` with the change's id and its
next task, at the loop's root. `LaneMode::OneTask` SHALL run one command.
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
   config with rust-config `load_config`, the changes with `pass_changes`,
   and the conflicts with `find_conflicts` at `now_ms`.
2. Holds: `read_holds` at `now_ms`.
3. Schedule: unless the holds hold starts, for each change in listing order
   whose id is in `start` or whose state is `Running`, which has a next
   task and no live lane, try its change lock with rust-loop "Change lock"
   `WhenBusy::Skip` and a `command` holder of this process. A `Skipped`
   lock leaves the change for the next pass and never waits; a held lock is
   dropped at once and a lane starts for the change, so the lane's commands
   take the lock themselves.
4. Deliver: deliver new events for the root as rust-loop "Event delivery"
   says, with the registry's features.

The fifth step, waiting, belongs to the caller. `PassReport` SHALL hold
`steps`, the `PassStep`s run in order, `Housekeeping`, `Holds`, `Schedule`
and `Deliver`; the `holds`; the `conflicts`; `started`, the folders whose
lanes started; `busy`, the folders left for a held lock; `lanes`, the
reports taken in housekeeping; and the delivery `failures` and `warnings`.
`Loop::wait_lanes(&mut self, timeout: Duration) -> bool` SHALL wait until
every live lane has sent its report, keeping the reports for the next
pass, and give whether all did before `timeout`.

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

### Requirement: Loop dependencies
The loop kernel SHALL depend on no feature crate, as ADR 031 section 1
says: no `[dependencies]` or `[dev-dependencies]` entry of
`crates/kernel/loop/Cargo.toml` names a package whose name starts with
`osq-feature-`.

#### Scenario: Loop crate depends on no feature
- **WHEN** a test reads `crates/kernel/loop/Cargo.toml`
- **THEN** it has a `[dependencies]` table, and no entry of it or of `[dev-dependencies]` starts with `osq-feature-`
