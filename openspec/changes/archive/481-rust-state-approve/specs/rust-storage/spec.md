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

#### Scenario: A record with its event
- **WHEN** a test writes `first` as the `Dead` record of task 2, and then `second` with a `dead` event for the stream of task 2, and does the second call again for a change where a folder is at the record's path
- **THEN** the first change's record is `second` and its stream holds the event's line, and the other change's call gives an error and its stream does not exist

#### Scenario: A draft again
- **WHEN** a test calls `reset_to_draft` for a change without records, then writes its `Manifest`, `PlanLog`, `Approval`, `StackedOn`, `Done("1")` and `Regressed("change")` records and one event, and calls it again
- **THEN** both calls succeed, and the change's `.run/` then holds only `manifest.json` and `plan.jsonl`, with their texts
