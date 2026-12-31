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
| `Regressed(&str)`, the task or `change` | `.run/regressed/<target>.md` |
| `Result(&str)`, the task | `.run/results/<task>.md` |
| `Rejection` | `.run/rejected.md` |
| `PlanLog` | `.run/plan.jsonl` |
| `PlanRun` | `.run/plan-run.md` |
| `Base` | `.run/base` |
| `RequirementsBase` | `.run/requirements-base` |
| `StackedOn` | `.run/stacked-on` |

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

## ADDED Requirements

### Requirement: Change state paths
The storage kernel SHALL say which paths of a change folder are osq's own, so
no other crate needs the name of the folder that holds them:

- `is_state_path(path: &str) -> bool`, exported from the crate root, takes a path relative to a change folder, with `/`. It gives whether the first part of the path is `.run`.
- `ChangeState::log_folder(&self) -> PathBuf` gives the change's `.run/logs`, which git ignores. It creates nothing.

#### Scenario: State paths of a change
- **WHEN** a test asks `is_state_path` about the row's path
- **THEN** it gets the row's answer, and the log folder of the change `changes/001-a` is `changes/001-a/.run/logs`:

| Path | State |
|---|---|
| `.run` | true |
| `.run/approved` | true |
| `.run/events/1.jsonl` | true |
| `proposal.md` | false |
| `adr/.run/notes.md` | false |
| `.running` | false |
| empty | false |

### Requirement: Autopilot stop removal
`remove_autopilot_stop(project_root: &Path) -> io::Result<()>`, exported from
the crate root, SHALL remove `openspec/.run/autopilot-stop.md`. A missing file
is no error, and any other error is given to the caller.

#### Scenario: A removed autopilot stop
- **WHEN** a test removes the stop of a project that has one, removes it again, and then puts a folder in its place and removes it a third time
- **THEN** the file is gone after the first call, the second gives no error, and the third gives an error
