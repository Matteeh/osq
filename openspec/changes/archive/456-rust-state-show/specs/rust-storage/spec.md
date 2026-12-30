# Spec Delta: rust-storage

## ADDED Requirements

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
| `Regressed(&str)`, the task or `change` | `.run/regressed/<target>.md` |
| `Result(&str)`, the task | `.run/results/<task>.md` |
| `Rejection` | `.run/rejected.md` |
| `PlanLog` | `.run/plan.jsonl` |

- `ChangeState::has(&self, record: StateRecord<'_>) -> bool` gives whether the record exists.
- `ChangeState::read(&self, record: StateRecord<'_>) -> Option<String>` gives its text unchanged, and none when it is missing or not UTF-8.
- `ChangeState::done_tasks(&self) -> Vec<String>` gives the names in `.run/done/` in byte order.
- `ChangeState::has_halt(&self) -> bool` gives whether `.run/dead/` or `.run/regressed/` holds a name that ends in `.md`.
- `StateRecord::path_in(self, change: &str) -> String` gives the record's path for the change folder `change`, for reading it from another branch while records are in git.

None of them writes anything.

#### Scenario: One record at a time
- **WHEN** a test writes the file of one row, with task `2`, or `change` for `Regressed`, and the text ` text` with a newline, and asks for every record of the table
- **THEN** only the row's record exists, its text is what was written, and `path_in` of `a/001-b` is `a/001-b/` and the row's file. With the one byte `0xff` as content the record exists and has no text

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

### Requirement: Change event streams
`ChangeState` SHALL give the text of a change's event streams:

- `events(&self, stream: EventStream<'_>) -> Option<String>` gives one stream's text, and none when it is missing or not UTF-8.
- `event_streams(&self) -> Vec<(String, String)>` gives the name and text of every `.run/events/<name>.jsonl` that is UTF-8, in byte order of the names.

#### Scenario: Event streams of a change
- **WHEN** a test asks a change whose `.run/events/` holds `change.jsonl`, `10.jsonl`, `2.jsonl`, a `3.jsonl` that is not UTF-8 and `notes.txt`
- **THEN** `event_streams` gives `10`, `2` and `change` with their texts, `events` gives the texts of `Change` and `Task("2")` and none for `Task("3")` and `Planner`, and a folder that does not exist has no streams
