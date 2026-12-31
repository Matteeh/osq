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
| `Approver` | `.run/approver` |
| `ArchiveTried` | `.run/archive-tried` |
| `ArchivedSpecs` | `.run/archive-specs.json` |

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

### Requirement: Record writes
`ChangeState` SHALL write a record by its name:

- `write(&self, record: StateRecord<'_>, text: &str) -> io::Result<()>` replaces the record with `text` through `write_durable`, and creates its folder when it is missing.
- `write_with_event(&self, record, text, stream: EventStream<'_>, event: &Envelope) -> io::Result<()>` writes the record and then appends the event. When the record cannot be written, no event is appended.
- `reset_to_draft(&self) -> io::Result<()>` forgets everything osq recorded about the change except the `Manifest` and `PlanLog` records, so the change is a draft again. A change without records stays as it is.
- `remove(&self, record: StateRecord<'_>) -> io::Result<()>` removes the record. A missing record is an error.

#### Scenario: A record with its event
- **WHEN** a test writes `first` as the `Dead` record of task 2, and then `second` with a `dead` event for the stream of task 2, and does the second call again for a change where a folder is at the record's path
- **THEN** the first change's record is `second` and its stream holds the event's line, and the other change's call gives an error and its stream does not exist

#### Scenario: A draft again
- **WHEN** a test calls `reset_to_draft` for a change without records, then writes its `Manifest`, `PlanLog`, `Approval`, `StackedOn`, `Done("1")` and `Regressed("change")` records and one event, and calls it again
- **THEN** both calls succeed, and the change's `.run/` then holds only `manifest.json` and `plan.jsonl`, with their texts

#### Scenario: A removed record
- **WHEN** a test writes the `ArchiveTried` and `Base` records of a change, removes the first, and removes it again
- **THEN** the change no longer has `ArchiveTried` and still has `Base`, and the second call gives an error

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
- `ChangeState::has_output(&self, task: &str) -> bool` gives whether `.run/output/<task>.jsonl` exists.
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

### Requirement: Task locks
`ChangeState` SHALL say what runs in a change, and say it when a file cannot be
read. `StateFileError` holds the `file: PathBuf` and the `message: String` of
the operating system, displays as `<file>: <message>` and implements `Error`.
`TaskLock` holds `task: String`, `holder: Option<TaskHolder>` and
`started_at: i64`. Both are exported from the crate root and derive `Clone`,
`Debug`, `PartialEq` and `Eq`.

- `task_locks(&self) -> Result<Vec<TaskLock>, StateFileError>` gives one lock for each `Running` record, in byte order of the file names. `holder` is none when the text does not read, and `started_at` is then the time the record was written, in epoch milliseconds. A record that goes away meanwhile is left out.
- `process_records(&self) -> Result<Vec<(String, PathBuf)>, StateFileError>` gives the name each process record was written under, and its path, in the same order.
- `try_events(&self, stream: EventStream<'_>) -> Result<Option<String>, StateFileError>` gives a stream's text, and none when it is missing.

A change without the folder `.run/running/` has no locks and no process records.

#### Scenario: What runs in a change
- **WHEN** a test asks a change without records, and one that has the row's files in `.run/running/`, for its locks and process records
- **THEN** the first has none, and the second gives the locks and process records of the rows, in the order `1`, `10`, `2`, `3` and `1`, `2.verify`:

| File | Text | Gives |
|---|---|---|
| `1.pid` | `{"pid":12,"startedAt":-5}` | task `1`, pid 12, started at -5 |
| `10.pid` | `{"startedAt":5,"pid":13,"a":[1,2]}` | task `10`, pid 13, started at 5 |
| `2.pid` | `{"pid":12}` | task `2`, no holder, started when the file was written |
| `3.pid` | `{"pid":-1,"startedAt":5}` | task `3`, no holder, started when the file was written |
| `1.process.json` | `{}` | process record `1` |
| `2.verify.process.json` | `{}` | process record `2.verify` |
| `other` | empty | nothing |

#### Scenario: State that cannot be read
- **WHEN** a test asks for the locks and process records of a change whose `.run/running` is a file, for the locks of one whose `1.pid` holds the byte `0xff`, and for the events of task 1 and of the change where only `1.jsonl` exists and holds that byte
- **THEN** each gives an error that names the file and displays it with its message, except the change's events, which are none

### Requirement: Event files
`ChangeState` SHALL let a reader go on in an event file where it stopped:

- `event_file_names(&self) -> Vec<String>` gives the names of the files in `.run/events/` that end in `.jsonl`, in byte order. A folder is not one.
- `open_event_file(&self, name: &str) -> io::Result<EventFile>` opens one of them. `EventFile` is exported from the crate root.
- `EventFile::size(&self) -> u64` gives the size the file had when it was opened, `starts_line(&mut self, offset: u64) -> io::Result<bool>` whether `offset` is 0 or follows a newline, and `read_from(&mut self, offset: u64) -> io::Result<Vec<u8>>` every byte from `offset` on.

#### Scenario: An event file read on
- **WHEN** a test asks a change whose `.run/events/` holds `change.jsonl` with `one\ntwo\nth`, an empty `1.jsonl`, `notes.txt` and the folder `2.jsonl` for its event files, and reads `change.jsonl`
- **THEN** the names are `1.jsonl` and `change.jsonl`, the size is 10, the offsets 0, 4 and 8 start a line and 1 and 3 do not, 11 is an error, reading from 4 gives `two\nth` and from 0 the whole text, and opening `3.jsonl` is an error

### Requirement: Watched state
`ChangeState::watched_folder(&self) -> PathBuf` SHALL give `.run` in the change
folder, where every change of state changes a file. `is_state_bookkeeping(path:
&Path) -> bool` SHALL give whether `path` is named `delivery.lock` or is in or
under a folder `.run/delivered/` or `.run/output/`, so that its change means
nothing happened. It is exported from the crate root.

#### Scenario: Files a watcher passes over
- **WHEN** a test asks about the row's path in the watched folder of the change folder `a/001-b`, and about `a/001-b/output/2.jsonl` and `a/001-b/delivered/2`
- **THEN** the folder is `a/001-b/.run`, the answers are the rows', and the last two are not bookkeeping:

| Path | Bookkeeping |
|---|---|
| `delivery.lock` | yes |
| `delivered/inbox.json` | yes |
| `output/2.jsonl` | yes |
| `events/2.jsonl` | no |
| `done/2` | no |
| `running/2.pid` | no |
