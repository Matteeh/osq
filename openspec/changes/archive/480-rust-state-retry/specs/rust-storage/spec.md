# Spec Delta: rust-storage

## MODIFIED Requirements

### Requirement: Change records
`ChangeState` SHALL read each thing osq records about a change besides its
events by a name, so no other crate needs to know its file. `StateRecord` SHALL
be an enum exported from the crate root that derives `Clone`, `Copy`, `Debug`,
`PartialEq` and `Eq`:

| Record | File in the change folder |
|---|---|
| `Approval` | `.run/approved` |
| `Done(&str)`, the task | `.run/done/<task>` |
| `Running(&str)`, the task | `.run/running/<task>.pid` |
| `Dead(&str)`, the task | `.run/dead/<task>.md` |
| `DeadPatch(&str)`, the task | `.run/dead/<task>.patch` |
| `Regressed(&str)`, the task or `change` | `.run/regressed/<target>.md` |
| `Result(&str)`, the task | `.run/results/<task>.md` |
| `Rejection` | `.run/rejected.md` |
| `PlanLog` | `.run/plan.jsonl` |
| `PlanRun` | `.run/plan-run.md` |
| `Base` | `.run/base` |
| `RequirementsBase` | `.run/requirements-base` |
| `StackedOn` | `.run/stacked-on` |
| `Pause` | `.run/paused.md` |
| `Manifest` | `.run/manifest.json` |

- `ChangeState::has(&self, record: StateRecord<'_>) -> bool` gives whether the record exists.
- `ChangeState::read(&self, record: StateRecord<'_>) -> Option<String>` gives its text unchanged, and none when it is missing or not UTF-8.
- `ChangeState::done_tasks(&self) -> Vec<String>` gives the names in `.run/done/` in byte order.
- `ChangeState::has_halt(&self) -> bool` gives whether `.run/dead/` or `.run/regressed/` holds a name that ends in `.md`.
- `StateRecord::path_in(self, change: &str) -> String` gives the record's path for the change folder `change`, for finding it in git while records are in git.
- `StateRecord::path(self) -> String` gives the record's path in a change folder, for a message that names it.
- `StateRecord::at(path: &str) -> Option<StateRecord<'_>>` gives the record whose file is at `path` in a change folder, and none for any other file.
- `ChangeState::written_at(&self, record: StateRecord<'_>) -> Option<SystemTime>` gives when the record was last written, and none when it is missing.

None of them writes anything.

#### Scenario: One record at a time
- **WHEN** a test writes the file of one row, with task `2`, or `change` for `Regressed`, and the text ` text` with a newline, and asks for every record of the table
- **THEN** only the row's record exists, its text is what was written, `path` is the row's file, `path_in` of `a/001-b` is `a/001-b/` and the row's file, and `at` of the row's file is the record. With the one byte `0xff` as content the record exists and has no text

#### Scenario: Done tasks and halts
- **WHEN** a test asks a change with only the row's files under `.run/` for its done tasks and whether it has a halt
- **THEN** it gets the row's answers:

| Files | Done tasks | Halt |
|---|---|---|
| none | none | false |
| `done/2`, `done/10`, `done/1` | `1`, `10`, `2` | false |
| `dead/1.patch` | none | false |
| `dead/1.md` | none | true |
| `regressed/change.md` | none | true |

#### Scenario: Files that are no record
- **WHEN** a test asks `StateRecord::at` for `approved`, `.run/other`, `.run/dead/2.txt`, `.run/running/2.json` and `.run/events/2.jsonl`, and asks a change that has only the result of task 2 when the results of tasks 2 and 3 were written
- **THEN** none of the five is a record, the result of task 2 was written less than a minute ago, and the one of task 3 gives none

### Requirement: Event append
`ChangeState::append_event(&self, stream: EventStream<'_>, event: &Envelope)
-> io::Result<()>` SHALL append rust-core `event_line` of the event to the
stream's file under `.run/events/` through `append_line`, creating the folder
when it is missing. `EventStream` SHALL be `Change`, `Task(&str)` with the
task's number, or `Planner`.
`EventStream::of(target: &str) -> EventStream<'_>` gives `Change` for `change`
and `Task` of any other target.

#### Scenario: Events by stream
- **WHEN** a test appends two `rejected` events to the row's stream of a change with no `.run/` folder
- **THEN** the row's file under `.run/events/` holds both event lines in order, each followed by a newline:

| Stream | File |
|---|---|
| `Change`, which is `of("change")` | `change.jsonl` |
| `Task("12")`, which is `of("12")` | `12.jsonl` |
| `Planner` | `planner.jsonl` |

`EventStream::path_in(self, change: &str) -> String` SHALL give the stream's
path for the change folder `change`, for finding it in git while events are in
git.

#### Scenario: Where a stream is
- **WHEN** a test asks the streams `Change`, `Task("2")` and `Planner` for their path in `a/001-b`
- **THEN** it gets `a/001-b/.run/events/` and `change.jsonl`, `2.jsonl` and `planner.jsonl`

### Requirement: Task holds
A task SHALL be held by at most one run, through its `Running` record.
`TaskHolder` holds `pid: u32` and `started_at: i64`, in epoch milliseconds, and
the record's text is `{"pid":<pid>,"startedAt":<started_at>}`. `TaskHold` is
`Fresh`, `Adopted(i64)` or `Busy`. Both are exported from the crate root and
derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`.

- `ChangeState::hold_task(&self, task: &str, now_ms: i64) -> io::Result<TaskHold>` creates the record for this process and gives `Fresh`. When a record exists and can be adopted, it takes it over and gives `Adopted` with the earlier start time; of two processes that try, one gets it. Otherwise it gives `Busy` and changes nothing.
- `ChangeState::can_adopt_task(&self, task: &str) -> bool` gives whether the record names this process or one that no longer runs, and `.run/output/<task>.jsonl` exists.
- `ChangeState::task_holder(&self, task: &str) -> Option<TaskHolder>` gives the run the record names, and none when it is missing or does not read.
- `ChangeState::running_tasks(&self) -> Vec<String>` gives the names of the tasks that have a `Running` record, in byte order.
- `ChangeState::task_pid(&self, task: &str) -> Option<i64>` gives the number `pid` of a record that is a JSON object, whatever else it holds, as older records name it.
- `ChangeState::release_task(&self, task: &str)` removes the record. A missing record is no error.

#### Scenario: A task held once
- **WHEN** a test asks to hold task 2 at 7 of a change whose `Running` record is the row's, with the start time 5, and whose output exists as the row says
- **THEN** `can_adopt_task` is true for the adopted rows only, the hold is the row's, the holder afterwards is this process at 7, or the earlier one for `Busy`, no file ending in `.adopting` is left, and after two calls of `release_task` the record is gone. Holding a task whose name has 300 characters gives an error:

| Record names | Output | Hold |
|---|---|---|
| this process | yes | `Adopted(5)` |
| no running process | yes | `Adopted(5)` |
| no running process | no | `Busy` |
| the process 1 | yes | `Busy` |
| no record | no | `Fresh` |

#### Scenario: Holders that read
- **WHEN** a test asks for the holder of a task whose `Running` record is the row's text
- **THEN** it gets the row's holder, and `hold_task` gives `Busy`:

| Text | Holder |
|---|---|
| `{"pid":12,"startedAt":34}` | 12 at 34 |
| ` { "startedAt": 34, "pid": 12, "x": 1 }` and a newline | 12 at 34 |
| `{"pid":12}` | none |
| `{"startedAt":34}` | none |
| `{"pid":"12","startedAt":34}` | none |
| `12` | none |
| empty | none |

#### Scenario: Tasks that run
- **WHEN** a test asks a change without records for its running tasks, writes the row's `Running` records and the process record `2`, and asks for the running tasks and each task's pid
- **THEN** it first gets none, then `1`, `10`, `2` and `3`, and the row's pids. A task without a record has none:

| Task | Text | Pid |
|---|---|---|
| `1` | `{"pid":12}` | 12 |
| `10` | `{"pid":-1,"startedAt":5}` | -1 |
| `2` | `{"startedAt":5}` | none |
| `3` | `text` | none |

## ADDED Requirements

### Requirement: State copies
`ChangeState` SHALL copy some of a change's records and streams and put them
back, for a command that undoes its writes when git refuses its commit:

- `copy(&self, records: &[StateRecord<'_>], streams: &[EventStream<'_>]) -> StateCopy` copies each one as it is, a missing one as missing. `StateCopy` is exported from the crate root and derives `Clone`, `Debug`, `PartialEq` and `Eq`.
- `put_back(&self, copy: &StateCopy)` makes each of them what it was, and removes those that were missing. It goes on past one it cannot write.

#### Scenario: Records put back
- **WHEN** a test copies the `Regressed("change")` and `Regressed("change.1")` records and the stream `Change` of a change that has a halt and one event, or neither, then writes another halt, keeps it as attempt 1 with an event, and puts the copy back
- **THEN** the halt and the stream are what they were, `last_kept` of the halt is 0, and a new copy equals the first
