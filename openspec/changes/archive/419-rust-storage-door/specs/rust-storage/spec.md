## ADDED Requirements

### Requirement: Change state
`ChangeState` in `osq-kernel-storage` SHALL be the value through which other
crates reach what osq records about one change, so that only the storage
kernel knows which files hold it (ADR 034 section 4). It SHALL be exported
from the crate root, show no path, and derive `Clone`, `Debug`, `PartialEq`
and `Eq`.

- `ChangeState::new(project: &Path, change: &str)` names the change whose
  folder is called `change` in `project`: `openspec/changes/<change>`, or
  `openspec/changes/archive/<change>` when only that one is a folder.
- `ChangeState::at(folder: &Path)` names the change whose folder a listing or
  a reaction already gave.
- `is_approved(&self) -> bool` gives whether `.run/approved` exists for it.

None of them writes anything.

#### Scenario: The change a state names
- **WHEN** `ChangeState::new` gets a scratch project and `001-a`, with the row's files under `openspec/changes/`
- **THEN** it equals `ChangeState::at` of the row's folder under `openspec/changes/`, and `is_approved` gives the row's answer:

| Files | Folder | Approved |
|---|---|---|
| `001-a/.run/approved` | `001-a` | true |
| `001-a/proposal.md` | `001-a` | false |
| `archive/001-a/.run/approved` | `archive/001-a` | true |
| `001-a/proposal.md`, `archive/001-a/.run/approved` | `001-a` | false |
| none | `001-a` | false |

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

### Requirement: Marker with event
`ChangeState::write_marker(&self, marker: Marker<'_>, stream: EventStream<'_>,
event: &Envelope) -> io::Result<()>` SHALL write a marker and then append the
event that belongs to it, in one call, so that one transaction can take its
place when the state is in a database. `Marker::PlanRun(&PlanRunRecord)`
SHALL write what rust-storage "Plan run record" `write_plan_run` writes. When
the marker cannot be written it SHALL return that error and append nothing.

#### Scenario: Marker and its event
- **WHEN** a test writes a `PlanRun` marker with a `rejected` event for the stream `Change`
- **THEN** `.run/plan-run.md` holds the bytes `write_plan_run` writes for the same record, and `.run/events/change.jsonl` holds the event's line

#### Scenario: Marker that cannot be written
- **WHEN** `.run/plan-run.md` is a folder and a test writes a `PlanRun` marker with an event
- **THEN** it gives an error, and there is no `.run/events` folder

### Requirement: Delivery cursors
`ChangeState::read_cursor(&self, feature: &str) -> Result<DeliveryCursor,
CursorError>` and `write_cursor(&self, feature: &str, cursor: &DeliveryCursor)
-> io::Result<()>` SHALL keep a feature's place in the change's event files in
`.run/delivered/<feature>`: one JSON object from each event file's name to its
byte offset, compact, keys sorted, followed by `\n`, written through
`write_durable`, creating the folder when it is missing.

`DeliveryCursor::position(&self, stream: &str) -> u64` gives the place in one
event file, 0 for one it does not hold, and `move_to(&mut self, stream: &str,
position: u64)` moves it. A missing cursor file SHALL read as the default
cursor. A file that cannot be read, or that is not an object of non-negative
integers, SHALL be a `CursorError`, displayed as
`cursor .run/delivered/<feature> is not valid`.

#### Scenario: Cursor round trip
- **WHEN** a test reads the cursor `seen` of a change without one, moves `change.jsonl` to 12, `1.jsonl` to 3 and `change.jsonl` to 20, and writes it
- **THEN** the first read gives the default cursor, whose position in `change.jsonl` is 0, `.run/delivered/seen` holds `{"1.jsonl":3,"change.jsonl":20}\n`, and reading it again gives an equal cursor

#### Scenario: Cursors that do not read
- **WHEN** `.run/delivered/<name>` is the row's entry and `read_cursor` reads it
- **THEN** it gives an error displayed as `cursor .run/delivered/<name> is not valid`:

| Name | Entry |
|---|---|
| `list` | a file holding `[1]\n` |
| `negative` | a file holding `{"1.jsonl":-1}\n` |
| `word` | a file holding `x` |
| `folder` | a folder |

### Requirement: Change lock file
`ChangeState::open_lock(&self) -> io::Result<ChangeLockFile>` SHALL open
`.run/delivery.lock` for the change without truncating it, creating it, the
`.run/` folder and the `.run/.gitignore` of rust-loop "Bookkeeping out of
git" when they are missing. rust-loop "Change lock" decides who waits and who
is refused; storage only holds the file.

- `ChangeLockFile::try_hold(&mut self, holder: &str) -> io::Result<bool>` SHALL
  try once to take the exclusive lock with std `File::try_lock`. When it is
  free it SHALL replace the file's text with `holder` and give `true`. When
  another handle holds it, it SHALL give `false` and change nothing.
- `ChangeLockFile::holder(&mut self) -> Option<String>` SHALL give the file's
  text, or nothing when it cannot be read.

Dropping a `ChangeLockFile` SHALL free the lock.

#### Scenario: One holder at a time
- **WHEN** a test opens a change's lock twice, holds it with `a longer record\n` through the first handle, tries `b\n` through the second, drops the first and tries again
- **THEN** the first handle's `holder` is empty before it holds the lock, the second handle's first try gives `false` while its `holder` gives `a longer record\n`, and its next try gives `true` and leaves the file holding exactly `b\n`

#### Scenario: Ignore rules beside the lock
- **WHEN** a test opens the lock of a change with no `.run/` folder, writes `mine\n` to `.run/.gitignore` and opens the lock again
- **THEN** after the first opening that file holds `/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n`, and after the second it still holds `mine\n`

#### Scenario: Locks that do not open
- **WHEN** `.run/delivery.lock` is a folder and a test opens the change's lock
- **THEN** it gives an error
