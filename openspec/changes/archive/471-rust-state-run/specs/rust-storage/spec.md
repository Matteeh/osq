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

### Requirement: Change state paths
The storage kernel SHALL say which paths of a change folder are osq's own, so
no other crate needs the name of the folder that holds them:

- `is_state_path(path: &str) -> bool`, exported from the crate root, takes a path relative to a change folder, with `/`. It gives whether the first part of the path is `.run`.

#### Scenario: State paths of a change
- **WHEN** a test asks `is_state_path` about the row's path
- **THEN** it gets the row's answer:

| Path | State |
|---|---|
| `.run` | true |
| `.run/approved` | true |
| `.run/events/1.jsonl` | true |
| `proposal.md` | false |
| `adr/.run/notes.md` | false |
| `.running` | false |
| empty | false |

### Requirement: Event append
`ChangeState::append_event(&self, stream: EventStream<'_>, event: &Envelope)
-> io::Result<()>` SHALL append rust-core `event_line` of the event to the
stream's file under `.run/events/` through `append_line`, creating the folder
when it is missing. `EventStream` SHALL be `Change`, `Task(&str)` with the
task's number, or `Planner`.

#### Scenario: Events by stream
- **WHEN** a test appends two `rejected` events to the row's stream of a change with no `.run/` folder
- **THEN** the row's file under `.run/events/` holds both event lines in order, each followed by a newline:

| Stream | File |
|---|---|
| `Change` | `change.jsonl` |
| `Task("12")` | `12.jsonl` |
| `Planner` | `planner.jsonl` |

`EventStream::path_in(self, change: &str) -> String` SHALL give the stream's
path for the change folder `change`, for finding it in git while events are in
git.

#### Scenario: Where a stream is
- **WHEN** a test asks the streams `Change`, `Task("2")` and `Planner` for their path in `a/001-b`
- **THEN** it gets `a/001-b/.run/events/` and `change.jsonl`, `2.jsonl` and `planner.jsonl`

## ADDED Requirements

### Requirement: Record writes
`ChangeState` SHALL write a record by its name:

- `write(&self, record: StateRecord<'_>, text: &str) -> io::Result<()>` replaces the record with `text` through `write_durable`, and creates its folder when it is missing.
- `write_with_event(&self, record, text, stream: EventStream<'_>, event: &Envelope) -> io::Result<()>` writes the record and then appends the event. When the record cannot be written, no event is appended.

#### Scenario: A record with its event
- **WHEN** a test writes `first` as the `Dead` record of task 2, and then `second` with a `dead` event for the stream of task 2, and does the second call again for a change where a folder is at the record's path
- **THEN** the first change's record is `second` and its stream holds the event's line, and the other change's call gives an error and its stream does not exist

### Requirement: Kept attempts
`ChangeState` SHALL keep the records of an ended attempt beside the next one's:

- `last_kept(&self, record: StateRecord<'_>) -> u64` gives the highest attempt number a kept file of the record has, and zero when there is none. The number of an attempt is written before the record's suffix, as in `.run/dead/2.1.md`, `.run/dead/2.1.patch` and `.run/done/2.1`.
- `keep(&self, records: &[StateRecord<'_>], attempt: u64, stream: EventStream<'_>, event: &Envelope) -> io::Result<Vec<String>>` renames each of `records` the change has to its name for `attempt`, then appends the event, and gives the kept files' paths in the change folder.

#### Scenario: An attempt kept
- **WHEN** a test, for each row's record, writes it and keeps it together with a missing `Result("2")` as the attempts 9, 10 and 11
- **THEN** `last_kept` gives 0 before the first and then the last attempt's number, each call gives one path, the last path is the row's, the change does not have the record, and the stream holds three events. The files `2.7.1.md`, `22.7.md` and `2.x.md` in `.run/dead/` are no attempt of task 2:

| Record | Last path |
|---|---|
| `Dead("2")` | `.run/dead/2.11.md` |
| `DeadPatch("2")` | `.run/dead/2.11.patch` |
| `Regressed("2")` | `.run/regressed/2.11.md` |
| `Done("2")` | `.run/done/2.11` |

### Requirement: Task holds
A task SHALL be held by at most one run, through its `Running` record.
`TaskHolder` holds `pid: u32` and `started_at: i64`, in epoch milliseconds, and
the record's text is `{"pid":<pid>,"startedAt":<started_at>}`. `TaskHold` is
`Fresh`, `Adopted(i64)` or `Busy`. Both are exported from the crate root and
derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`.

- `ChangeState::hold_task(&self, task: &str, now_ms: i64) -> io::Result<TaskHold>` creates the record for this process and gives `Fresh`. When a record exists and can be adopted, it takes it over and gives `Adopted` with the earlier start time; of two processes that try, one gets it. Otherwise it gives `Busy` and changes nothing.
- `ChangeState::can_adopt_task(&self, task: &str) -> bool` gives whether the record names this process or one that no longer runs, and `.run/output/<task>.jsonl` exists.
- `ChangeState::task_holder(&self, task: &str) -> Option<TaskHolder>` gives the run the record names, and none when it is missing or does not read.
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

### Requirement: Run working files
The files a run works with SHALL stay plain files that git ignores (ADR 035
section 2). `ChangeState` gives their places and creates nothing:

- `log_folder(&self) -> PathBuf` gives `.run/logs`.
- `output_folder(&self) -> PathBuf` gives `.run/output`.
- `process_record(&self, name: &str) -> PathBuf` gives `.run/running/<name>.process.json`.

#### Scenario: Working files of a run
- **WHEN** a test asks a change for its log folder, its output folder and the process record `2.verify`
- **THEN** it gets `.run/logs`, `.run/output` and `.run/running/2.verify.process.json` in the change folder

### Requirement: Change logs
`ChangeState::write_log(&self, target: &str, output: &str) -> io::Result<String>`
SHALL write `output` to `.run/logs/<target>-<n>.log` and give that path, where
`<n>` is one more than the number of files called `<target>-<digits>.log`. It
creates the folder, and a `.gitignore` holding `*` and a newline when there is
none.

#### Scenario: Logs that count up
- **WHEN** a test writes a log for `2` and one for `change`, puts the files `2-x.log`, `2-.log`, `2-5.txt` and `12-1.log` and a folder `2-9.log` beside them, and writes another log for `2`. It then writes `mine` to `.gitignore` and writes a third log for `2`
- **THEN** the logs of `2` are `2-1.log`, `2-2.log` and `2-3.log`, the one of `change` is `change-1.log`, each holds its output, and `.gitignore` first holds `*` and then stays `mine`
