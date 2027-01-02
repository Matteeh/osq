# rust-storage Specification

## Purpose
The storage kernel of the Rust rewrite of osq: it reads a project's change
folders, `.run` markers and event files as they are on disk into typed
snapshots, folding events with rust-core, and builds the SQLite read model
features read through. The files are the truth; the database is a cache that
can be deleted and rebuilt.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/storage/** -->
The rust-storage capability SHALL own the `osq-kernel-storage` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Storage crate ownership
- **WHEN** file ownership is resolved for the change listing, the snapshot reader or the read model
- **THEN** system maps `crates/kernel/storage/**` to rust-storage

### Requirement: Change listing
`list_changes(project_root)` SHALL return every change folder under
`openspec/changes/`: active folders directly in it, then `archive/`, then
`rejected/`, each with its `Location`. Only directories count, a name starting
with `_` or `.` never does, and `archive` and `rejected` are not active
changes. Within a location, folders sort by their leading number, then by name.

#### Scenario: Fixture project listing
- **WHEN** `list_changes` reads `crates/kernel/storage/tests/fixtures/project`
- **THEN** it returns exactly these entries, in this order:

| Folder | Location |
|---|---|
| `003-beta` | active |
| `001-alpha` | archived |
| `002-plain` | archived |
| `010-late` | archived |
| `004-gamma` | rejected |

#### Scenario: Missing changes folder
- **WHEN** `list_changes` reads a project with no `openspec/changes/` folder
- **THEN** it returns no entries and no error

### Requirement: Change snapshot
`read_change(entry)` SHALL read one change folder into a `ChangeSnapshot`:
its id (the folder's leading digits), folder and location; its proposal
title and `## Goal` text; its planner; its `approved` marker, `approvedAt`
and archive time; its task files with titles, `done/<n>` markers and started
counts; the `ChangeState` folded with `apply` over its event files; its
`ChangeStatus`; and the facts the read model tables need.

#### Scenario: Archived change snapshot
- **WHEN** `read_change` reads the fixture change `001-alpha`
- **THEN** the snapshot holds:

| Field | Value |
|---|---|
| id | `001` |
| title | `Alpha` |
| goal | `Ship alpha.` |
| planner | `opus` |
| approved | true |
| task ids, in order | `1`, `2`, `10` |
| task titles | `When one, first`, `When two, second`, `When ten, tenth` |
| done markers | `1`, `2` |
| started counts | `1`: 1, `2`: 2, `10`: 0 |
| folded task statuses | `1`: `Done`, `2`: `Done`, `10`: `Pending` |
| change record | archived at `openspec/changes/archive/001-alpha` |
| status | `Archived` |
| `approvedAt` | `2026-10-01T10:00:00.000Z` |
| archive time | `2026-10-01T10:30:00.500Z` |
| manual retries (halts) | 1 |
| reported cost | 0.75 |
| dead attempts | task `2`, reason `verify_red` |

#### Scenario: Active change snapshot
- **WHEN** `read_change` reads the fixture change `003-beta`
- **THEN** its id is `003`, its title is `Beta`, it is not approved, its one task `1` is titled `When beta, waits` and folds to `Pending`, and its status is `Unapproved`

### Requirement: Text fields
Storage SHALL read Markdown files only as far as its tables need, with
TypeScript's rules, splitting frontmatter with rust-specs
`parse_frontmatter`: `frontmatter_string` gives a top-level frontmatter
key's string value, `markdown_body` the text after the frontmatter,
`goal_section` the trimmed text after the first `## Goal` heading up to the
next line that starts with `##` and a space, and `timestamp_ms` the epoch
milliseconds of a `YYYY-MM-DDTHH:MM:SS.mmmZ` timestamp, the only form osq
writes. A document whose frontmatter `parse_frontmatter` refuses reads as
having no frontmatter, with its whole text as its body. For frontmatter
that is YAML but not a mapping this departs from TypeScript, which gives
the text after it, as rust-specs "Frontmatter" departs; no archived
document has one.

#### Scenario: Frontmatter and body
- **WHEN** each text below is read
- **THEN** the frontmatter `title` and the body are as given:

| Text | `title` | Body |
|---|---|---|
| `---\ntitle: "  Alpha  "\n---\nbody` | `  Alpha  ` | `body` |
| `---\ntitle: 12\n---\nbody` | none | `body` |
| `---\ntitle: yes\n---\n` | `yes` | empty |
| `---\r\ntitle: x\r\n---\r\nrest` | `x` | `rest` |
| `no frontmatter` | none | `no frontmatter` |
| `---\ntitle: [unclosed\n---\nbody` | none | the whole text |

#### Scenario: Frontmatter the specs kernel refuses
- **WHEN** each text below is read
- **THEN** the frontmatter `title` and the body are as given:

| Text | `title` | Body |
|---|---|---|
| `---\n- a\n---\nbody` | none | the whole text |
| `---\ntitle: a\nb: : :\n---\nbody` | none | the whole text |

#### Scenario: Goal section
- **WHEN** the Goal section of each body below is read
- **THEN** it is as given:

| Body | Goal |
|---|---|
| `## Goal\n\nShip it.\n\n## Verify\nx` | `Ship it.` |
| `## goal  \nLower case.` | `Lower case.` |
| `## Goal\n### Sub\ntext\n## Next` | `### Sub\ntext` |
| `## Goal\nA\n##Tight\nB\n## Next` | `A\n##Tight\nB` |
| `Intro\n### Goal\nDeep.\n## Next` | `Deep.` |
| `## Goal\n## Verify\nx` | `## Verify\nx` |
| `## Goals\nNot it.\n` | none |

#### Scenario: Timestamps
- **WHEN** each text below is read as a timestamp
- **THEN** its epoch milliseconds are as given:

| Text | Milliseconds |
|---|---|
| `2026-10-01T10:30:00.500Z` | 1790850600500 |
| `1970-01-01T00:00:00.000Z` | 0 |
| `2024-02-29T23:59:59.999Z` | 1709251199999 |
| `2026-10-01 10:30:00Z` | none |
| `2026-13-01T00:00:00.000Z` | none |
| `2026-10-01T10:30:00Z` | none |

### Requirement: Event file errors
Storage SHALL read every events file whose name rust-core's
`Stream::from_file_name` knows, skip only blank lines, and fail on any other
line rust-core's `parse_event_line` refuses with a `StorageError` naming the
file, the 1-based line number and the `EventError`. It SHALL never skip a
malformed line.

#### Scenario: Malformed event line
- **WHEN** `read_change` reads the fixture change `crates/kernel/storage/tests/fixtures/broken/openspec/changes/001-broken`, whose `.run/events/1.jsonl` holds a valid line, a blank line and then `{not json`
- **THEN** it fails with an error naming `1.jsonl`, line 3 and `NotJson`

#### Scenario: Blank lines are allowed
- **WHEN** `read_change` reads the fixture change `001-alpha`, whose `.run/events/2.jsonl` holds a blank line between two events
- **THEN** it succeeds and task `2` has 2 started events

### Requirement: Archived location wins
A change under `archive/` SHALL have the status `Archived` and a change under
`rejected/` the status `Rejected`, whatever its markers or folded events say.
Only an active change SHALL take its status from rust-core's
`change_status`, with `approved` true when `.run/approved` exists.

#### Scenario: Stale markers in an archived change
- **WHEN** `read_change` reads the fixture change `010-late`, which holds `.run/running`, `.run/regressed` and a task stream that ends in `dead`, and has no `change.jsonl`
- **THEN** its status is `Archived`

#### Scenario: Rejected change
- **WHEN** `read_change` reads the fixture change `004-gamma`
- **THEN** its status is `Rejected`

### Requirement: Read model tables
`write_read_model(db_path, snapshots)` SHALL write a SQLite database holding
the tables `changes`, `tasks` and `dead_attempts`, the nine tables of "Event
table columns", the two of "File table columns" and the two of "Spec table
columns", created with untyped columns named as TypeScript's `osq query`
names them. `changes`, `tasks`, `dead_attempts`, `disclosures` and
`requirements` SHALL hold rows of archived snapshots in the given order; a
rejected snapshot adds rows to `notices` only. `build_read_model(project_root,
db_path)` SHALL first read the trial labels, the archived and rejected
changes with `read_history`, the manual edit records, and the ownership
rust-specs `read_capability_ownership` reads from `openspec/specs/`. It SHALL
then, in one `replace_read_model` transaction, write the changes, fill the
labels, add the manual edit records, and fill `task_outcomes` with the rows
`write_task_outcomes` writes. A column that holds a rust-core reason or
outcome SHALL hold its `as_str` text.

#### Scenario: Columns of the changes table
- **WHEN** the `changes` row of an archived change is written
- **THEN** each column holds:

| Column | Value |
|---|---|
| `id` | the folder's leading digits, as text |
| `folder` | the folder name |
| `title` | `proposal.md` frontmatter `title` when it is a string, trimmed; null when empty |
| `archived_on` | the UTC day `YYYY-MM-DD` of the last `archived` event in `change.jsonl`; null without one |
| `goal` | the `## Goal` section of the proposal body, trimmed; null when absent or empty |
| `tasks` | the number of `tasks/*.md` files |
| `attempts` | the `started` events in every `<n>.jsonl` stream; null without `.run/events/` |
| `halts` | the `retry` events whose `automatic` is not true, in every `<n>.jsonl` stream and `change.jsonl`; null without `.run/events/` |
| `elapsed_seconds` | the milliseconds from `approvedAt` to the archive time, rounded half up to seconds; null when either is missing, `.run/approved` is missing, or the difference is negative |
| `cost` | the sum of every `tokens` event's `cost`, task streams in task order and events in file order; null when none reports one |
| `planner` | `.run/manifest.json` `planner`, trimmed, else `brief.md` frontmatter `planner`, trimmed; null when neither is a non-empty string |

#### Scenario: Columns of the tasks and dead_attempts tables
- **WHEN** the `tasks` and `dead_attempts` rows of an archived change are written
- **THEN** `tasks` holds one row per `tasks/<n>.md` in task order, as `change` (the folder), `task` (`<n>`), `title` (the frontmatter `title` when it is a string, trimmed, else empty text), `attempts` (the `started` events in `<n>.jsonl`, 0 without one) and `done` (1 when `.run/done/<n>` exists, else 0); and `dead_attempts` holds one row per `dead` event in the `<n>.jsonl` streams in task and file order, as `change`, `task` (the event's `task`, trimmed, else `<n>`) and `reason` (the event's reason)

#### Scenario: Fixture project rows
- **WHEN** `build_read_model` reads the fixture project
- **THEN** the `changes` table holds exactly these rows:

| id | folder | title | archived_on | goal | tasks | attempts | halts | elapsed_seconds | cost | planner |
|---|---|---|---|---|---|---|---|---|---|---|
| `001` | `001-alpha` | `Alpha` | `2026-10-01` | `Ship alpha.` | 3 | 3 | 1 | 1801 | 0.75 | `opus` |
| `002` | `002-plain` | null | null | null | 0 | null | null | null | null | `brief-planner` |
| `010` | `010-late` | `Late` | null | null | 1 | 1 | 0 | null | null | null |

- **AND** the `tasks` table holds exactly these rows:

| change | task | title | attempts | done |
|---|---|---|---|---|
| `001-alpha` | `1` | `When one, first` | 1 | 1 |
| `001-alpha` | `2` | `When two, second` | 2 | 1 |
| `001-alpha` | `10` | `When ten, tenth` | 0 | 0 |
| `010-late` | `1` | `When late, dead` | 1 | 0 |

- **AND** the `dead_attempts` table holds exactly these rows:

| change | task | reason |
|---|---|---|
| `001-alpha` | `2` | `verify_red` |
| `010-late` | `1` | `timeout` |

### Requirement: Read model rebuild
The read model SHALL be a cache, and no state SHALL live only in it.
`replace_read_model(db_path, fill)` SHALL remove any file at the rebuild
path, which is `db_path` with `.rebuild` appended, create every table in a
new database there, run `fill` on one transaction of one connection, commit
it, and rename the rebuild file over `db_path`. When any step fails, it
SHALL remove the rebuild file and return the step's error, leaving the file
at `db_path` as it was, or no file when there was none. `write_read_model`
and `build_read_model` SHALL write only through `replace_read_model`, so a
build that fails at any step leaves the previous database whole.

#### Scenario: Delete and rebuild
- **WHEN** `build_read_model` builds the fixture project's database, the rows of its three tables are read, the file is deleted, and `build_read_model` builds it again
- **THEN** the rows of the three tables are equal to the first rows

#### Scenario: Rebuild over a stale database
- **WHEN** `build_read_model` writes to a path that already holds a database with an extra `changes` row
- **THEN** the `changes` table holds only the fixture project's three rows

#### Scenario: Failed rebuild keeps the previous database
- **WHEN** `build_read_model` has built the fixture project's database, and `replace_read_model` then runs at the same path a fill that inserts a `changes` row and returns an error
- **THEN** `replace_read_model` returns that error, the three tables hold the first build's rows, and no rebuild file is left

#### Scenario: Failed first build writes no database
- **WHEN** `replace_read_model` runs a fill that returns an error at a path where no file exists
- **THEN** it returns that error, and neither the path nor the rebuild file exists

#### Scenario: Leftover rebuild file
- **WHEN** the rebuild file holds the text `interrupted` and `build_read_model` builds the fixture project's database
- **THEN** the database holds the fixture project's rows and no rebuild file is left

#### Scenario: Database path that cannot be replaced
- **WHEN** `write_read_model` writes to a path that is a directory
- **THEN** it fails with `ReadModelError::Io`, the directory is still there, and no rebuild file is left

### Requirement: Archive replay
`read_archive(project_root)` SHALL read every archived change in listing
order and fail on the first it cannot read. Outside 003 to 013, which only
have to read, a task SHALL fold to `Done` exactly when its `.run/done/<n>`
marker exists. 003 has no `.run/events/`, and 004 to 013 have no `done`
events. The archive replay is a corpus test in `tests/archive_corpus.rs`.

#### Scenario: Fixture archive reads
- **WHEN** `read_archive` reads the fixture project
- **THEN** it returns the snapshots of `001-alpha`, `002-plain` and `010-late`, in that order, each with the status `Archived`

#### Scenario: Archived changes replay
- **WHEN** `read_archive` reads this repository's `openspec/changes/archive/`
- **THEN** it reads at least 200 changes without an error, every task of every change except 003 to 013 folds to `Done` exactly when its done marker exists, and every change numbered 038 or higher holds an `archived` event in `change.jsonl`

### Requirement: TypeScript row parity
For the archived changes 014 to 209, the rows of `changes`, `tasks`,
`dead_attempts`, the nine event tables and `disclosures` SHALL equal the rows
TypeScript's `osq query --json` printed for them, and for the archived
changes 001 to 215 so SHALL the rows of `requirements` and `task_outcomes`,
the latter written with the Code ownership TypeScript read when it printed
them. The rows are committed as JSON fixtures under
`crates/kernel/storage/tests/golden/`. Text and null SHALL be equal as
written and numbers equal by value. The comparisons are corpus tests:
`tests/archive_corpus.rs` for the first three tables,
`tests/history_corpus.rs` for the event tables, `tests/files_corpus.rs` for
`disclosures` and `tests/specs_corpus.rs` for `requirements` and
`task_outcomes`. The fixture rows of "Read model tables", "History fixture
rows", "Files fixture rows" and "Spec tables fixture rows" are their fast
counterparts.

#### Scenario: Golden rows
- **WHEN** the read model is written from this repository's archive and its rows for folders numbered 014 to 209 are read in table order
- **THEN** they equal, row by row, the 194 rows of `changes.json`, the 665 rows of `tasks.json` and the 50 rows of `dead_attempts.json`

#### Scenario: Golden event table rows
- **WHEN** `build_read_model` builds the read model of this repository and the rows of the nine event tables whose `change` is numbered 014 to 209 are read in table order
- **THEN** they equal, row by row, the rows of the same-named JSON files: 44 in `recertifications.json`, 251 in `notices.json`, 50 in `validator_runs.json`, 1 in `link_findings.json`, and none in `pauses.json`, `focused_runs.json`, `mutation_picks.json`, `mutation_survivors.json` and `validator_findings.json`

#### Scenario: Golden disclosure rows
- **WHEN** `build_read_model` builds the read model of this repository and the `disclosures` rows whose `change` is numbered 014 to 209 are read in table order
- **THEN** they equal, row by row, the 661 rows of `tests/golden/files/disclosures.json`

#### Scenario: Golden spec table rows
- **WHEN** this repository's archived changes numbered 001 to 215 are read with `read_history`, written with `write_read_model`, and given `task_outcomes` with `write_task_outcomes` and the ownership in `tests/golden/specs/ownership.json`
- **THEN** the `requirements` rows, read in table order, equal the 1683 rows of `tests/golden/specs/requirements.json`, and the `task_outcomes` rows equal the 732 rows of `tests/golden/specs/task_outcomes.json`

### Requirement: Table events
`read_change` SHALL keep, in the snapshot's `EventFacts`, every event the
event tables are built from, each with its stream and timestamp, in the order
the events are folded: task streams in task order and each file in line
order, then `change.jsonl`. It SHALL keep the `paused`, `recertification`,
`focused_ran` and `mutation_ran` events of the task streams and the
`validator_ran` events of `change.jsonl`, and no other event.

#### Scenario: Kept events of the history fixture
- **WHEN** `read_change` reads `001-run` of the history fixture project
- **THEN** its facts keep exactly these events, in this order:

| Stream | Type | Timestamp |
|---|---|---|
| task `1` | `paused` | `2026-10-01T10:02:00.000Z` |
| task `1` | `focused_ran` | `2026-10-01T10:03:00.000Z` |
| task `1` | `mutation_ran` | `2026-10-01T10:04:00.000Z` |
| task `1` | `recertification` | `2026-10-01T10:05:00.000Z` |
| task `2` | `focused_ran` | `2026-10-01T10:07:00.000Z` |
| task `2` | `mutation_ran` | `2026-10-01T10:08:00.000Z` |
| task `2` | `recertification` | `2026-10-01T10:09:00.000Z` |
| task `2` | `recertification` | `2026-10-01T10:10:00.000Z` |
| task `10` | `paused` | `2026-10-01T10:12:00.000Z` |
| change | `validator_ran` | `2026-10-01T10:14:00.000Z` |
| change | `validator_ran` | `2026-10-01T10:15:00.000Z` |

### Requirement: Plan records
`read_change` SHALL read `.run/plan.jsonl` into the snapshot's plan records,
in file order, as TypeScript's `readPlanReady` does. A line is a record only
when it is a JSON object whose `type` is `plan_ready`, whose `timestamp` is a
non-empty string, and whose `data` is an object with a string `hash` and a
`notices` array in which every entry is an object with a string `id`, a
`severity` of `red`, `amber` or `grey`, and a boolean `folded`. Any other
line, blank or not JSON, is left out without an error, and a missing or
unreadable file reads as no records. A record's notices keep `id` and
`severity`. Its link findings are present only when `data.traceability` is an
array, and keep, in order, the entries that are objects with string
`severity`, `file` and `message`.

#### Scenario: Plan records of the history fixture
- **WHEN** `read_change` reads `001-run` of the history fixture project
- **THEN** it holds two plan records: the first with the notice `draft-only` (`amber`) and no link findings, and the second with the notice `scope-wide` (`red`) and the one link finding `warning`, `src/a.rs`, `src/a.rs:3: tag is not valid`

#### Scenario: No plan file
- **WHEN** `read_change` reads `002-quiet` of the history fixture project
- **THEN** it holds no plan records

### Requirement: Manifest notices
`read_change` SHALL read the `notices` record of `.run/manifest.json`, as
"Manifest file" types it. The record is present when the manifest holds
`notices`. Its items keep, in order, the entries that are objects with a
string `id` and a string `severity`. Its opened ids are the string entries
of `opened`, and absent when `opened` is null or missing.

#### Scenario: Manifest notices of the history fixture
- **WHEN** `read_change` reads the history fixture project's changes
- **THEN** their manifest notices are:

| Change | Items | Opened |
|---|---|---|
| `001-run` | `scope-wide` (`red`), `no-tests` (`grey`) | `scope-wide` |
| `002-quiet` | `no-tests` (`amber`) | absent |
| `003-dropped` | no record | no record |
| `004-noted` | `scope-wide` (`grey`) | none |

### Requirement: History reading
`read_history(project_root)` SHALL read every archived change in listing
order and then every rejected change in listing order, and fail on the first
it cannot read.

#### Scenario: History of the history fixture
- **WHEN** `read_history` reads the history fixture project
- **THEN** it returns the snapshots of `001-run` and `002-quiet` with the status `Archived`, then `003-dropped` and `004-noted` with the status `Rejected`, in that order

### Requirement: Event table columns
`write_read_model` SHALL write the nine event tables `pauses`,
`recertifications`, `notices`, `focused_runs`, `mutation_picks`,
`mutation_survivors`, `validator_runs`, `validator_findings` and
`link_findings`, with untyped columns named and ordered as TypeScript's
`osq query` lists them. Every table but `notices` SHALL hold rows of archived
snapshots only, in the given snapshot order. `notices` SHALL hold rows of
archived and rejected snapshots, ordered by folder name. Within one change,
rows follow the kept events, the plan records and the manifest items in
order. `<id>` is the folder's leading digits and `<n>` is the task id. Text
that is absent is null, counts and flags are integers, and every `label` is
null until "Trial labels" fills it.

#### Scenario: Columns of the event tables
- **WHEN** the event table rows of a change are written
- **THEN** each table holds:

| Table | One row per | Columns |
|---|---|---|
| `pauses` | kept `paused` event | `change` the folder, `task`, `paused_at` the event's timestamp, `until`, `source` |
| `recertifications` | object entry of a kept `recertification` event's `attribution`, when that is an array | `change`, `task`, `recertified_at` the event's timestamp, `outcome`, `automatic` 1 when the event's `automatic` is true else 0, `path` and `credited_to` the entry's `path` and `attribution` when strings else null, `source` `measures` when the entry's `source` is `measures`, else `file_changed` when its `attribution` is a string of digits, else null |
| `notices` | notice of every plan record but the last | `change`, `notice` the id, `severity`, `opened` null, `outcome` `planned_again` |
| `notices` | manifest notice item, when the manifest holds a notices record | `change`, `notice`, `severity`, `opened` null when the record has no opened ids, else 1 when the id is opened and 0 when not, `outcome` `rejected` for a rejected change, else `halted` when the facts count a halt, else `approved` |
| `notices` | notice of the last plan record of a rejected change without a manifest notices record | `change`, `notice`, `severity`, `opened` null, `outcome` `rejected` |
| `focused_runs` | kept `focused_ran` event | `change`, `task` `<n>`, `run` its 1-based position among the stream's `focused_ran` events, `outcome`, `exit_code`, `duration`, `timed_out` 1 or 0, `scenarios` and `files` joined by a newline, empty text for an empty list |
| `mutation_picks` | kept `mutation_ran` event | `change`, `task` `<n>`, `pick` its 1-based position among the stream's `mutation_ran` events, `file`, `function`, `outcome`, `reason` or null, `killed`, `survived`, `invalid`, `duration`, `scenarios` joined by a newline |
| `mutation_survivors` | entry of a kept `mutation_ran` event's `survivors`, when that is an array | `id` `<id>.<n>.m<pick>.<k>` with `<k>` the entry's 1-based position, `change`, `task`, `pick`, `file` the entry's string `file` else null, `function` the pick's `function`, `line` and `column` the entry's numbers else null, `mutator` and `replacement` the entry's strings else null, `label` |
| `validator_runs` | kept `validator_ran` event | `change`, `run` its 1-based position among the kept `validator_ran` events, `outcome`, `harness`, `model`, `duration`, `exit_code` or null, `scenarios`, `findings` the count of its valid findings, `reason` or null, `output` or null |
| `validator_findings` | valid finding of a kept `validator_ran` event: an object in `findings` with string `capability`, `requirement`, `scenario`, `problem` and `detail` | `id` `<id>.v<run>.<k>` with `<k>` its 1-based position among the valid findings, `change`, `run`, `finding` `<k>`, `capability`, `requirement`, `scenario`, `problem`, `detail`, `label` |
| `link_findings` | link finding of the last plan record of an archived change | `id` `<id>.l<k>` with `<k>` its 1-based position, `change`, `severity`, `file`, `message`, `label` |

#### Scenario: History fixture rows
- **WHEN** `build_read_model` reads the history fixture project
- **THEN** the rows of each of the nine event tables equal, row by row, the rows of `<table>.json` in `tests/fixtures/history-rows/`, which TypeScript's `osq query --json` printed for that project: 2 `pauses`, 4 `recertifications`, 8 `notices`, 2 `focused_runs`, 2 `mutation_picks`, 2 `mutation_survivors`, 2 `validator_runs`, 1 `validator_findings` and 1 `link_findings` row, with text and null equal as written and numbers equal by value

### Requirement: Trial labels
`build_read_model` SHALL read `openspec/trials/validator.json` and
`openspec/trials/traceability.json` under the project root before it writes
the database. The labels of `validator.json` SHALL fill the `label` column of
`validator_findings`, and those of `traceability.json` the `label` column of
`mutation_survivors` and `link_findings`, by `id`: 1 for an id labelled true,
0 for false, and null for an id with no label. A label whose id names no row
is ignored. A missing file holds no labels. A file that is not a JSON object
whose values are all true or false SHALL fail the build with the message
`openspec/trials/<kind>.json must be a JSON object of true or false labels`,
and no database is written.

#### Scenario: Labels in the history fixture
- **WHEN** `build_read_model` reads the history fixture project
- **THEN** `validator_findings` `001.v1.1` holds the label 1, `mutation_survivors` `001.1.m1.1` holds 0 and `001.1.m1.2` holds null, and `link_findings` `001.l1` holds 1

#### Scenario: Malformed label file
- **WHEN** `build_read_model` reads the bad-labels fixture project, whose `validator.json` labels an id with the number 1
- **THEN** it fails with the message `openspec/trials/validator.json must be a JSON object of true or false labels` and writes no database file

### Requirement: Result sections
`parse_result_sections(text)` SHALL split an executor result file into the
sections `changed`, `deviated`, `missing_context`, `outside_scope`,
`blocked`, `next` and `touched`, as TypeScript's `parseResultSections` does.
A line is a heading when, trimmed, it starts with `#` or with the word
`touched`. Its name is the text after the leading `#`s with whitespace runs
collapsed to one space, trimmed, one trailing `:` dropped, and case ignored.
A heading with an unknown name ends the current section, and its lines
belong to no section. A section's lines are every line after its heading up
to the next heading, and a repeated heading appends to the same section. A
`touched` heading with text after `touched:` on the same line takes that text
as the section. A section is absent when its text, trimmed, is empty, or when
it holds one non-blank line that reads `None`, alone or followed directly by
`.`, `;`, `,` or `:` and any text, once a leading list marker (`-`, `*`, `+`
or a number and `.`) and every `*` and `_` are set aside. Any other section
is its text, trimmed.

#### Scenario: Section cases
- **WHEN** `parse_result_sections` reads each text below
- **THEN** it holds the given section:

| Text | Section | Value |
|---|---|---|
| `## Deviated\n\n- Kept it.\n\n## Next\n` | `deviated` | `- Kept it.` |
| `#  deviated:\nUsed a map.\n` | `deviated` | `Used a map.` |
| `##   Missing   Context\nNone\n` | `missing_context` | absent |
| `## Missing context\n- None.\n` | `missing_context` | absent |
| `## Missing context\n*None*\n` | `missing_context` | absent |
| `## Deviated\nNone; nothing changed.\n` | `deviated` | absent |
| `## Missing context\nNonexistent file.\n` | `missing_context` | `Nonexistent file.` |
| `## Outside scope\nNone\nA second line.\n` | `outside_scope` | `None\nA second line.` |
| `## Deviated\nOne.\n### Notes\nTwo.\n` | `deviated` | `One.` |
| `## Deviated\nOne.\n## deviated\nTwo.\n` | `deviated` | `One.\nTwo.` |
| `## Deviated\n\n## Blocked\nWaiting.\n` | `deviated` | absent |
| `## Changed\nDone.\nTouched: src/a.rs, src/b.rs\n` | `touched` | `src/a.rs, src/b.rs` |
| `## Deviated\nOne.\ntouched: src/c.rs\nmore\n` | `deviated` | `One.` |

### Requirement: Result disclosures
`read_change` SHALL read the result files `.run/results/<n>.md` whose names
are digits and `.md`, in numeric order, into the snapshot's disclosures. It
keeps one entry per file that holds a `deviated`, `missing_context` or
`outside_scope` section, with the task `<n>` as written and those three
sections. Any other file in `.run/results/` is left out. A missing folder or
an unreadable file reads as no entry.

#### Scenario: Disclosures of the files fixture
- **WHEN** `read_change` reads `001-told` of the files fixture project
- **THEN** its disclosures are:

| Task | deviated | missing_context | outside_scope |
|---|---|---|---|
| `1` | `- Kept the old name.\n  It reads better.\n\n- Split one file.` | absent | `The listing skips hidden folders.` |
| `2` | `Used a map.\n\nAnd a second deviation.` | absent | absent |
| `10` | absent | `Nonexistent file named in the task.` | `None\nThe second line keeps this section.` |

#### Scenario: No results folder
- **WHEN** `read_change` reads `002-silent` of the files fixture project
- **THEN** it holds no disclosures

### Requirement: Manual edit records
`read_manual_edits(project_root)` SHALL read the files ending in `.md`
directly in `openspec/manual/`, as TypeScript's `readManualEditRecords` does.
It leaves out a file whose frontmatter `kept_at` is not a string or whose
`paths` is not a list. A record keeps its file name, `kept_at`, the string
entries of `paths` and of `capabilities` in written order, with a missing or
non-list `capabilities` as no entries, and its body trimmed as the comment.
Records are ordered by `kept_at`, and records with equal `kept_at` by file
name. A missing folder or an unreadable file reads as no record.

#### Scenario: Records of the files fixture
- **WHEN** `read_manual_edits` reads the files fixture project
- **THEN** it returns, in this order:

| File | kept_at | Paths | Capabilities | Comment |
|---|---|---|---|---|
| `2026-10-01T08-00-00-000Z.md` | `2026-10-01T08:00:00.000Z` | none | none | `Kept a config edit.` |
| `mixed.md` | `2026-10-01T12:00:00.000Z` | `src/m.rs` | none | `Mixed lists.` |
| `2026-10-02T09-00-00-000Z.md` | `2026-10-02T09:00:00.000Z` | `src/z.rs`, `src/a.rs` | `rust-storage`, `rust-core` | `Fixed a typo by hand.\n\nSecond paragraph of the comment.` |

#### Scenario: No manual folder
- **WHEN** `read_manual_edits` reads a project root without `openspec/manual/`
- **THEN** it returns no record

### Requirement: File table columns
`write_read_model` SHALL write the tables `disclosures (change, task,
section, text)` and `manual_edits (kept_at, record, comment, paths,
capabilities)` with untyped columns. `disclosures` SHALL hold, for each
archived snapshot in the given order, one row per present section of each
disclosure in task order, sections in the order `deviated`,
`missing_context`, `outside_scope`, as `change` the folder, `task`, `section`
the section's name and `text`. `build_read_model` SHALL fill `manual_edits`
with one row per record of `read_manual_edits`, in record order, as
`kept_at`, `record` the file name, `comment`, and `paths` and `capabilities`
joined with `, `, an empty list as empty text.

#### Scenario: Files fixture rows
- **WHEN** `build_read_model` reads the files fixture project
- **THEN** the rows of `disclosures` and `manual_edits` equal, row by row, the rows of `disclosures.json` and `manual_edits.json` in `tests/fixtures/files-rows/`, which TypeScript's `osq query --json` printed for that project: 5 `disclosures` and 3 `manual_edits` rows, with text and null equal as written

### Requirement: Delta capabilities
`read_change` SHALL read the delta specs of a change into the snapshot's
`deltas`: one `CapabilityDelta { capability, delta }` per folder directly
under the change's `specs/` that holds a `spec.md`, in folder name order by
bytes, the delta parsed with the specs kernel's `read_delta`. A folder
without `spec.md` is left out, and a change without `specs/` has no deltas.
A `spec.md` that cannot be read SHALL fail the read with
`StorageError::Specs`, holding the specs kernel's error, which names the
file.

#### Scenario: Deltas of the spec tables fixture
- **WHEN** `read_change` reads `001-planned` of the spec tables fixture project
- **THEN** its deltas are, in this order:

| Capability | Added | Modified | Removed | Renamed |
|---|---|---|---|---|
| `alpha` | `Alpha added`, `Alpha second added` | `Alpha modified` | `Alpha removed` | `Alpha old name` to `Alpha new name` |
| `beta` | `Beta added` | none | none | none |

#### Scenario: No delta folder
- **WHEN** `read_change` reads `002-bare` of the spec tables fixture project
- **THEN** it has no deltas

### Requirement: Task plans
`read_change` SHALL parse each task file with the specs kernel's
`read_task_file` into that task's `plan`, and SHALL set the snapshot's
`verify` to the `verify` that the specs kernel's `read_proposal` reads from
`proposal.md`, or to empty text when the change has no `proposal.md`. A task
file or proposal the specs kernel refuses SHALL fail the read with
`StorageError::Specs`, holding the specs kernel's error, which names the
file.

#### Scenario: Plans of the spec tables fixture
- **WHEN** `read_change` reads `001-planned` of the spec tables fixture project
- **THEN** its `verify` is `node verify.cjs`, and its tasks' plans hold:

| Task | Scope | Verify | Tests modify | Verify starts |
|---|---|---|---|---|
| `1` | `src/alpha/**`, `tests/alpha.test.ts` | `node --test tests/alpha.test.ts tests/alpha.test.ts` | false | red |
| `2` | `src/beta/**` | `node --test 'tests/a.test.ts' "src/b.spec.ts"` | true | red |
| `3` | `src/alpha/**` | `node --test tests/*.test.ts` | false | green |
| `4` | none | `node verify.cjs` | false | any |
| `10` | `./src/alpha/**`, `src/shared.ts` | `cargo test -p alpha` | false | red |

#### Scenario: Proposal without a verify
- **WHEN** `read_change` reads `002-bare` of the spec tables fixture project
- **THEN** its `verify` is empty text

#### Scenario: Refused task file
- **WHEN** `read_change` reads a change whose `tasks/1.md` frontmatter is `title: [unclosed`
- **THEN** it fails with `StorageError::Specs`, and the error's message names that `tasks/1.md`

### Requirement: Task stream outcomes
`read_change` SHALL give each task an `outcome` read from its own
`<n>.jsonl` stream, as TypeScript's `deriveTaskOutcomes` reads it:

- `start_scope_files`: the `scope_files` of the first `measures` event whose
  phase is `start`; none without one.
- `scope_hash_paths`: the keys of `scope_hashes` in the last `measures` event
  whose phase is `end` and whose `scope_hashes` is a JSON object, sorted by
  bytes; none without one.
- `changed_files`: the `changed_files` of the last `measures` event whose
  phase is `end`; none when that event has none, even when an earlier `end`
  event has one.
- `first_attempt_passed`: true when the stream's first `started` event is
  followed by a `done` event before any other `started`, `dead` or
  `regressed` event; events before the first `started` count for nothing.

A task without a stream gets no `start_scope_files`, no `scope_hash_paths`,
no `changed_files`, and `first_attempt_passed` false.

#### Scenario: Outcomes of the spec tables fixture
- **WHEN** `read_change` reads `001-planned` of the spec tables fixture project
- **THEN** its tasks' outcomes are:

| Task | start_scope_files | scope_hash_paths | changed_files | first_attempt_passed |
|---|---|---|---|---|
| `1` | 2 | `src/alpha/a.ts`, `src/alpha/b.ts`, `src/beta/c.ts` | 3 | true |
| `2` | 1 | none | 5 | false |
| `3` | none | `src/shared.ts` | none | false |
| `4` | none | none | none | false |
| `10` | none | `notes/z.md`, `src/alpha/x.ts`, `src/beta/y.ts` | 3 | false |

#### Scenario: Task without a stream
- **WHEN** `read_change` reads `002-bare` of the spec tables fixture project
- **THEN** task `1` has no `start_scope_files`, no `scope_hash_paths`, no `changed_files`, and `first_attempt_passed` false

### Requirement: Spec table columns
`write_read_model` SHALL write the tables `requirements (change, capability,
kind, requirement, renamed_from)` and `task_outcomes (change, task,
capability, scope_globs, scope_files, verify_kind, tests_modify,
verify_starts, shares_scope, position, attempts, first_attempt, dead_reason,
files_touched)` with untyped columns, and SHALL fill `requirements` for each
archived snapshot in the given order. For each delta in order it holds one
row per added, then modified, then removed requirement name, as `change` the
folder, `capability`, `kind` `added`, `modified` or `removed`, `requirement`
the name and `renamed_from` null, then one row per rename, as kind
`renamed`, `requirement` the new name and `renamed_from` the old.
`write_task_outcomes(db_path, snapshots, ownerships)` SHALL fill
`task_outcomes` for each archived snapshot in the given order, one row per
task in task order, as TypeScript's `deriveTaskOutcomes` does.

#### Scenario: Columns of the task_outcomes table
- **WHEN** the `task_outcomes` row of one task of an archived change is written
- **THEN** each column holds:

| Column | Value |
|---|---|
| `change` | the folder name |
| `task` | `<n>` |
| `capability` | null without `scope_hash_paths`; else the capability that rust-specs `owner_capabilities` returns for the most of those paths, a path with two owners counting for both, the first by bytes on a tie; null when no path has an owner |
| `scope_globs` | the number of entries in the plan's `scope` |
| `scope_files` | null without `start_scope_files`; else the number of `scope_hash_paths` when there are any, else `start_scope_files` |
| `verify_kind` | `one`, `several`, `suite` or `other`, by "Verify kinds" |
| `tests_modify` | 1 when the plan's `tests_modify` is true, else 0 |
| `verify_starts` | the plan's `verify_starts` as `red`, `green` or `any` |
| `shares_scope` | 1 when any of the plan's `scope` entries, as written, is an entry of an earlier task of the same change, else 0 |
| `position` | the task's 1-based place in task order |
| `attempts` | the `started` events of the task's stream, 0 without one |
| `first_attempt` | 1 when `first_attempt_passed` is true, else 0 |
| `dead_reason` | the `reason` of the change's last dead attempt whose task is `<n>`; null without one |
| `files_touched` | `changed_files`; null without it |

#### Scenario: Verify kinds
- **WHEN** a task's `verify_kind` is worked out
- **THEN** its verify splits on whitespace, as JavaScript's `\s` matches it, into tokens; each token loses one leading and one trailing `'` or `"`, and empty tokens are dropped; of the distinct tokens left, each whose last `/`-separated segment, once trailing `/` are removed, holds `.test.` or `.spec.` counts 2 when it holds `*` and 1 otherwise; a total of 1 is `one`, more is `several`, and 0 is `suite` when the task's verify equals the snapshot's `verify` and `other` otherwise

#### Scenario: Spec tables fixture rows
- **WHEN** `build_read_model` reads the spec tables fixture project
- **THEN** the rows of `requirements` and `task_outcomes` equal, row by row, the rows of `requirements.json` and `task_outcomes.json` in `tests/fixtures/spec-tables-rows/`, which TypeScript's `osq query --json` printed for that project: 6 `requirements` and 6 `task_outcomes` rows, with text and null equal as written and numbers equal by value

### Requirement: Change folder seal
`change_folder_seal` SHALL give the seal of a change folder as
`hashChangeFolder` does: it SHALL walk the folder without following symbolic
links, leave out every path with a `.run`, `.git` or `.DS_Store` segment at any
depth and `plan-prompt.md` at the folder's root only, read every regular file
as bytes, pass each relative path, with `/` separators, and its bytes to
rust-core's `compute_seal`, and return the `ComputedSeal` it gives, so the
result can approve a change. A file or folder it cannot read SHALL be a
`StorageError` naming its path.

#### Scenario: Fixture folder seals
- **WHEN** `change_folder_seal` reads each folder under `tests/fixtures/seal/`
- **THEN** its seal is the one `tests/golden/seals.json` gives for the folder's name, as `hashChangeFolder` printed it:

| Folder | Seal |
|---|---|
| `plain` | `sha256:04b069baa8fc74930547d24536bf9adf89bb9cbbc42ed4a424a6d95c4dd7a5dd` |
| `plan-prompt` | `sha256:6bef426385ab92db4a312a13e3390e4698eee6e779ec005f011bc2a5db21f4d3` |
| `ticked` | `sha256:5dc64102a380b020a16fa5b5b6567d7efb7a41a14f196bf09a6afea1c20473b0` |
| `undecodable` | `sha256:ac76a0c3f8f2715a692dccc3440f2b3492ff854c1bdcf6ccfe0bdc794ef57653` |
| `unicode-order` | `sha256:85a79ea72b560017a34fe04906aa20267044480e67b5269c87d6af85c1d7d588` |

#### Scenario: Paths left out of the seal
- **WHEN** a temporary copy of `tests/fixtures/seal/plain` gains each addition below, one copy per row
- **THEN** its seal is still `sha256:04b069baa8fc74930547d24536bf9adf89bb9cbbc42ed4a424a6d95c4dd7a5dd`:

| Addition |
|---|
| `.run/approved` holding `sha256:` and 64 `a` |
| `.git/HEAD` holding `ref: refs/heads/main` |
| `specs/.DS_Store` holding `x` |
| `specs/demo/.run/done/1` holding nothing |
| `plan-prompt.md` holding `prompt` |
| a symbolic link `link.md` to `proposal.md` |
| `proposal.md` rewritten with every LF as CRLF |

#### Scenario: Empty folder seal
- **WHEN** `change_folder_seal` reads an empty folder
- **THEN** its seal is `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`

#### Scenario: Unreadable change folder
- **WHEN** `change_folder_seal` reads a path that does not exist
- **THEN** it gives a `StorageError` that names that path

### Requirement: Archived seals
Every archived change folder with a `.run/approved` marker SHALL have the
seal its marker holds, except changes 002 to 016 and 018 to 027, which change
028 rewrote after their approval. Change 001 has no marker.

#### Scenario: Archived changes keep their seals
- **WHEN** `change_folder_seal` reads every folder under `openspec/changes/archive/` that has `.run/approved`
- **THEN** each seal equals its marker's text, and the folders whose seal differs are exactly 002 to 016 and 018 to 027

### Requirement: Manifest file
`read_change` SHALL read `.run/manifest.json` into a typed manifest holding
the fields osq writes, each one optional: `hashes` (an object whose values
are text or null), `osqVersion`, `harness`, `model`, `createdAt`,
`createdAtSource` and `approvedAt` (text), `planner` and `effort` (text or
null), `planningSessions` (a whole number), `approvalFlags` (an object of
`ids`, a list of text, and `mode`, text), `decisions` (an object whose
values are text), and `notices` (an object of an `items` list and an
`opened` list or null). Other keys are ignored. A missing manifest reads as
no manifest. A manifest that is not JSON, is not an object, or holds one of
these fields with another type SHALL fail `read_change` with
`StorageError::Manifest`, whose message starts with the manifest's path; a
manifest that exists but cannot be read as text fails with
`StorageError::Read` naming it.

#### Scenario: Manifest files read or refused
- **WHEN** `read_change` reads an active change whose `.run/manifest.json` is each entry below
- **THEN** the result is as given:

| Manifest | Result |
|---|---|
| no file | reads; planner none, manifest notices none |
| `{"planner": " ada ", "extra": 1}` | reads; planner `ada` |
| `{"planner": null, "effort": null, "notices": {"items": [], "opened": null}}` | reads; planner none, manifest notices with no items and opened absent |
| `{not json` | `StorageError::Manifest`, message starts with the manifest's path |
| `[]` | `StorageError::Manifest`, message starts with the manifest's path |
| `{"approvedAt": 5}` | `StorageError::Manifest`, message starts with the manifest's path |
| `{"notices": {"opened": []}}` | `StorageError::Manifest`, message starts with the manifest's path |
| a directory | `StorageError::Read` naming the manifest's path |

### Requirement: One frontmatter reader
Storage SHALL split and parse frontmatter only through rust-specs
`parse_frontmatter`, and SHALL hold no YAML parser call of its own except
the exact `cost` read of a `tokens` event line.

#### Scenario: Storage has no frontmatter parser of its own
- **WHEN** the source files under `crates/kernel/storage/src` are read
- **THEN** `YamlLoader` appears only in `read/snapshot/events.rs`

### Requirement: Marker facts
`read_change(entry)` SHALL also read what a change's `.run/` markers say,
as TypeScript's `readChangeFolder` and the inbox read them. Each `TaskFile`
SHALL hold `markers: TaskMarkers`, and the `ChangeSnapshot` SHALL hold
`change_regressed: Option<HaltMarker>`, read from
`.run/regressed/change.md`.

- `TaskMarkers` holds `dead: Option<HaltMarker>` from
  `.run/dead/<n>.md`, `regressed: Option<HaltMarker>` from
  `.run/regressed/<n>.md`, `lock: Option<RunningLock>` from
  `.run/running/<n>.pid`, and `blocked: Option<String>`, the `## Blocked`
  section `parse_result_sections` gives for `.run/results/<n>.md`, where
  `<n>` is the task id. A task with none of these files holds the
  `Default` markers: all four `None`.
- `HaltMarker` holds `reason: String`, `stuck: bool`,
  `verification_passed: bool`, `fingerprint: Option<String>` and
  `entries: Vec<String>`. A marker file that exists always gives a
  `HaltMarker`, even when it cannot be read or parsed. `reason` is the
  frontmatter's `reason` when it is a string, else empty text.
  `fingerprint` is the frontmatter's `fingerprint` when it is a string, else
  `None`. `stuck` and `verification_passed` are true only when the
  frontmatter's `stuck` and `verification_passed` are the boolean `true`.
  `entries` holds, in order, the text after a leading `-` and whitespace on
  each line of the body after the frontmatter, trimmed, for every such line
  whose text is not empty.
- `RunningLock` holds `pid: u64` and `started_at_ms: i64`, read from a
  lock file holding a JSON object whose `pid` is a whole number of at least
  0 and whose `startedAt` is a whole number. Any other lock file, or one
  that cannot be read, gives `None`.
- Marker files whose name is not `<task id>.md` or `<task id>.pid`, such as
  `3.1.md` for an earlier attempt, belong to no task.

Frontmatter is split and parsed only through the specs kernel's
`parse_frontmatter`. Tests build each change folder below under
`CARGO_TARGET_TMPDIR`, since `.run/running/` and `*.pid` files are not
committed.

#### Scenario: Markers of a halted change
- **WHEN** `read_change` reads an active change folder `050-halted` with task files `1.md` to `5.md` and these files: `.run/dead/1.md` with frontmatter `reason: blocked` and body `Blocked.`; `.run/results/1.md` holding `## Blocked`, a blank line and `Need the key.`; `.run/dead/2.md` with frontmatter `reason: timeout`, `fingerprint: sha256:2` and `stuck: true`, and body lines `Timed out:`, `- a.rs`, `-   b.rs  `, `- ` and `c.rs`; `.run/regressed/3.md` with frontmatter `reason: scope_regression` and `verification_passed: true`; `.run/regressed/change.md` with frontmatter `reason: verify_red`; `.run/running/4.pid` holding `{"pid":4242,"startedAt":1760000000000}`; `.run/dead/5.md` holding only `crashed` with no frontmatter; and `.run/dead/3.1.md` with frontmatter `reason: crashed`
- **THEN** the snapshot's markers are:

| Marker | Value |
|---|---|
| task `1` dead | reason `blocked`, stuck false, verification passed false, entries none |
| task `1` blocked | `Need the key.` |
| task `2` dead | reason `timeout`, stuck true, verification passed false, entries `a.rs`, `b.rs` |
| task `3` regressed | reason `scope_regression`, stuck false, verification passed true, entries none |
| task `3` dead | `None` |
| task `4` lock | pid 4242, started at 1760000000000 |
| task `5` dead | reason empty, stuck false, verification passed false, entries none |
| task `5` lock | `None` |
| change regressed | reason `verify_red`, stuck false, verification passed false, entries none |

#### Scenario: Markers that do not read
- **WHEN** `read_change` reads an active change folder `051-odd` with task files `1.md` to `4.md` and these files: `.run/dead/1.md` with frontmatter `reason: 7` and `stuck: "yes"`; `.run/running/2.pid` holding `not json`; `.run/running/3.pid` holding `{"pid":"9","startedAt":1}`; and `.run/running/4.pid` holding `{"pid":9,"startedAt":1.5}`
- **THEN** task `1`'s dead marker has reason empty and stuck false, tasks `2`, `3` and `4` have no lock, task `1` has no lock and no blocked section, and the change has no regressed marker

#### Scenario: Marker fingerprint
- **WHEN** `read_change` reads an active change folder `052-stuck` with task files `1.md` to `3.md` and these files: `.run/dead/1.md` with frontmatter `reason: timeout`, `fingerprint: sha256:0008` and `stuck: true`; `.run/dead/2.md` with frontmatter `reason: timeout` and `fingerprint: 8`; and `.run/regressed/3.md` with frontmatter `reason: verify_red`
- **THEN** task `1`'s dead marker has the fingerprint `sha256:0008` and stuck true, task `2`'s dead marker has no fingerprint, and task `3`'s regressed marker has no fingerprint

### Requirement: Planning facts
`read_change(entry)` SHALL also say whether the folder holds a proposal and
a brief, and what its proposal's human steps ask before approval, as
TypeScript's next step reads them. The `ChangeSnapshot` SHALL hold
`proposal: bool`, whether `proposal.md` exists; `brief: bool`, whether
`brief.md` exists; and `before_approval: Option<String>`.

`before_approval` reads the proposal's body after its frontmatter, as
TypeScript's `parseHumanSteps` does. The `## Human steps` section is the
text after its heading line, matched in any case, up to the next line
starting `## ` or the end. Its lines from a `### Before approval` heading,
matched in any case, up to a `### After landing` heading form the part
before approval, and lines before the first of these headings belong to
neither part here. The part, trimmed, is `None` when it is empty or reads
`None` or `None.` in any case, and otherwise is that trimmed text.
`before_approval` is `None` without a proposal or a `## Human steps`
section.

#### Scenario: Planning facts of change folders
- **WHEN** `read_change` reads the active change folders below
- **THEN** each snapshot holds the row's facts:

| Folder | Files | proposal | brief | before_approval |
|---|---|---|---|---|
| `060-steps` | `proposal.md` whose body holds `## Human steps`, `### Before approval`, `- Set the key.`, `### After landing` and `None`; `brief.md` | true | true | `- Set the key.` |
| `061-none` | `proposal.md` whose body holds `## human steps`, `### before approval` and `None.` | true | false | `None` |
| `062-after` | `proposal.md` whose body holds `## Human steps`, `Tell the team.`, `### After landing` and `- Ship it.`, then `## Delta` and `### Before approval` and `- Not a step.` | true | false | `None` |
| `063-bare` | `brief.md` only | false | true | `None` |

### Requirement: Measured task facts
`read_change` SHALL also give each task's `outcome` the two facts
TypeScript's `deriveMeasuredTask` in `src/core/report/report.ts` reads
from the task's own `<n>.jsonl` stream, beside those of "Task stream
outcomes":

- `start_scope_resolver`: the `scope_resolver` of the same `measures`
  event that gives `start_scope_files`, the first whose phase is `start`;
  none when that event has none or the stream has no such event.
- `measured_ms`: the sum, over the stream's `measures` events in line
  order, of each event whose phase is `end` less the last event whose
  phase is `start` before it and after the previous `end`, in
  milliseconds by each line's timestamp as `timestamp_ms` reads it,
  counting only pairs where both timestamps read and the `end` is not
  earlier than the `start`; none when no pair counts. An `end` with no
  `start` before it since the previous `end` counts for nothing.

A task without a stream gets neither fact.

#### Scenario: Measured facts of task streams
- **WHEN** `read_change` reads an archived change with one task whose stream holds the row's `measures` lines, each written as `<phase> <timestamp>` with an optional scope resolver
- **THEN** the task's outcome has the row's `start_scope_resolver` and `measured_ms`:

| Measures lines | start_scope_resolver | measured_ms |
|---|---|---|
| start `08:00:00.000Z` resolver 2, end `08:07:20.000Z` | 2 | 440000 |
| start `08:00:00.000Z`, end `08:01:00.000Z` | none | 60000 |
| start `08:00:00.000Z` resolver 3, end `08:00:30.000Z`, start `08:10:00.000Z` resolver 2, end `08:10:45.500Z` | 3 | 75500 |
| start `08:00:00.000Z` resolver 2, start `08:05:00.000Z`, end `08:06:00.000Z` | 2 | 60000 |
| start `08:05:00.000Z` resolver 2, end `08:04:00.000Z` | 2 | none |
| end `08:04:00.000Z`, start `08:05:00.000Z` resolver 2 | 2 | none |
| none | none | none |

Every timestamp is on `2026-10-01`, and each line's other fields are the ones the `measures` event type requires.

#### Scenario: Task without a stream has no measured facts
- **WHEN** `read_change` reads an archived change whose one task has no `<n>.jsonl`
- **THEN** the task's outcome has no `start_scope_resolver` and no `measured_ms`

### Requirement: Task outcome query
`task_outcomes(snapshots, ownerships)` in `osq-kernel-storage` SHALL
return one `TaskOutcome` per task of each archived snapshot, in the given
order and then task order, holding exactly the values "Spec table
columns" gives each `task_outcomes` column, as the public fields
`change`, `task`, `capability`, `scope_globs`, `scope_files`,
`verify_kind`, `tests_modify`, `verify_starts`, `shares_scope`,
`position`, `attempts`, `first_attempt`, `dead_reason` and
`files_touched`. Rejected snapshots give no row. `write_task_outcomes`
and `build_read_model` SHALL fill the `task_outcomes` table from these
values, so a feature reads the same rows without SQL (ADR 022).

#### Scenario: Query rows equal the table rows
- **WHEN** `task_outcomes` runs over `read_history` of the spec tables fixture project and the living ownership `read_capability_ownership` reads from its `openspec/specs`
- **THEN** it returns 6 rows, each equal, field by field and in order, to the matching row of `tests/fixtures/spec-tables-rows/task_outcomes.json`

#### Scenario: Rejected snapshots give no outcome
- **WHEN** `task_outcomes` runs over a rejected snapshot that has tasks
- **THEN** it returns no row

### Requirement: Land facts
`read_land_facts(folder: &Path) -> LandFacts` in `osq-kernel-storage` SHALL
read one change folder into the facts a land needs, as TypeScript's
`buildSquashMessage` in `src/core/run/squash-message.ts`, `readLandedAt`,
`listDeltaCapabilities` and `parseStackedOn` read them. It SHALL never
fail: a file that is missing or cannot be read counts as absent, and a line
it cannot use is passed over. `LandFacts` and `LandTask` SHALL be public,
exported from the crate root, and derive `Debug`, `Clone`, `PartialEq`,
`Eq` and `Default`. `LandFacts` SHALL hold:

- `goal: String`: `goal_section` of `markdown_body` of `proposal.md`, or
  the empty string when there is no `proposal.md` or no `## Goal` section.
- `tasks: Vec<LandTask>`: one per item rust-specs `parse_task_list` gives
  for `tasks.md`, in its order, and none without `tasks.md`.
- `base`, `approved` and `approver: Option<String>`: the trimmed text of
  `.run/base`, `.run/approved` and `.run/approver`, and `None` when the
  file is missing or its trimmed text is empty.
- `archived_at: Option<String>`: the `timestamp` of the last line of
  `.run/events/change.jsonl` that parses as a JSON object whose `type` is
  the string `archived` and whose `timestamp` is a string `timestamp_ms`
  accepts, and `None` without one.
- `capabilities: Vec<String>`: the names of the directories directly under
  `specs/`, sorted, and none without `specs/`.
- `stacked_on: Vec<String>`: for each line of `.run/stacked-on` that holds
  at least two words split on whitespace, its first word, in file order.

`LandTask` SHALL hold `number: u32`, the item's number or else its
1-based position in the list; `title: String`, the item's title; `manual:
bool`, true only when `.run/done/<number>` has frontmatter whose `manual`
key is the YAML boolean `true`; and `model` and `version:
Option<String>`, read from the last line of `.run/events/<number>.jsonl`
that parses as a JSON object whose `type` is the string `started` and
whose `data` is an object whose `harness`, `model` and `osqVersion` are
all strings: `model` is `<harness> <model>` and `version` is the
`osqVersion`, and both are `None` without such a line.

#### Scenario: Land facts of an archived change
- **WHEN** `read_land_facts` reads a copy of `tests/fixtures/land-change/001-alpha-orders`, which is `openspec/changes/256-rust-land-feature/fixture/001-alpha-orders` copied byte for byte
- **THEN** it gives these facts:

| Field | Value |
|---|---|
| `goal` | `Orders gain alpha.` |
| `tasks` | number 1, title `When one, two`, manual true, model `pi deepseek/flash`, version `0.3.0`; number 2, title `When three, four`, manual false, model `pi deepseek/flash`, version `0.3.1` |
| `base` | `abc123` |
| `approved` | `sha256:aaaa` |
| `approver` | `Mathias <m@example.invalid>` |
| `archived_at` | `2026-10-20T13:00:00.000Z` |
| `capabilities` | `orders` |
| `stacked_on` | none |

#### Scenario: Land facts pass over what they cannot use
- **WHEN** `read_land_facts` reads a folder holding only the row's files, written with `\n` escapes
- **THEN** it gives `LandFacts::default()` except for the row's facts:

| Files | Facts |
|---|---|
| none, and the folder does not exist | none |
| `proposal.md` holding `---\ntitle: A\n---\n## Verify\n\nx\n` | none |
| `proposal.md` holding `---\ntitle: A\n---\n## Goal\n\n  Ship it.  \n\n## Verify\n\nx\n` | `goal` `Ship it.` |
| `.run/base` holding `  \n` and `.run/approver` holding `\n` | none |
| `.run/approved` holding `  sha256:b  \n` | `approved` `sha256:b` |
| `tasks.md` holding `- [ ] Unnumbered\n- [x] 7. Seven\n` | `tasks` number 1, title `Unnumbered`; number 7, title `Seven`; each manual false, no model, no version |
| `tasks.md` holding `- [ ] 1. One\n` and `.run/done/1` holding `---\nmanual: "true"\n---\n` | `tasks` number 1, title `One`, manual false |
| `tasks.md` holding `- [ ] 1. One\n` and `.run/done/1` holding `manual: true\n` | `tasks` number 1, title `One`, manual false |
| `tasks.md` holding `- [ ] 1. One\n` and `.run/events/1.jsonl` holding `{"type":"started","data":{"harness":"pi","model":"m","osqVersion":"1"}}\n{"type":"started","data":{"harness":"pi","model":7,"osqVersion":"2"}}\nnot json\n` | `tasks` number 1, title `One`, manual false, model `pi m`, version `1` |
| `tasks.md` holding `- [ ] 1. One\n` and `.run/events/1.jsonl` holding `{"type":"finished","data":{"harness":"pi","model":"m","osqVersion":"1"}}\n["started"]\n` | `tasks` number 1, title `One`, manual false, no model, no version |
| `.run/events/change.jsonl` holding `{"type":"archived","timestamp":"2026-10-20T13:00:00.000Z"}\n{"type":"archived","timestamp":"yesterday"}\n{"type":"archived","timestamp":7}\nnot json\n` | `archived_at` `2026-10-20T13:00:00.000Z` |
| `.run/events/change.jsonl` holding `{"type":"archived","timestamp":"2026-10-20T13:00:00.000Z"}\n{"type":"archived","timestamp":"2026-10-21T08:00:00.000Z","data":{}}\n` | `archived_at` `2026-10-21T08:00:00.000Z` |
| `specs/b/spec.md`, `specs/a/spec.md` and `specs/notes.md` | `capabilities` `a`, `b` |
| `.run/stacked-on` holding `001-a sha256:x\nlonely\n\n002-b sha256:y overlap orders\n` | `stacked_on` `001-a`, `002-b` |

### Requirement: Change trees
`change_trees(project_root: &Path, worktrees: &[TreeCandidate],
stacked: &[PathBuf]) -> Vec<ChangeTree>` in `osq-kernel-storage` SHALL give
the trees as TypeScript's `changeTrees` does: a `ChangeTree` is a `root`
and the `folder` it names. First the project root, naming none. Then each
worktree (`path`, `branch`) on `osq/<folder>`, not at the root's real path,
holding `changes/<folder>/.run/approved` or the folder in `archive/` or
`rejected/`. Then each `stacked` folder no worktree names.

#### Scenario: Trees of a project
- **WHEN** `change_trees` reads a project root and the row's worktrees, under a new folder in `CARGO_TARGET_TMPDIR`, with no stacked folders
- **THEN** it returns the project root, then the row's trees:

| Worktree | Branch | Holds | Trees after the root |
|---|---|---|---|
| `wt-a` | `osq/002-b` | `openspec/changes/002-b/.run/approved` | `wt-a` naming `002-b` |
| `wt-a` | `osq/002-b` | `openspec/changes/archive/002-b/` | `wt-a` naming `002-b` |
| `wt-a` | `osq/002-b` | `openspec/changes/002-b/` with no `.run/approved` | none |
| `wt-a` | `main` | `openspec/changes/002-b/.run/approved` | none |
| the project root itself | `osq/002-b` | `openspec/changes/002-b/.run/approved` | none |

#### Scenario: Stacked trees
- **WHEN** `change_trees` reads a project root, a worktree `wt-a` on `osq/002-b` holding an approved `002-b`, and the stacked folders `.stacked/002-b` and `.stacked/003-c`
- **THEN** it returns the project root, `wt-a` naming `002-b`, and `.stacked/003-c` naming `003-c`

### Requirement: Change listing across trees
`list_tree_changes(trees: &[ChangeTree]) -> Vec<ChangeEntry>` SHALL list
every tree's change folders as `list_changes` reads a root, as TypeScript's
`listChanges` does. A tree naming a folder gives only that folder, minus an
archived or rejected entry the first tree also holds there. The first tree
drops an active folder another tree names. Entries sort by location, then
leading number, ties in tree order, and each `path` is in its own tree.

#### Scenario: Changes across trees
- **WHEN** `list_tree_changes` reads the project root holding active `001-a` and `002-b` and archived `000-z`, then a tree naming `002-b` that holds active `002-b` and archived `000-z`, then a tree naming `003-c` that holds archived `003-c`
- **THEN** it returns active `001-a` from the root, active `002-b` from the second tree, archived `000-z` from the root, and archived `003-c` from the third tree, in that order

#### Scenario: Root alone
- **WHEN** `list_tree_changes` reads only the project root tree
- **THEN** it returns what `list_changes` returns for that root

### Requirement: Usage pause record
`read_usage_pause(folder: &Path) -> Option<PauseRecord>` in
`osq-kernel-storage` SHALL read a change folder's `.run/paused.md` as
TypeScript's `readUsagePause` does. `PauseRecord` SHALL be public, exported
from the crate root, derive `Debug`, `Clone`, `PartialEq` and `Eq`, and
hold `task: String`, `until: String`, `source: String` and `error:
Option<String>`. It SHALL return `None` when the file is missing or cannot
be read, when its frontmatter does not parse, when `task` or `until` is
not a string, when `until` is not a timestamp `timestamp_ms` accepts, or
when `source` is not `harness` or `wait`. `error` is the body, trimmed,
and `None` when that is empty or `usage limit reached`.

#### Scenario: Pause records
- **WHEN** `read_usage_pause` reads a scratch change folder whose `.run/paused.md` is `---`, the row's frontmatter lines, `---` and the row's body
- **THEN** it returns the row's record:

| Frontmatter | Body | Record |
|---|---|---|
| `task: "2"`, `until: "2026-10-22T12:30:00.000Z"`, `source: wait` | `usage limit reached\n` | task `2`, until `2026-10-22T12:30:00.000Z`, source `wait`, no error |
| `task: "1"`, `until: 2026-10-23T00:05:00.000Z`, `source: harness` | `  rate limited  \n` | task `1`, until `2026-10-23T00:05:00.000Z`, source `harness`, error `rate limited` |
| `task: "1"`, `until: "2026-10-23T00:05:00.000Z"`, `source: wait` | `\n` | task `1`, until `2026-10-23T00:05:00.000Z`, source `wait`, no error |
| `task: 1`, `until: "2026-10-23T00:05:00.000Z"`, `source: wait` | `usage limit reached\n` | none |
| `task: "1"`, `source: wait` | `usage limit reached\n` | none |
| `task: "1"`, `until: soon`, `source: wait` | `usage limit reached\n` | none |
| `task: "1"`, `until: "2026-10-23T00:05:00.000Z"`, `source: later` | `usage limit reached\n` | none |
| `task: "1"`, `until: "2026-10-23T00:05:00.000Z"` | `usage limit reached\n` | none |
| `task: [` | `usage limit reached\n` | none |

#### Scenario: No pause file
- **WHEN** `read_usage_pause` reads a scratch change folder with no `.run/paused.md`
- **THEN** it returns `None`

### Requirement: Autopilot stop record
`read_autopilot_stop(project_root: &Path) -> Option<AutopilotStop>` in
`osq-kernel-storage` SHALL read `<project_root>/openspec/.run/autopilot-stop.md`
as TypeScript's `readAutopilotStop` does. `AutopilotStop` SHALL be public,
exported from the crate root, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `reason: String`, `item: String`, `change: Option<String>`,
`command: String`, `at: String` and `detail: Option<String>`. It SHALL
return `None` when the file is missing or cannot be read, when its
frontmatter does not parse, when `reason` is not one of `queue_unreadable`,
`not_approved`, `changed_since_approval`, `rejected`, `plan_refused`,
`planner_not_ready`, `approve_refused`, `halted` and `land_stopped`, when
`item`, `command` or `at` is not a string, or when `change` is present and
not a string. `change` is `None` when the key is absent. `detail` is the
body with one trailing `\n` removed, and `None` when the body, trimmed, is
empty.

#### Scenario: Stop records
- **WHEN** `read_autopilot_stop` reads a scratch project whose `openspec/.run/autopilot-stop.md` is `---`, the row's frontmatter lines, `---` and the row's body, where the base lines are `reason: halted`, `item: stopped-item`, `change: "040"`, `command: osq retry 040 1` and `at: 2026-10-22T10:00:00.000Z`
- **THEN** it returns the row's record:

| Frontmatter | Body | Record |
|---|---|---|
| the base lines | `task 1 died:\n  verify_red\n` | reason `halted`, item `stopped-item`, change `040`, command `osq retry 040 1`, at `2026-10-22T10:00:00.000Z`, detail `task 1 died:\n  verify_red` |
| the base lines without `change` | empty | the first row's record with no change and no detail |
| the base lines | `\n\n` | the first row's record with no detail |
| the base lines | `line\n\n` | the first row's record with detail `line\n` |
| the base lines with `reason: bogus` | empty | none |
| the base lines with `change: 40` | empty | none |
| the base lines with `change: null` | empty | none |
| the base lines without `item` | empty | none |
| the base lines without `command` | empty | none |
| the base lines without `at` | empty | none |
| `reason: [` | empty | none |

#### Scenario: Every stop reason
- **WHEN** `read_autopilot_stop` reads the base lines of "Stop records" with each of `queue_unreadable`, `not_approved`, `changed_since_approval`, `rejected`, `plan_refused`, `planner_not_ready`, `approve_refused`, `halted` and `land_stopped` as the reason, and an empty body
- **THEN** it returns a record with that reason each time

#### Scenario: No stop file
- **WHEN** `read_autopilot_stop` reads a scratch project with no `openspec/.run/autopilot-stop.md`
- **THEN** it returns `None`

### Requirement: After-land failure record
`watch_state_dir(project_root: &Path, home: &Path) -> PathBuf` in
`osq-kernel-storage` SHALL return, as TypeScript's `watchStateDir` does,
`<home>/.osq/watch/<hash>`, where `<hash>` is the lowercase hex SHA-256 of
the project root's canonical path, or of its absolute path when it cannot
be canonicalized, as UTF-8 text.

`read_after_land_failure(project_root: &Path, home: &Path) ->
Option<AfterLandFailure>` SHALL read `after-land.json` in that folder as
TypeScript's `readAfterLandFailure` does. `AfterLandFailure` SHALL be
public, exported from the crate root, derive `Debug`, `Clone`, `PartialEq`
and `Eq`, and hold `change: String`, `command: String`, `exit_code: i64`
and `failed_at: String`. It SHALL return `None` when the file is missing or
cannot be read, when it does not parse as a JSON object, when `change`,
`command` or `failedAt` is not a string, or when `exitCode` is not a whole
number that fits `i64`.

#### Scenario: Watch state folder
- **WHEN** `watch_state_dir` is given the project root `/nonexistent/osq-project` and the home `/home/h`
- **THEN** it returns `/home/h/.osq/watch/84ade4b4937a142d12c5438d1dc81c2e2229362203630b653b27e43e8cc8fcde`

#### Scenario: Watch state folder through a symlink
- **WHEN** `watch_state_dir` is given a symlink to a scratch project folder, and then that folder itself, with the same home
- **THEN** both calls return the same path

#### Scenario: After-land records
- **WHEN** `read_after_land_failure` reads a scratch project and a scratch home whose `watch_state_dir` folder holds an `after-land.json` with the row's text
- **THEN** it returns the row's record:

| `after-land.json` | Record |
|---|---|
| `{"change":"030-shipped","command":"pnpm build","exitCode":1,"failedAt":"2026-10-22T10:00:00.000Z"}` | change `030-shipped`, command `pnpm build`, exit code 1, failed at `2026-10-22T10:00:00.000Z` |
| `{"change":"030-shipped","command":"pnpm build","exitCode":"1","failedAt":"2026-10-22T10:00:00.000Z"}` | none |
| `{"command":"pnpm build","exitCode":1,"failedAt":"2026-10-22T10:00:00.000Z"}` | none |
| `{"change":"030-shipped","command":5,"exitCode":1,"failedAt":"2026-10-22T10:00:00.000Z"}` | none |
| `{"change":"030-shipped","command":"pnpm build","exitCode":1}` | none |
| `[]` | none |
| `not json` | none |

#### Scenario: No after-land file
- **WHEN** `read_after_land_failure` reads a scratch project and a scratch home with no `after-land.json`
- **THEN** it returns `None`

### Requirement: Queue item titles
`read_queue_titles(project_root: &Path) -> Vec<QueueTitle>` in
`osq-kernel-storage` SHALL read `<project_root>/openspec/queue.md` as
TypeScript's `parseQueue` does, and return one `QueueTitle` per item in
file order. `QueueTitle` SHALL be public, exported from the crate root,
derive `Debug`, `Clone`, `PartialEq` and `Eq`, and hold `slug: String` and
`title: String`. It SHALL return no item when the file is missing or cannot
be read, and when `parseQueue` would throw on any item: a heading line that
starts with `##`, optional spaces or tabs and `[` but is not `## [<slug>]
<title>`, a slug that is not lowercase words of letters and digits joined
by `-`, a repeated slug, a first non-blank line after the heading that is
not `Depends on:` with a value, a dependency or fix that is not a slug,
repeats, or names the item itself or no earlier item, an empty `Fixes:`
line right after `Depends on:`, an empty body, or a body holding a second
`Depends on:` or `Fixes:` line. A title is trimmed, and a `\r` before a
line's `\n` is ignored.

#### Scenario: Queue titles
- **WHEN** `read_queue_titles` reads a scratch project whose `openspec/queue.md` holds the row's text, where `<ok a>` stands for `## [a] A\n\nDepends on: nothing\n\nBody.\n\n`
- **THEN** it returns the row's titles:

| `queue.md` | Titles |
|---|---|
| `# Queue\n\nPreamble.\n\n## [first] First item\n\nDepends on: nothing\n\nBody.\n\n## [second] Second item  \n\nDepends on: first\nFixes: first\n\nBody.\n\n` | `first` titled `First item`, then `second` titled `Second item` |
| `## [first] First\r\n\r\nDepends on: nothing\r\n\r\nBody.\r\n` | `first` titled `First` |
| `##[first] First\n\nDepends on: nothing\n\nBody.\n` | none |
| `## [Bad_Slug] Title\n\nDepends on: nothing\n\nBody.\n` | none |
| `## [first]   \n\nDepends on: nothing\n\nBody.\n` | none |
| `<ok a>## [a] Again\n\nDepends on: nothing\n\nBody.\n` | none |
| `## [first] First\n\nBody.\n` | none |
| `## [first] First\n\nDepends on:\n\nBody.\n` | none |
| `## [first] First\n\nDepends on: later\n\nBody.\n` | none |
| `## [first] First\n\nDepends on: first\n\nBody.\n` | none |
| `<ok a>## [b] B\n\nDepends on: a, a\n\nBody.\n` | none |
| `<ok a>## [b] B\n\nDepends on: A\n\nBody.\n` | none |
| `<ok a>## [b] B\n\nDepends on: nothing\nFixes:\n\nBody.\n` | none |
| `<ok a>## [b] B\n\nDepends on: nothing\nFixes: later\n\nBody.\n` | none |
| `<ok a>## [b] B\n\nDepends on: nothing\nFixes: a, a\n\nBody.\n` | none |
| `## [first] First\n\nDepends on: nothing\n\n` | none |
| `## [first] First\n\nDepends on: nothing\n\nBody.\n\nDepends on: nothing\n` | none |
| `<ok a>## [b] B\n\nDepends on: nothing\nFixes: a\n\nBody.\n  Fixes: a\n` | none |

#### Scenario: No queue file
- **WHEN** `read_queue_titles` reads a scratch project with no `openspec/queue.md`
- **THEN** it returns no item

### Requirement: Retry context
`read_retry_context(folder: &Path, task: &str) -> RetryContext` in
`osq-kernel-storage` SHALL read, as TypeScript's `readRetryContext` does,
the lines of `<folder>/.run/events/<task>.jsonl` in file order, passing
over a blank line and one that is not a JSON object. `RetryContext` SHALL
be public, exported from the crate root, derive `Debug`, `Clone`,
`PartialEq` and `Eq`, and hold `attempt: u64`, `reason: Option<String>`
and `output: Option<String>`. Starting from attempt 1 with neither:

- a `retry` line takes its data's `attempt` when that is a whole number
  that fits `u64`, its `reason` when that is a non-empty string, and sets
  the output to the body of `.run/dead/<task>.<attempt - 1>.md`, after
  `markdown_body` and with ANSI escape codes removed, or to none when that
  file cannot be read;
- a `recertification` line whose data's `outcome` is `requeued` takes its
  `attempt` and `reason` the same way, and its `output` when that is a
  string;
- every other line changes nothing.

A missing event file gives attempt 1. At the end an empty reason or output
is `None`. An ANSI escape code is ESC `[`, any of `0-9`, `;` and `?`, any
characters from space to `/`, and one from `@` to `~`; or ESC `]`, any
characters but BEL, and BEL or ESC `\`.

#### Scenario: Retry contexts
- **WHEN** `read_retry_context` reads task `1` of a scratch change folder whose `.run/events/1.jsonl` holds the row's lines, each followed by a newline, and whose `.run/dead/` holds the row's markers, where `retry <n>` is a `retry` event with the data `{"target":"1","reason":"verify_red","attempt":<n>}`, `requeued {...}` is a `recertification` event whose data is `{"task":"1","outcome":"requeued","differingPaths":["src/a.rs"],"attribution":{},"command":"cargo test","exitCode":1,"timedOut":false,"recordedHash":"a","currentHash":"b"}` with the fields in braces added, `passed {...}` is the same with the outcome `passed`, and `<marker>` is `---\nreason: verify_red\n---\nerror: one\n`
- **THEN** it returns the row's context:

| Lines | Markers | Attempt | Reason | Output |
|---|---|---|---|---|
| no event file | none | 1 | none | none |
| `retry 2` | `1.1.md` holding `<marker>` | 2 | `verify_red` | `error: one\n` |
| `retry 2` | none | 2 | `verify_red` | none |
| `retry 2` | `1.1.md` holding `---\nreason: verify_red\n---\n` ESC `[31merror` ESC `[0m: red\n` ESC `]8;;http://x` BEL `link` ESC `]8;;` BEL `\n` | 2 | `verify_red` | `error: red\nlink\n` |
| `requeued {"attempt":3,"reason":"scope_regression","output":"fail\n"}` | none | 3 | `scope_regression` | `fail\n` |
| `passed {"attempt":5,"reason":"scope_regression","output":"fail\n"}` | none | 1 | none | none |
| `retry 2`, `requeued {"attempt":3,"output":"x"}` | `1.1.md` holding `<marker>` | 3 | `verify_red` | `x` |
| `requeued {"attempt":2,"reason":"scope_regression","output":"fail"}`, `retry 3` | none | 3 | `verify_red` | none |
| `retry 2`, `requeued {"attempt":3,"reason":"scope_regression"}` | `1.1.md` holding `<marker>` | 3 | `scope_regression` | `error: one\n` |
| an empty line, `not json`, `[1]`, three spaces, `retry 2` | `1.1.md` holding `no frontmatter\n` | 2 | `verify_red` | `no frontmatter\n` |
| a `retry` event with the data `{"target":"1","reason":"verify_red","attempt":2.5}` | `1.0.md` holding `---\nreason: verify_red\n---\nzero\n` | 1 | `verify_red` | `zero\n` |
| a `retry` event with the data `{"target":"1","reason":"","attempt":2}` | none | 2 | none | none |
| `requeued {"attempt":2,"output":""}` | none | 2 | none | none |
| `requeued {"attempt":2,"output":"  \n"}` | none | 2 | none | `  \n` |

### Requirement: Change folder files
`read_change_files(folder: &Path) -> ChangeFiles` in `osq-kernel-storage`
SHALL read the files of one change folder that TypeScript's
`checkLocks`, `checkArchives` and `checkDoneMarkers` read, and SHALL never
fail. `ChangeFiles`, `LockFile` and `DoneMarker` SHALL be public, exported
from the crate root, and derive `Debug`, `Clone`, `PartialEq` and `Eq`.

`ChangeFiles` holds:

- `has_proposal: bool`, whether `proposal.md` or `spec.md` exists in the
  folder, as a file, a folder or anything else.
- `has_tasks: bool`, whether `tasks` or `tasks.md` exists in the folder, as
  a file, a folder or anything else.
- `locks: Vec<LockFile>`, one per entry of `.run/running` whose name ends
  `.pid`, then one per entry of `.run/locks` whose name ends `.pid`, each
  folder's names in byte order. A missing folder adds none.
- `done_markers: Vec<DoneMarker>`, one per entry of `.run/done`, in byte
  order of the names. A missing folder adds none.

`LockFile` holds `path: PathBuf`, the folder's path joined with the
entry's relative path, and `pid: Option<i64>`, the `pid` member of the
file's JSON object when that member is a JSON integer, and `None` when the
entry cannot be read as text, is not a JSON object, or has no integer `pid`.

`DoneMarker` holds `path: PathBuf`, the folder's path joined with the
entry's relative path, and `verified: bool`, true when the entry reads as
text, its frontmatter parses through rust-specs `parse_frontmatter`, and
either `scope_hash` is a string, or `manual` is the boolean `true` and
`reason` is a string.

#### Scenario: Lock pids
- **WHEN** `read_change_files` reads a scratch change folder whose `.run/running/1.pid` holds the row's text
- **THEN** `locks` is one `LockFile` with that path and the row's pid:

| Text | Pid |
|---|---|
| `{"pid":4242,"startedAt":1}` | `Some(4242)` |
| `{"pid":-1}` | `Some(-1)` |
| `{"pid":"4242"}` | `None` |
| `{"pid":1.5}` | `None` |
| `{}` | `None` |
| `[4242]` | `None` |
| `not json` | `None` |

#### Scenario: Done marker kinds
- **WHEN** `read_change_files` reads a scratch change folder whose `.run/done/1.md` holds the row's text
- **THEN** `done_markers` is one `DoneMarker` with that path and the row's verified value:

| Text | Verified |
|---|---|
| `---\nscope_hash: abc\n---\n` | `true` |
| `---\nscope_hash: "12"\n---\n` | `true` |
| `---\nscope_hash: 12\n---\n` | `false` |
| `---\nmanual: true\nreason: checked by hand\n---\n` | `true` |
| `---\nmanual: "true"\nreason: checked by hand\n---\n` | `false` |
| `---\nmanual: true\n---\n` | `false` |
| `---\nmanual: true\nreason: 3\n---\n` | `false` |
| `---\nreason: checked by hand\n---\n` | `false` |
| `done\n` | `false` |
| `---\nscope_hash: [\n---\n` | `false` |

#### Scenario: Change folder file order and presence
- **WHEN** `read_change_files` reads a scratch change folder holding the row's entries, each file written with the text `{"pid":1}` unless the row says otherwise
- **THEN** it returns the row's facts, paths written relative to the folder:

| Entries | Facts |
|---|---|
| none | `has_proposal` false, `has_tasks` false, no locks, no done markers |
| `proposal.md`, `tasks/1.md` | `has_proposal` true, `has_tasks` true, no locks, no done markers |
| `spec.md`, `tasks.md` | `has_proposal` true, `has_tasks` true, no locks, no done markers |
| folder `proposal.md`, folder `tasks.md` | `has_proposal` true, `has_tasks` true, no locks, no done markers |
| `.run/running/2.pid`, `.run/running/10.pid`, `.run/running/notes.txt`, `.run/locks/1.pid`, folder `.run/running/3.pid` | locks `.run/running/10.pid` pid `Some(1)`, `.run/running/2.pid` pid `Some(1)`, `.run/running/3.pid` pid `None`, `.run/locks/1.pid` pid `Some(1)` |
| `.run/done/2.md` text `done`, `.run/done/10.md` text `done`, folder `.run/done/3.md` | done markers `.run/done/10.md`, `.run/done/2.md`, `.run/done/3.md`, each verified `false` |

### Requirement: Now facts
`read_now_facts(folder: &Path) -> NowFacts` in `osq-kernel-storage` SHALL
read the files of one change folder that TypeScript's `readChangeFolder`
reads to give each task its current status, and SHALL never fail.
`NowFacts` and `NowTask` SHALL be public, exported from the crate root, and
derive `Debug`, `Clone`, `PartialEq` and `Eq`.

`NowFacts` holds:

- `has_proposal: bool`, whether `proposal.md` or `spec.md` exists in the
  folder, following symlinks.
- `tasks: Vec<NowTask>`, one per entry of the folder's `tasks/` whose name
  ends `.md`, of any kind, in byte order of the names. A missing `tasks/`
  adds none.

`NowTask` holds, where `<n>` is the entry's name without `.md`:

- `id: String`, `<n>`.
- `done: bool`, whether an entry `.run/done/<n>` exists, of any kind.
- `manual: bool`, true when `.run/done/<n>` reads as text, its frontmatter
  parses through rust-specs `parse_frontmatter`, and its `manual` is the
  boolean `true`.
- `dead: bool`, whether an entry `.run/dead/<n>.md` exists, of any kind.
- `regressed: bool`, whether an entry `.run/regressed/<n>.md` exists, of
  any kind.
- `running: bool`, whether an entry `.run/running/<n>.pid` exists, of any
  kind, whatever it holds.

A marker whose name is not one of these, such as `.run/dead/3.1.md` or
`.run/regressed/change.md`, belongs to no task. Tests build each folder
under `CARGO_TARGET_TMPDIR`, since `.run/running/` and `*.pid` files are
not committed.

#### Scenario: Now facts of a change folder
- **WHEN** `read_now_facts` reads a scratch change folder holding `proposal.md`, `tasks/1.md`, `tasks/10.md`, `tasks/2.md`, `tasks/3.md`, a folder `tasks/4.md`, `tasks/notes.txt`, `.run/done/1` holding `---\nmanual: true\n---\n`, `.run/done/2` holding `---\nmanual: "true"\nreason: by hand\n---\n`, `.run/done/3` holding `done\n`, a folder `.run/done/4`, `.run/dead/2.md`, `.run/dead/3.1.md`, `.run/regressed/3.md`, `.run/regressed/change.md` and `.run/running/10.pid` holding `not json\n`
- **THEN** `has_proposal` is true and `tasks` is, in this order:

| Id | Done | Manual | Dead | Regressed | Running |
|---|---|---|---|---|---|
| `1` | true | true | false | false | false |
| `10` | false | false | false | false | true |
| `2` | true | false | true | false | false |
| `3` | true | false | false | true | false |
| `4` | true | false | false | false | false |

#### Scenario: Now facts edges
- **WHEN** `read_now_facts` reads a scratch change folder holding only the row's entries
- **THEN** it returns the row's facts:

| Entries | Facts |
|---|---|
| none | `has_proposal` false, no tasks |
| `spec.md`, `tasks/1.md` | `has_proposal` true, task `1` with every flag false |
| `tasks/1.md`, `.run/done/1` holding `---\nmanual: [\n---\n` | `has_proposal` false, task `1` done, not manual |
| `proposal.md`, `tasks/1.md`, `.run/done/1` holding `---\nmanual: true\nreason: 3\n---\n` | `has_proposal` true, task `1` done and manual |
| `proposal.md`, `tasks.md` | `has_proposal` true, no tasks |

### Requirement: Watch state records
`read_watch_state(project_root: &Path, home: &Path) -> WatchState` in
`osq-kernel-storage` SHALL read, as TypeScript's `readWatchState` does,
`service.json` and `watcher.json` in `watch_state_dir(project_root, home)`,
and whether `watch.log` exists there. `WatchState`, `ServiceRecord`,
`WatcherRecord` and `WatcherMode` SHALL be public, exported from the crate
root, and derive `Debug`, `Clone`, `PartialEq` and `Eq`. `WatchState` holds
`service: Option<ServiceRecord>`, `watcher: Option<WatcherRecord>`,
`log: PathBuf`, the folder's `watch.log` whether or not it exists, and
`log_exists: bool`. `ServiceRecord` holds `pid: u64`, `started_at: String`
and `log: String`. `WatcherRecord` holds `pid: u64`, `mode: WatcherMode`
(`Background` or `Terminal`, read from `background` and `terminal`),
`version: String`, `commit: String`, `started_at: String` and
`waiting: Option<String>`.

A record SHALL be `None` when its file is missing or cannot be read, when it
does not parse as a JSON object, when a field TypeScript's
`isServiceRecord` or `isWatcherRecord` checks is missing or of another type
(`waiting` may be a string or `null`, and `pid` must be a whole number that
fits `u64`), or when its `pid` names no live process: a pid of 0, or one
with no `/proc/<pid>` folder.

#### Scenario: Watch records
- **WHEN** `read_watch_state` reads a scratch project and a scratch home whose `watch_state_dir` folder holds the row's files, where `<live>` is the test process's own pid and `<dead>` is 2147483646
- **THEN** it returns the row's service and watcher, a `log` that is `watch.log` in that folder, and the row's `log_exists`:

| Files | Service | Watcher | `log_exists` |
|---|---|---|---|
| none | none | none | false |
| `watcher.json` `{"pid":<live>,"mode":"terminal","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":null}` | none | pid `<live>`, `Terminal`, `0.3.0`, `abc1234`, `s`, no waiting | false |
| `service.json` `{"pid":<live>,"startedAt":"s","log":"l"}`, `watcher.json` `{"pid":<live>,"mode":"background","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":"w"}`, `watch.log` | pid `<live>`, `s`, `l` | pid `<live>`, `Background`, waiting `w` | true |
| `watcher.json` `{"pid":<dead>,"mode":"terminal","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":null}` | none | none | false |
| `watcher.json` `{"pid":<live>,"mode":"daemon","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":null}` | none | none | false |
| `watcher.json` `{"pid":<live>,"mode":"terminal","version":"0.3.0","commit":"abc1234","startedAt":"s"}` | none | none | false |
| `service.json` `{"pid":"<live>","startedAt":"s","log":"l"}` | none | none | false |
| `service.json` `not json` | none | none | false |

### Requirement: Validator failing record
`validator_failing(archive: &[ArchivedEvents]) -> Option<ValidatorFailing>`
in `osq-kernel-storage` SHALL pick, as TypeScript's `readValidatorFailing`
does, the failing validator run of the archived changes. Its runs are every
validator run of the records, as "Archived events" reads them, whose outcome
is not `not_run`, in record order and event order, then sorted stably by timestamp, a timestamp that does not
read as one counting as 0. When the last run's outcome is `failed`,
`timed_out` or `unreadable`, it returns that run's change folder, its
outcome, the number of runs from the end in a row whose outcome is one of
those three, and its error: the first line of its output that is not blank,
trimmed, or the outcome's text when there is none. Otherwise it returns
`None`. `ValidatorFailing` SHALL be public, exported from the crate root,
derive `Debug`, `Clone`, `PartialEq` and `Eq`, and hold `change: String`,
`outcome: ValidatorOutcome`, `runs: usize` and `error: String`.

#### Scenario: Validator failing runs
- **WHEN** `validator_failing` reads the archived events of a scratch project whose only changes are the archived changes `201-v` and `202-w`, whose change streams hold the row's `validator_ran` events, given as outcome, timestamp and output
- **THEN** it returns the row's record:

| `201-v` runs | `202-w` runs | Record |
|---|---|---|
| `failed` at `2026-10-01T10:00:00.000Z` with `boom` | none | `201-v`, `failed`, 1, `boom` |
| `failed` at `2026-10-03T10:00:00.000Z` with no output | `unreadable` at `2026-10-02T10:00:00.000Z` with `x` | `201-v`, `failed`, 2, `failed` |
| `timed_out` at `2026-10-01T10:00:00.000Z` with `slow` | `validated` at `2026-10-02T10:00:00.000Z` | none |
| `validated` at `2026-10-01T10:00:00.000Z` | `failed` at `2026-10-02T10:00:00.000Z` with the output `\n  late  \nmore`, then `not_run` at `2026-10-03T10:00:00.000Z` | `202-w`, `failed`, 1, `late` |
| none | none | none |

### Requirement: Task history
`read_task_history(folder: &Path, task: &str) -> TaskHistory` in
`osq-kernel-storage` SHALL read the lines of
`<folder>/.run/events/<task>.jsonl` in file order as TypeScript's report
reads a task stream. It skips a line that is blank after trimming and one
that is not a JSON object, and it gives an all-zero `TaskHistory` when the
file is missing or cannot be read. An event's type is its `type` member,
and its data is its `data` member when that is a JSON object, else none.
A number counts only when it is a finite JSON number.

`TaskHistory` SHALL be public, exported from the crate root, derive
`Debug`, `Clone`, `PartialEq` and `Default`, and hold:

- `attempts: u64`, the number of `started` events;
- `unexplained: u64`, the `started` events that follow an earlier
  `started` with no `dead` or `regressed` event between them;
- `dead_reasons: Vec<String>`, one entry per `dead` event in file order:
  its data's `reason`, trimmed, when that is a string that is not blank,
  else `unknown`;
- `verify_codes: Vec<Option<f64>>`, one entry per `verify_ran` event
  whose data's `phase` is not `pre_spawn`, in file order: its data's
  `exitCode` when that is a number, else `None`;
- `pre_spawn: PreSpawnHistory`, counted from the `verify_ran` events
  whose data's `phase` is `pre_spawn`;
- `costs: Vec<f64>`, every event's data `cost` that is a number, in file
  order, from events of any type;
- `cost_reported_attempts: u64`, the attempts holding a cost. An attempt
  runs from one `started` event to the next. A cost before the first
  `started` belongs to no attempt;
- `automatic: RetryGroup` and `manual: RetryGroup`, the attempts that
  `retry` events open. Each `retry` event opens an attempt that runs to
  the next `retry` event or the end of the file. The attempt is automatic
  when the data's `automatic` is exactly `true`, else manual;
- `stuck: u64`, the number of `stuck` events;
- `scope: ScopeHistory`, counted from `regressed` and `recertification`
  events.

`PreSpawnHistory` SHALL hold `runs`, `mismatches`, `missing_path_runs`
and `red`, `green` and `any`, each a `StartCount` of `runs` and `passed`,
all `u64`. A pre-spawn run counts in `runs`. It counts in `mismatches`
when its data's `mismatch` is exactly `true`, and in `missing_path_runs`
when its data's `missingPaths` is a non-empty array. When its data's
`expected` is exactly `red`, `green` or `any`, it counts in that start's
`runs`, and in its `passed` when its data's `exitCode` is the number 0.

`RetryGroup` SHALL hold `count: u64`, `reached_done: u64`, `cost: f64`
and `cost_reported_attempts: u64`. Each retry-opened attempt adds 1 to its
group's `count`. A first `done` event inside it adds 1 to `reached_done`,
and every later `done` in it changes nothing. The data `cost` of any event
inside it, except `retry`, `stuck` and `done` events, is added to the
group's `cost` in file order, and the attempt's first such cost adds 1 to
`cost_reported_attempts`.

`ScopeHistory` SHALL hold `detected`, `passed_at_detection`,
`failed_at_detection`, `recertified_by_human`,
`recertified_automatically` and `requeued_for_agent`, all `u64`. A
`regressed` event whose data's `reason` is `scope_regression` counts in
`detected`. It also counts in `passed_at_detection` when its data's
`exitCode` is the number 0, and in `failed_at_detection` when that is any
other number. A `recertification` event whose data's `outcome` is `passed`
counts in `recertified_automatically` when its data's `automatic` is
exactly `true`, else in `recertified_by_human`. One whose outcome is
`requeued` counts in `requeued_for_agent`.

#### Scenario: Task histories
- **WHEN** `read_task_history` reads task `1` of a scratch change folder whose `.run/events/1.jsonl` holds the row's lines, each followed by a newline, where `<type> <data>` is the line `{"type":"<type>","timestamp":"2026-10-21T08:00:00.000Z","data":<data>}` and `<type>` alone has the data `{}`
- **THEN** it returns the row's history, and every field the row leaves out is zero or empty:

| Lines | History |
|---|---|
| no event file | all zero |
| `started`, `started` | attempts 2, unexplained 1 |
| `started`, `dead {"reason":" timeout "}`, `started`, `regressed {"reason":"verify_red"}`, `started` | attempts 3, dead reasons `timeout` |
| `dead {"reason":"  "}`, `dead {"reason":7}`, `dead` | dead reasons `unknown`, `unknown`, `unknown` |
| `verify_ran {"exitCode":1}`, `verify_ran`, `verify_ran {"exitCode":"0"}`, `verify_ran {"exitCode":2.5}` | verify codes 1, none, none, 2.5 |
| `verify_ran {"phase":"pre_spawn","expected":"red","exitCode":0,"mismatch":true,"missingPaths":["a"]}`, `verify_ran {"phase":"pre_spawn","expected":"green","exitCode":1,"missingPaths":[]}`, `verify_ran {"phase":"pre_spawn","expected":"any","exitCode":0,"mismatch":"yes"}`, `verify_ran {"phase":"pre_spawn","expected":"blue","exitCode":0}` | pre-spawn runs 4, mismatches 1, missing path runs 1, red 1 passed of 1, green 0 passed of 1, any 1 passed of 1 |
| `tokens {"cost":0.5}`, `started {"cost":0.1}`, `tokens {"cost":0.2}`, `started`, `done {"cost":"1"}`, `started`, `tokens {"cost":0.3}` | attempts 3, unexplained 2, costs 0.5, 0.1, 0.2, 0.3, cost reported attempts 2 |
| `tokens {"cost":9}`, `retry {"automatic":true}`, `started {"cost":0.25}`, `done`, `done`, `retry`, `stuck`, `tokens {"cost":0.5}`, `tokens {"cost":0.5}`, `retry {"automatic":"true"}`, `done {"cost":2}` | attempts 1, costs 9, 0.25, 0.5, 0.5, 2, cost reported attempts 1, automatic count 1, reached done 1, cost 0.25, cost reported attempts 1, manual count 2, reached done 1, cost 1, cost reported attempts 1, stuck 1 |
| `regressed {"reason":"scope_regression","exitCode":0}`, `regressed {"reason":"scope_regression","exitCode":3}`, `regressed {"reason":"scope_regression"}`, `regressed {"reason":"verify_red","exitCode":0}`, `recertification {"outcome":"passed","automatic":true}`, `recertification {"outcome":"passed"}`, `recertification {"outcome":"passed","automatic":"true"}`, `recertification {"outcome":"requeued"}`, `recertification` | scope detected 3, passed at detection 1, failed at detection 1, recertified by human 2, recertified automatically 1, requeued for agent 1 |
| an empty line, `not json`, `[1]`, three spaces, `{"type":"started","data":[1]}`, `{"type":"dead","data":"x"}` | attempts 1, dead reasons `unknown` |

### Requirement: Rejection planner
`read_rejection_planner(folder: &Path) -> Option<String>` in
`osq-kernel-storage` SHALL return `None` unless
`<folder>/.run/events/change.jsonl` holds a line that is a JSON object
whose `type` is `rejected`. It skips blank lines and lines that are not
JSON objects, as `read_task_history` does. When there is such a line, it
SHALL return the `planner` string of `<folder>/brief.md`'s frontmatter as
`frontmatter_string` reads it, trimmed, when that is not blank, and
`unknown` otherwise.

#### Scenario: Rejection planners
- **WHEN** `read_rejection_planner` reads a scratch change folder holding the row's `change.jsonl` lines, each followed by a newline, and the row's `brief.md`
- **THEN** it returns the row's result:

| Lines | Brief | Result |
|---|---|---|
| no event file | `---\nplanner: claude-opus\n---\n` | none |
| `{"type":"archived","timestamp":"2026-10-21T08:00:00.000Z","data":{}}` | `---\nplanner: claude-opus\n---\n` | none |
| `{"type":"rejected","timestamp":"2026-10-21T08:00:00.000Z","data":{"reason":"x"}}` | `---\nplanner: " claude-opus "\n---\n` | `claude-opus` |
| `not json`, `{"type":"rejected"}` | none | `unknown` |
| `{"type":"rejected"}` | `---\nplanner: 7\n---\n` | `unknown` |
| `{"type":"rejected"}` | `---\nplanner: "  "\n---\n` | `unknown` |

### Requirement: Task sizes
`read_task_sizes(folder: &Path) -> Vec<TaskSize>` in `osq-kernel-storage`
SHALL give the measured tasks of one change folder, as TypeScript's
`projectMeasuredTasks` in `src/core/report/report.ts` measures them. It
lists the names in `<folder>/tasks/` that end in `.md`, ordered by leading
number when both names have one that differs, else by bytes, and takes
each name without `.md` as the task id. A missing `tasks/` folder gives no
task. Each task's stream `<folder>/.run/events/<task>.jsonl` is read as
rust-storage "Task history" reads one: blank lines and lines that are not
a JSON object are skipped, a type is the `type` member and data the `data`
member when that is an object. An event's timestamp is its `timestamp`
member when that is a string `timestamp_ms` reads. A task whose stream is
missing or cannot be read gives no entry, and so does a task whose stream
has no start measure.

The start measure is the first `measures` event whose data's `phase` is
`start` and whose data's `scopeFiles` is a finite number of at least 0.
`TaskSize` SHALL be public, exported from the crate root, derive `Debug`,
`Clone` and `PartialEq`, and hold:

- `task: String`, the task id;
- `title: String` and `acceptance_lines: usize`, the title and the number
  of acceptance items of `tasks/<task>.md` as `parse_task_file` in
  `osq-kernel-specs` reads them; an empty title and 0 when the file cannot
  be read or does not parse;
- `scope_files: f64`: the number of keys of the data's `scopeHashes` of
  the last `measures` event whose phase is `end` and whose `scopeHashes`
  is a JSON object, else the start measure's `scopeFiles`;
- `resolver: ScopeResolver`, from the start measure's data
  `scopeResolver`: `Legacy` when the member is absent, `Second` when it is
  the number 2, and `Other` for any other value, `null` included;
- `attempts: u64`, the number of `started` events;
- `first_attempt_pass: bool`, true when a `done` event comes after the
  first `started` event and before any later `started`, `dead` or
  `regressed` event;
- `duration_ms: Option<i64>`: going through the `measures` events in file
  order, each whose phase is `start` sets the open start to its timestamp,
  or to none without one. Each whose phase is `end` adds its timestamp less
  the open start when both are known and the end is not earlier, then
  clears the open start. When no `end` added anything, it is summed the same
  way with `started` events as the starts and `exited` events as the ends. It
  is none when neither added anything, and `Some(0)` when only zero lengths
  were added.

`ScopeResolver` SHALL be a public enum with the unit variants `Legacy`,
`Second` and `Other`, exported from the crate root, deriving `Debug`,
`Clone`, `Copy`, `PartialEq` and `Eq`.

#### Scenario: Task sizes of task streams
- **WHEN** a test writes a change folder with one task file `tasks/1.md`, titled `When one runs, it passes` with three acceptance items, and the row's lines in `.run/events/1.jsonl`, each line written as `<type> <timestamp> <data>` with every timestamp on `2026-10-20`, then calls `read_task_sizes` on the folder
- **THEN** it gives the row's single `TaskSize`, with task `1`, that title and 3 acceptance lines, or no entry for `none`:

| Lines | scope_files | resolver | attempts | first_attempt_pass | duration_ms |
|---|---|---|---|---|---|
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":2}`, started `08:00:01.000Z`, done `08:01:00.000Z`, measures `08:01:00.000Z` `{"phase":"end"}` | 2 | `Legacy` | 1 | true | 60000 |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":3,"scopeResolver":2}`, started `08:00:05.000Z`, done `08:30:00.000Z`, measures `08:30:00.000Z` `{"phase":"end","scopeHashes":{"a":"1","b":"2","c":"3","d":"4","e":"5","f":"6","g":"7","h":"8","i":"9"}}` | 9 | `Second` | 1 | true | 1800000 |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":1,"scopeResolver":3}`, started `08:00:01.000Z`, done `08:06:00.000Z` | 1 | `Other` | 1 | true | none |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":1,"scopeResolver":null}`, started `08:00:01.000Z` | 1 | `Other` | 1 | false | none |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":5}`, started `08:00:01.000Z`, dead `08:02:00.000Z`, measures `08:02:00.000Z` `{"phase":"end"}`, the line `not json`, started `08:10:00.000Z`, measures `08:10:00.000Z` `{"phase":"start","scopeFiles":6}`, done `08:12:00.000Z`, measures `08:12:30.000Z` `{"phase":"end"}` | 5 | `Legacy` | 2 | false | 270000 |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":-1}`, measures `08:00:01.000Z` `{"phase":"start","scopeFiles":4}`, started `08:00:02.000Z`, regressed `08:00:03.000Z`, done `08:00:04.000Z` | 4 | `Legacy` | 1 | false | none |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":2}`, measures `08:00:00.000Z` `{"phase":"end","scopeHashes":["a"]}`, started `08:00:01.000Z`, done `08:00:02.000Z` | 2 | `Legacy` | 1 | true | 0 |
| measures `08:05:00.000Z` `{"phase":"start","scopeFiles":2}`, measures `08:04:00.000Z` `{"phase":"end"}`, measures `bad` `{"phase":"start","scopeFiles":2}`, measures `08:06:00.000Z` `{"phase":"end"}` | 2 | `Legacy` | 0 | false | none |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":2}`, started `08:00:01.000Z`, exited `08:01:01.000Z`, dead `08:05:00.000Z`, started `08:10:00.000Z`, exited `08:10:30.000Z`, exited `08:20:00.000Z` | 2 | `Legacy` | 2 | false | 90000 |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":2}`, started `08:00:01.000Z`, exited `08:00:31.000Z`, done `08:01:00.000Z`, measures `08:01:00.000Z` `{"phase":"end"}` | 2 | `Legacy` | 1 | true | 60000 |
| started `08:00:00.000Z`, done `08:01:00.000Z` | none | none | none | none | none |
| measures `08:00:00.000Z` `{"phase":"start","scopeFiles":"2"}` | none | none | none | none | none |

#### Scenario: Task files without a measured stream
- **WHEN** a test writes a change folder with the task files `10.md`, `2.md`, `notes.txt` and `3.md`, where `2` and `10` have the stream of the first row of "Task sizes of task streams", `3` has none, and `10.md` holds `not a task`, then calls `read_task_sizes` on it, and also calls it on a folder with no `tasks/` folder
- **THEN** the first call gives the tasks `2` and then `10`, where `2` has the title `When one runs, it passes` and 3 acceptance lines and `10` has an empty title and 0 acceptance lines, and the second call gives no task

### Requirement: Dependencies added
`read_dependencies_added(folder: &Path) -> Vec<DependencyPair>` in
`osq-kernel-storage` SHALL give the distinct packages one change folder's
tasks added, as TypeScript's `collectDependencies` reads them for one
folder. It reads every file in `<folder>/.run/events/` whose name is
digits and `.jsonl`, as rust-storage "Task history" reads a stream. Each
`dependencies_added` event's data `added`, when it is an array, gives one
pair for each entry that is a JSON object whose `file` and `name` are
strings that are not blank after JavaScript's `trim`; the pair holds them
trimmed. Equal pairs count once, and the pairs are sorted by `file` and
then by `name`, by bytes. A missing folder gives none.

`DependencyPair` SHALL be public, exported from the crate root, derive
`Debug`, `Clone`, `PartialEq` and `Eq`, and hold `file: String` and
`name: String`.

#### Scenario: Dependencies of task streams
- **WHEN** a test writes a change folder whose `.run/events/` holds the row's files, each holding `dependencies_added` events with the given `added` data, then calls `read_dependencies_added` on it
- **THEN** it gives the row's pairs, each written as `<name> (<file>)`, in order:

| Event files | Pairs |
|---|---|
| `1.jsonl`: `[{"file":"package.json","name":"zod"},{"file":"package.json","name":"zod"},{"file":" Cargo.toml ","name":" serde "},{"file":"","name":"empty-file"},{"file":"Cargo.toml","name":7},"bad"]`; `2.jsonl`: `[{"file":"Cargo.toml","name":"anyhow"}]` | `anyhow (Cargo.toml)`, `serde (Cargo.toml)`, `zod (package.json)` |
| `1.jsonl`: `{"file":"Cargo.toml","name":"serde"}`, which is not an array | none |
| `change.jsonl` and `1.json`: `[{"file":"Cargo.toml","name":"serde"}]` | none |
| `1.jsonl`: the line `not json`, then `[{"file":"b","name":"x"},{"file":"a","name":"y"}]` | `y (a)`, `x (b)` |
| no `.run/events/` folder | none |

### Requirement: Change fixes
`read_change_fixes(folder: &Path) -> Vec<String>` in `osq-kernel-storage`
SHALL give the change ids a change folder names in `fixes`, as
TypeScript's `parseSpecMdFromFolder` reads them. It reads
`<folder>/proposal.md`, or `<folder>/spec.md` when there is no
`proposal.md`, with `parse_proposal` in `osq-kernel-specs`, and gives its
`fixes` in order. No file, an unreadable file or one that does not parse
gives none.

#### Scenario: Fixes of change folders
- **WHEN** a test writes the row's files into a new change folder and calls `read_change_fixes` on it
- **THEN** it gives the row's ids:

| Files | Fixes |
|---|---|
| `proposal.md` with `fixes: [201, "201"]` | `201`, `201` |
| `proposal.md` with `fixes: [1, abc]` | `001`, `abc` |
| `proposal.md` without `fixes` | none |
| `spec.md` with `fixes: [7]` | `007` |
| `proposal.md` without `fixes` and `spec.md` with `fixes: [7]` | none |
| `proposal.md` holding `---` then `fixes: [` then `---` | none |
| no file | none |

### Requirement: Result disclosure reader
`read_result_disclosures(folder: &Path) -> Vec<TaskDisclosure>` in
`osq-kernel-storage` SHALL be public, exported from the crate root, and
give the disclosures of one change folder that rust-storage "Result
disclosures" gives `read_change`'s snapshot, in the same order.

#### Scenario: Disclosure reader on the files fixture
- **WHEN** a test calls `read_result_disclosures` on `archive/001-told` and `archive/002-silent` of the files fixture project
- **THEN** the first gives the three disclosures that "Disclosures of the files fixture" lists, in its order, and the second gives none

### Requirement: Task scope hash
`task_scope_hash(project: &Path, scope: &[String]) -> ScopeHash` in
`osq-kernel-storage` SHALL resolve a task's scope and hash its files as
TypeScript's `resolveScope` and `computeTaskScopeHash` do, and SHALL never
fail. `ScopeHash` and `ScopeFile` SHALL be public, exported from the crate
root, and derive `Debug`, `Clone`, `PartialEq` and `Eq`. `ScopeHash` holds
`hash: String` and `files: Vec<ScopeFile>`; `ScopeFile` holds `path:
String`, the project-relative POSIX path, and `hash: Option<String>`.

Each `scope` entry is trimmed, its `\` turned into `/` and its leading
`./` removed, repeatedly. An entry holding `*` or `?`, or ending in `/`, is
a pattern; any other entry is exact.

- A pattern searches below its root: the part before its first `*` or `?`
  up to its last `/`, or the project when that part has no `/`, or for an
  entry with neither the entry without its trailing `/`. A root that is
  `..`, starts with `../` or is absolute gives nothing. Otherwise the
  pattern gives every regular file below the root, symbolic links not
  followed, whose project-relative path rust-specs `scope_covers_path`
  matches with the entry, and a pattern that matches no file gives nothing.
- An exact entry that starts with `/` or `../`, or is `..`, gives itself
  with no hash. Otherwise it gives itself with the hash of the regular
  file at that path, or no hash when that path is not a regular file or
  is a symbolic link.

The first result for a path wins, and `files` is sorted by path bytes. A
file's hash is `sha256:` and the lowercase hex SHA-256 of its text read as
UTF-8 with invalid bytes replaced, or no hash when it cannot be read.
`hash` is `sha256:` and the lowercase hex SHA-256 of one line
`<path>:<hash>` per file, with an empty hash for no hash, joined with a
newline.

Tests read `tests/fixtures/scope-project/`, whose `src/` is
`crates/features/retry/tests/fixtures/recert-project/src/` copied byte for
byte.

#### Scenario: Scope hash of a task's entries
- **WHEN** `task_scope_hash` runs on a new copy of `tests/fixtures/scope-project/` with the row's entries
- **THEN** it gives the row's `hash`, and `files` holds the row's paths and hashes in this order, where `-` is no hash:

| Entries | `hash` | `files` |
|---|---|---|
| `../outside.txt` | `sha256:985bc8dcecaee4913c191e1d3b327a931d48951f486500edd41ab73a57918030` | `../outside.txt` - |
| `/abs/file.txt` | `sha256:d84705e84283af54e8d2e9a3d8f1a7f34c018c3aeb577b80d8186dd3577d841a` | `/abs/file.txt` - |
| `../*.txt`, `/abs/*.txt` | `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | none |
| `src` | `sha256:7aaf195b39732b39c116a660cd4ffe54eae09e8fc8a4970b2d7e295e68ad4892` | `src` - |
| `src/missing.txt` | `sha256:1806de8892c7ca6bae45404c910a7d99b7218bbdbb988a01339e809e98c0f1dc` | `src/missing.txt` - |
| `.\src\one.txt` | `sha256:3cfb4fa0947b1fa72f558e0825b1115022423a0aeea283d1bef4ae6536db3a06` | `src/one.txt` `sha256:7ebb69bac93710c46aa44d35d31ef4965e35c47dd614e1305bfd4a9f96a411ae` |
| `src/one.txt`, `./src/one.txt` | `sha256:3cfb4fa0947b1fa72f558e0825b1115022423a0aeea283d1bef4ae6536db3a06` | `src/one.txt` `sha256:7ebb69bac93710c46aa44d35d31ef4965e35c47dd614e1305bfd4a9f96a411ae` |
| ` src/two/a.txt ` | `sha256:30f9c1fbb55d70fb0e7a241e42ceb8099db0c1fe1d5e8fe749159a2b7964bb7d` | `src/two/a.txt` `sha256:87428fc522803d31065e7bce3cf03fe475096631e5e07bbd7a0fde60c4cf25c7` |
| `src/two/*` | `sha256:30f9c1fbb55d70fb0e7a241e42ceb8099db0c1fe1d5e8fe749159a2b7964bb7d` | `src/two/a.txt` `sha256:87428fc522803d31065e7bce3cf03fe475096631e5e07bbd7a0fde60c4cf25c7` |
| `src/two/deep/?.txt` | `sha256:3515f8747e9ad61510ae928351f0d194a568fb85538f2a36a8cf865bcc42f53a` | `src/two/deep/b.txt` `sha256:0263829989b6fd954f72baaf2fc64bc2e2f01d692d4de72986ea808f6e99813f` |
| `src/two/` | `sha256:aa7da01efad91002a86deb7638a3a1648fea7b55632fc4b30e17e1bb57d74342` | `src/two/a.txt` `sha256:87428fc522803d31065e7bce3cf03fe475096631e5e07bbd7a0fde60c4cf25c7`, `src/two/deep/b.txt` `sha256:0263829989b6fd954f72baaf2fc64bc2e2f01d692d4de72986ea808f6e99813f` |
| `src/two/**/*.txt` | `sha256:aa7da01efad91002a86deb7638a3a1648fea7b55632fc4b30e17e1bb57d74342` | `src/two/a.txt` `sha256:87428fc522803d31065e7bce3cf03fe475096631e5e07bbd7a0fde60c4cf25c7`, `src/two/deep/b.txt` `sha256:0263829989b6fd954f72baaf2fc64bc2e2f01d692d4de72986ea808f6e99813f` |
| `src/**` | `sha256:d21bc7711678dcf1a2bd9bc1c5e7be5282b4baa70f6d001ba39ab0937d5ef4ac` | `src/one.txt` `sha256:7ebb69bac93710c46aa44d35d31ef4965e35c47dd614e1305bfd4a9f96a411ae`, `src/two/a.txt` `sha256:87428fc522803d31065e7bce3cf03fe475096631e5e07bbd7a0fde60c4cf25c7`, `src/two/deep/b.txt` `sha256:0263829989b6fd954f72baaf2fc64bc2e2f01d692d4de72986ea808f6e99813f` |

### Requirement: Done marker scope
`read_done_scope(folder: &Path, task: &str) -> Option<DoneScope>` in
`osq-kernel-storage` SHALL read the scope a task's done marker
`<folder>/.run/done/<task>` records, as TypeScript's `readDoneMarker`
does, and SHALL never fail. `DoneScope` SHALL be public, exported from the
crate root, and derive `Debug`, `Clone`, `PartialEq` and `Eq`. It holds
`scope_hash: String` and `scope_files: BTreeMap<String, Option<String>>`.

It SHALL give `None` when the marker cannot be read as text, when its
frontmatter does not parse through rust-specs `parse_frontmatter`, or when
`scope_hash` is not a non-empty string. Otherwise `scope_hash` is that
string, and `scope_files` holds one entry per key of a `scope_files`
mapping, the key as text (an integer key as its decimal text) and the value
when it is a string, else `None`; `scope_files` is empty when the key is
missing or not a mapping.

`differing_scope_paths(recorded: &BTreeMap<String, Option<String>>,
current: &ScopeHash) -> Vec<String>` in `osq-kernel-storage` SHALL give
the paths whose hash differs, as TypeScript's `findDifferingPaths` does:
for each path in `recorded` or in `current.files`, in byte order and once
each, where a path missing from one side counts as no hash there, it gives
nothing when both hashes are equal, and otherwise `<path> (added)` when the
recorded side has no hash, `<path> (deleted)` when the current side has
none, and `<path> (modified)` else.

#### Scenario: Done marker scope reads
- **WHEN** `read_done_scope` reads task `1` of a scratch change folder whose `.run/done/1` holds the row's text, written with `\n` escapes
- **THEN** it gives the row's result:

| Marker | Result |
|---|---|
| `---\nscope_hash: sha256:aa\nscope_files:\n  src/a.txt: sha256:1\n  src/b.txt: null\n  7: sha256:7\n  src/c.txt: 3\n---\nx\n` | `scope_hash` `sha256:aa`; `scope_files` `7` `sha256:7`, `src/a.txt` `sha256:1`, `src/b.txt` none, `src/c.txt` none |
| `---\nscope_hash: sha256:aa\nscope_files: [a]\n---\n` | `scope_hash` `sha256:aa`; no `scope_files` |
| `---\nscope_hash: sha256:aa\n---\n` | `scope_hash` `sha256:aa`; no `scope_files` |
| `---\nscope_hash: ""\n---\n` | `None` |
| `---\nscope_hash: 5\n---\n` | `None` |
| `no frontmatter\n` | `None` |
| `---\nscope_hash: [\n---\n` | `None` |
| no file | `None` |

#### Scenario: Differing scope paths
- **WHEN** `differing_scope_paths` compares the recorded `b.txt` `sha256:1`, `a.txt` `sha256:2`, `c.txt` none and `d.txt` `sha256:4` with a `ScopeHash` whose `files` are `a.txt` `sha256:9`, `c.txt` `sha256:3`, `d.txt` `sha256:4` and `e.txt` with no hash
- **THEN** it gives `a.txt (modified)`, `b.txt (deleted)` and `c.txt (added)`, in that order

### Requirement: Done marker refresh
`refresh_done_marker(folder: &Path, task: &str, recorded_hash: &str,
current: &ScopeHash, now: &str) -> Result<(), DoneMarkerError>` in
`osq-kernel-storage` SHALL rewrite `<folder>/.run/done/<task>` after a
passing recertification, as TypeScript's `refreshRecertifiedDoneMarker`
does. `DoneMarkerError` SHALL be public, exported from the crate root,
derive `Debug`, `Clone`, `PartialEq` and `Eq`, and implement `Display` and
`std::error::Error`; its display is `cannot read <path>: <io error>` when
the marker cannot be read, `line <n>: <message>` when its frontmatter does
not parse through rust-specs `parse_frontmatter`, and `cannot write
<path>: <io error>` when it cannot be written, where `<path>` is the
marker's path.

The rewrite SHALL keep the marker's body and every frontmatter key in its
place. It sets `original_scope_hash` to `recorded_hash` when that key is
not a non-empty string, then `scope_hash` to `current.hash`, `scope_files`
to a mapping of each of `current.files`' paths to its hash or null,
`scope_resolver` to 2, `recertified_at` to `now`, and
`recertification_count` to one more than its value when that is an integer
above 0, or 1. A key the marker lacks is added at the end in that order.
The marker is written as `---`, a newline, the frontmatter, `---`, a
newline and the body.

The frontmatter SHALL be written as the `yaml` package's `stringify`
writes it: one `<key>: <value>` line per key; a non-empty mapping or list
as a block on the lines below its key, indented two more spaces; a list
item as `- ` and its value, where a mapping or list item starts on the
dash's line and its later lines are indented two past the dash; `{}` for
an empty mapping, `[]` for an empty list, `null`, `true`, `false`, an
integer in decimal and a float as its source text. A key is written as a
string, an integer key as its decimal text. A string is written plain
when it is not empty, starts with an ASCII letter or digit, `.`, `_` or
`/`, holds only ASCII letters and digits and `.`, `_`, `/`, `-`, `+`, `:`
and `@`, does not end with `:`, and is not `null`, `Null`, `NULL`, `true`,
`True`, `TRUE`, `false`, `False`, `FALSE`, an integer, a `0o` octal or
`0x` hex integer, a float such as `1.5`, `.5` or `12e45`, `.inf`, `.Inf`,
`.INF`, `.nan`, `.NaN` or `.NAN`; any other string is written as a JSON
string.

#### Scenario: Refreshed marker text
- **WHEN** a scratch change folder's `.run/done/4` holds `---`, `scope_hash: sha256:2222222222222222222222222222222222222222222222222222222222222222`, the row's frontmatter lines, `---` and `2026-10-01T10:00:00.000Z`, each line followed by a newline, and `refresh_done_marker` runs for task `4` with that recorded hash, `task_scope_hash` of a new copy of `tests/fixtures/scope-project/` with the entry `src/one.txt`, and the time `2026-10-24T08:00:00.000Z`
- **THEN** the marker's lines start with `---`, `scope_hash: sha256:3cfb4fa0947b1fa72f558e0825b1115022423a0aeea283d1bef4ae6536db3a06` and the row's lines:

| Frontmatter lines | Lines |
|---|---|
| `flag: true` | `flag: true` |
| `note: ""` | `note: ""` |
| `stamp: "0x1f"` | `stamp: "0x1f"` |
| `stamp: "12e45"` | `stamp: "12e45"` |
| `stamp: "-1"` | `stamp: "-1"` |
| `stamp: "True"` | `stamp: "True"` |
| `stamp: "a:"` | `stamp: "a:"` |
| `stamp: a.b/c_d-e+f:g@h` | `stamp: a.b/c_d-e+f:g@h` |
| `stamp: 1.2.3` | `stamp: 1.2.3` |
| `nothing:` | `nothing: null` |
| `list: [{a: 1, b: [x]}, [y, z], {}, []]` | `list:`, `  - a: 1`, `    b:`, `      - x`, `  - - y`, `    - z`, `  - {}`, `  - []` |
| `nested: {a: {b: c}}` | `nested:`, `  a:`, `    b: c` |
| `codes: {7: seven}` | `codes:`, `  "7": seven` |
| `recertification_count: 0` | `recertification_count: 1`, `original_scope_hash: sha256:2222222222222222222222222222222222222222222222222222222222222222` |
| `recertification_count: "3"` | `recertification_count: 1`, `original_scope_hash: sha256:2222222222222222222222222222222222222222222222222222222222222222` |
| `original_scope_hash: ""` | `original_scope_hash: sha256:2222222222222222222222222222222222222222222222222222222222222222`, `scope_files:` |
| `recertification_count: 4`, `original_scope_hash: sha256:1111` | `recertification_count: 5`, `original_scope_hash: sha256:1111`, `scope_files:` |

#### Scenario: Refreshed marker tail
- **WHEN** `refresh_done_marker` runs as "Refreshed marker text" runs it with the frontmatter line `flag: true`
- **THEN** the marker is `---\nscope_hash: sha256:3cfb4fa0947b1fa72f558e0825b1115022423a0aeea283d1bef4ae6536db3a06\nflag: true\noriginal_scope_hash: sha256:2222222222222222222222222222222222222222222222222222222222222222\nscope_files:\n  src/one.txt: sha256:7ebb69bac93710c46aa44d35d31ef4965e35c47dd614e1305bfd4a9f96a411ae\nscope_resolver: 2\nrecertified_at: 2026-10-24T08:00:00.000Z\nrecertification_count: 1\n---\n2026-10-01T10:00:00.000Z\n`, written with `\n` escapes

#### Scenario: Marker that cannot refresh
- **WHEN** `refresh_done_marker` runs for task `4` of a scratch change folder whose `.run/done/4` is the row's
- **THEN** it gives a `DoneMarkerError` whose display starts with the row's text and leaves the folder's files as they were:

| Marker | Display starts |
|---|---|
| missing | `cannot read <folder>/.run/done/4: ` |
| `---\nscope_hash: [\n---\n` | `line ` |
| a folder | `cannot read <folder>/.run/done/4: ` |

### Requirement: Planning token models
`planning_token_models(folder: &Path) -> Vec<String>` in
`osq-kernel-storage`, exported from the crate root, SHALL return the models
of a change folder's planning sessions that recorded tokens, as
TypeScript's `findUnpricedPlanningModels` finds them before it drops the
priced ones. It reads `<folder>/.run/plan.jsonl`; a missing or unreadable
file gives no models.

As TypeScript's `parsePlanRecords` reads the file, each line that is not
blank is parsed as JSON, and it is a record only when it is an object
whose `type` is `plan_started` or `plan_exited`, whose `sessionId` and
`timestamp` are non-empty strings, and whose `data` is an object. Any
other line is skipped. As `correlatePlanSessions` does, the records form
sessions by `sessionId`: a session's start is its first `plan_started`
record and its exit its first `plan_exited` record.

A session counts when its start's `data.model` is a non-empty string and
its exit recorded tokens. An exit recorded tokens when its
`data.usage.inputTokens` or `data.usage.outputTokens` is a finite number
of 0 or more, or when its `data.slice` is a valid slice whose
`tokens.input` or `tokens.output` is a finite number of 0 or more. As
TypeScript's `parsePlanningSlice` reads it, a slice is valid when it is an
object whose `start`, `end` and `approvedAt` are non-empty strings, whose
`turns` and `activeMinutes` are finite numbers of 0 or more, whose
`tokens` is an object, and whose `costSource` is absent, `null`,
`harness` or `price_table`.

The result is the models of the sessions that count, each once, sorted by
bytes.

#### Scenario: Planning token models of a folder
- **WHEN** `planning_token_models` reads a scratch change folder whose `.run/plan.jsonl` holds the row's lines, where `S(<id>, <model>)` stands for `{"type":"plan_started","sessionId":"<id>","timestamp":"2026-01-01T00:00:00Z","data":{"harness":"claude","model":"<model>"}}`, `E(<id>, <data>)` for `{"type":"plan_exited","sessionId":"<id>","timestamp":"2026-01-01T00:01:00Z","data":<data>}`, and `<slice>` for `"start":"a","end":"b","approvedAt":"c","turns":1,"activeMinutes":2`
- **THEN** it returns the row's models:

| Lines | Models |
|---|---|
| no file | none |
| `S(s1, m-b)`, `E(s1, {"usage":{"inputTokens":5}})`, `S(s2, m-a)`, `E(s2, {"usage":{"outputTokens":0}})`, `S(s3, m-b)`, `E(s3, {"usage":{"inputTokens":1}})` | `m-a`, `m-b` |
| `S(s1, m)`, `E(s1, {"usage":{}})` | none |
| `S(s1, m)` | none |
| `S(s1, m)`, `E(s1, {"usage":{"inputTokens":-1,"outputTokens":"5"}})` | none |
| `S(s1, m)`, `E(s1, {"usage":{},"slice":{<slice>,"tokens":{"output":3},"costSource":null}})` | `m` |
| `S(s1, m)`, `E(s1, {"usage":{},"slice":{<slice>,"tokens":{"input":3},"costSource":"price_table"}})` | `m` |
| `S(s1, m)`, `E(s1, {"usage":{},"slice":{<slice>,"tokens":{"input":3},"costSource":"guess"}})` | none |
| `S(s1, m)`, `E(s1, {"usage":{},"slice":{"start":"a","end":"b","approvedAt":"","turns":1,"activeMinutes":2,"tokens":{"input":3}}})` | none |
| `S(s1, m)`, `E(s1, {"usage":{},"slice":{<slice>,"tokens":{"input":null,"reasoning":4}}})` | none |
| `S(s1, )`, `E(s1, {"usage":{"inputTokens":5}})` | none |
| `S(s1, first)`, `S(s1, second)`, `E(s1, {"usage":{}})`, `E(s1, {"usage":{"inputTokens":5}})` | none |
| `S(s1, first)`, `S(s1, second)`, `E(s1, {"usage":{"inputTokens":5}})` | `first` |
| `not json`, blank line, `{"type":"plan_started","sessionId":"","timestamp":"t","data":{"model":"x"}}`, `{"type":"plan_ready","sessionId":"s9","timestamp":"t","data":{}}`, `S(s1, m)`, `E(s1, {"usage":{"outputTokens":2}})` | `m` |

### Requirement: Durable write
`write_durable(path: &Path, bytes: &[u8]) -> std::io::Result<()>` in
`osq-kernel-storage` SHALL replace the file at `path` with `bytes` so that a
crash leaves either the old file or the new one, as ADR 030 says. It writes
`bytes` to `.<file name>.<pid>-<n>.tmp` in the same folder, with this
process's id and a number no other write of the process uses, calls
`sync_all` on it, renames it over `path`, and on Unix opens the folder and
calls `sync_all` on it. So two writers of one file, in one process or two,
never take each other's bytes, and the last one to rename wins. It creates no folder. When a step fails it returns that error, and
removes the temporary file when the rename did not happen.

#### Scenario: Durable writes
- **WHEN** `write_durable` writes `new\n` to the row's path in a new folder under `CARGO_TARGET_TMPDIR`
- **THEN** it gives the row's result, and the folder holds no name that ends in `.tmp` afterwards:

| Path | Before | Result |
|---|---|---|
| `cursor` in the folder | no file | `Ok`, and `cursor` holds `new\n` |
| `cursor` in the folder | `cursor` holding `old\n` | `Ok`, and `cursor` holds `new\n` |
| `missing/cursor` in the folder | no `missing` folder | an `Err` of kind `NotFound`, and no `missing` folder |
| `cursor` in the folder | `cursor` is a folder | an `Err`, and `cursor` is still a folder |

#### Scenario: Two writers of one file
- **WHEN** four threads each write a text of their own to the same path 50 times at once
- **THEN** no write fails, the file holds one of the four texts whole, and the folder holds no name that ends in `.tmp`

### Requirement: Latest validation
`read_latest_validation(folder: &Path) -> Option<ValidationRun>` SHALL give
the latest readable `validator_ran` event in the folder's
`.run/events/change.jsonl`, as TypeScript's `latestForChange` in
`src/core/report/report-validation.ts` reads it, and never fail.
`ValidationRun` holds `outcome: String` and `findings: u64`. A line is
passed over when it is not a JSON object, its `type` is not
`validator_ran`, its `timestamp` does not read with `timestamp_ms`, its
`data` is not an object, or its `data.outcome` is not a string that is
non-empty once trimmed. A run's `outcome` is that string trimmed, and its
`findings` is the length of `data.findings` when the outcome is `validated`
and `findings` is an array, else 0. Of the readable runs, the one with the
greatest timestamp wins, and of runs with equal timestamps the later line
wins. A missing file, or one with no readable run, gives `None`.

#### Scenario: Latest validator runs
- **WHEN** `read_latest_validation` reads a folder whose `change.jsonl` holds the row's lines, each `validator_ran` unless the row says otherwise
- **THEN** it gives the row's result:

| Lines | Result |
|---|---|
| `failed` at 11:01, then `validated` with 2 findings at 11:05 | `validated`, 2 |
| `timed_out` at 09:05, then `validated` with 1 finding at 09:00 | `timed_out`, 0 |
| `validated` with 3 findings, then ` failed ` with 1 finding, both at 09:00 | `failed`, 0 |
| `validated` whose `findings` is an object | `validated`, 0 |
| outcome `  `; `validated` at the timestamp `yesterday`; the text `not json`; `data` the string `validated` | `None` |
| one `archived` line | `None` |
| no file | `None` |

### Requirement: Task event files
`read_task_event_files(folder: &Path) -> Vec<TaskEventFile>` SHALL give one
entry per task file of the folder, a file directly under `tasks/` whose name
ends with `.md`, in byte order of the names, and never fail. `TaskEventFile`
holds `id: String`, the name without `.md`, and `events: bool`, whether
`.run/events/<id>.jsonl` exists, as TypeScript's `buildMetricsReport` checks
it. A folder with no `tasks/` gives none.

#### Scenario: Task event files of a change
- **WHEN** `read_task_event_files` reads the folder `305-active` of `tests/fixtures/task-event-files`, holding `tasks/1.md`, `tasks/10.md`, `tasks/2.md`, `tasks/notes.txt`, and `.run/events/2.jsonl`, `.run/events/10.jsonl` and `.run/events/change.jsonl`, and then a folder with no `tasks/`
- **THEN** the first gives `1` without events, `10` with events and `2` with events, in that order, and the second gives none

### Requirement: Capability sidecars
`read_capability_sidecars(root: &Path) -> Option<CapabilitySidecars>`
SHALL split the root's living capabilities by whether each has a sidecar,
as TypeScript's `collectCapabilityCoverage` in `src/core/report/report.ts`
does, and never fail. A living capability is a folder directly under
`<root>/openspec/specs/` holding `spec.md`. `CapabilitySidecars` holds
`with_sidecar` and `without_sidecar`, the names of those whose folder holds
`osq.yml` and of the rest, each in byte order. With no living capability it
SHALL give `None`.

#### Scenario: Sidecars of the living specs
- **WHEN** `read_capability_sidecars` reads `tests/fixtures/task-event-files`, whose `openspec/specs/` holds `alpha/spec.md` and `alpha/osq.yml`, `beta/spec.md`, `notes/osq.yml` with no `spec.md`, and a file `index.txt`, and then a root with no `openspec/specs/`
- **THEN** the first gives `with_sidecar` `alpha` and `without_sidecar` `beta`, and the second gives `None`

### Requirement: Dead marker output
`read_dead_output(folder: &Path, task: &str) -> Option<String>` in
`osq-kernel-storage`, exported from the crate root, SHALL return the body
of `<folder>/.run/dead/<task>.md` after `markdown_body` and with ANSI escape
codes removed, as "Retry context" reads the body of a retained marker. It
SHALL return `None` when that file cannot be read or the body is empty. It
reads no other file, so a retained `<task>.<n>.md` never counts.

#### Scenario: Dead marker outputs
- **WHEN** `read_dead_output` reads task `1` of a scratch change folder whose `.run/dead/` holds the row's markers
- **THEN** it returns the row's output:

| Markers | Output |
|---|---|
| none | none |
| `1.md` holding `---\nreason: change_verify_red\n---\nerror: one\n` | `error: one\n` |
| `1.md` holding `---\nreason: change_verify_red\n---\n` ESC `[31merror` ESC `[0m: red\n` | `error: red\n` |
| `1.md` holding `no frontmatter\n` | `no frontmatter\n` |
| `1.md` holding `---\nreason: blocked\n---\n` | none |
| `1.1.md` holding `---\nreason: change_verify_red\n---\nerror: one\n` | none |
| `2.md` holding `---\nreason: change_verify_red\n---\nerror: two\n` | none |

### Requirement: Recorded osq pids
`read_recorded_pids(project_root: &Path, home: &Path, folders: &[PathBuf])
-> BTreeSet<u64>` SHALL return every positive pid osq records for a live
run of the project: for each change folder in `folders`, the JSON integer
`pid` of each `.pid` file in `.run/running/` and `.run/locks/`, and the
frontmatter `pid` of `.run/plan-run.md` when its `outcome` is `running`;
and the service and watcher pids `read_watch_state(project_root, home)`
returns. A file that is missing or does not read as described adds
nothing. It does not check whether a pid is alive.

#### Scenario: Recorded pids
- **WHEN** `read_recorded_pids` reads a scratch project whose change folder `001-a` holds `.run/running/1.pid` `{"pid":101,"startedAt":1}`, `.run/locks/2.pid` `{"pid":102}`, `.run/running/3.pid` `not json`, `.run/running/notes.txt` `{"pid":103}` and `.run/plan-run.md` `---\noutcome: running\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 104\n---\n`, whose folder `002-b` holds `.run/running/1.pid` `{"pid":0}` and `.run/plan-run.md` `---\noutcome: ready\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 105\n---\n`, and with a home whose watch state holds no live record
- **THEN** it returns `{101, 102, 104}`

### Requirement: Change id lookup
The storage kernel SHALL find the changes a change id names in a listing a
feature built, with

- `changes_named<'a, T: AsRef<ChangeEntry>>(listing: &'a [T], id: &ChangeId, locations: &[Location]) -> Vec<&'a T>`,
  which keeps, in the listing's order, every item whose entry's `location`
  is one of `locations` and whose `folder` the id names, as rust-core
  "Change ids" says; and
- `find_change<'a, T: AsRef<ChangeEntry>>(listing: &'a [T], query: &str, slug: bool, locations: &[Location]) -> Result<&'a T, ChangeLookupError>`,
  which reads `query` with rust-core `parse_change_id(query, slug)` and
  gives the first item `changes_named` keeps for that id.

`ChangeLookupError` SHALL be `NotAnId(ChangeIdError)` when core refuses the
query, and `NotFound(ChangeNotFound)`, built with rust-core
`ChangeNotFound::new(query, slug)` from the query as given, when no item is
kept. It SHALL implement `std::error::Error`, and its display SHALL be the
held error's display. `ChangeEntry` SHALL implement `AsRef<ChangeEntry>`, so
a listing of entries, of references to entries, or of a feature's own
records that implement `AsRef<ChangeEntry>` all work. Both functions do no
IO. Every Rust feature that finds the change an id names in a listing of
`ChangeEntry` folders SHALL find it through these two functions, and SHALL
keep no loop of its own that matches ids against folders; how a listing is
built stays with each feature.

#### Scenario: Change found by id
- **WHEN** a test runs `find_change` with the row's query, `slug` and locations over the listing, in this order, of the active `001-alpha`, the active `012-beta`, the archived `003-gamma`, the active `004-delta`, the archived `004-delta` and the rejected `005-eps`
- **THEN** it gives the row's item, or a `ChangeLookupError` displayed as the row's text, where `<forms>` is `give the change's number, such as 7 or 007, or its full folder name` and `<slug forms>` is `give the change's number, such as 7 or 007, its full folder name, or that name without its number`:

| Query | Slug | Locations | Result |
|---|---|---|---|
| `1` | false | active | the active `001-alpha` |
| `012-beta` | false | active | the active `012-beta` |
| `3` | false | active | `no change matches "3"; <forms>` |
| `3` | false | active, archived | the archived `003-gamma` |
| `4` | false | archived | the archived `004-delta` |
| `4` | false | active, archived | the active `004-delta` |
| `gamma` | true | archived | the archived `003-gamma` |
| `gamma` | false | archived | `no change matches "gamma"; <forms>` |
| `x` | true | active, archived, rejected | `no change matches "x"; <slug forms>` |
| `5` | false | active, archived | `no change matches "5"; <forms>` |
| `5` | false | rejected | the rejected `005-eps` |
| `1]` | false | active | `"1]" is not a change id; <forms>` |

#### Scenario: Changes named by an id
- **WHEN** a test runs `changes_named` with the number id `4` and the locations active and archived over the listing of "Change found by id", once as a slice of `ChangeEntry` and once as a slice of references to those entries
- **THEN** both give the active `004-delta` and then the archived `004-delta`, and with the number id `9` both give no item

### Requirement: Done marker write
`write_done_marker(folder: &Path, task: &str, current: &ScopeHash, now:
&str) -> Result<(), DoneMarkerError>` in `osq-kernel-storage`, exported from
the crate root, SHALL write `<folder>/.run/done/<task>`, creating its folder,
with the scope a passing task leaves, as TypeScript's `buildDoneMetadata`
records it: `---\n`, then the frontmatter keys `scope_resolver` (`2`),
`scope_hash` (`current.hash`), `exit_code` (`0`) and `scope_files` (each of
`current.files` in order, its path to its hash or `null`), written as
"Done marker refresh" writes its keys, then `---\n`, `now` and a newline.
A write that fails SHALL give the `cannot write <path>: <io error>`
display.

#### Scenario: Written marker reads back
- **WHEN** a test writes a file `a.txt` holding `a\n` in a scratch project, takes `task_scope_hash` of the project with the scope `a.txt` and `gone.txt`, and calls `write_done_marker` on the folder `<scratch>/change` with the task `1`, that hash and the time `2026-01-01T00:00:00.000Z`
- **THEN** `<scratch>/change/.run/done/1` starts with `---\nscope_resolver: 2\n` and ends with `---\n2026-01-01T00:00:00.000Z\n`, and `read_done_scope` of the folder and task `1` gives the hash's `hash` as `scope_hash` and the `scope_files` `a.txt` to the hash's hash of `a.txt` and `gone.txt` to `None`

### Requirement: Line append
`append_line(path: &Path, line: &str) -> std::io::Result<()>` in
`osq-kernel-storage` SHALL be the one way Rust osq appends a line to an
event log or record file, so that each line arrives whole, as ADR 030's
delivery relies on. It refuses a `line` holding `\n` with
`ErrorKind::InvalidInput` and writes nothing. Otherwise it opens `path` to
append, creating the file but no folder, writes `line` followed by `\n` in
one `write` call, and calls `sync_data` on the file. A `write` that takes
fewer bytes than given SHALL return `ErrorKind::WriteZero`. Any other
failed step returns its error.

#### Scenario: Appending lines
- **WHEN** a test calls `append_line` with the row's line on the row's file in a new folder under `CARGO_TARGET_TMPDIR`
- **THEN** it gives the row's result, and the file holds the row's text afterwards:

| File before | Line | Result | File after |
|---|---|---|---|
| missing | `a` | ok | `a\n` |
| `x\n` | `a` | ok | `x\na\n` |
| in a missing folder | `a` | an error of kind `NotFound` | missing |
| `x\n` | `a\nb` | an error of kind `InvalidInput` | `x\n` |

#### Scenario: Concurrent appends keep lines whole
- **WHEN** 8 threads each call `append_line` 200 times on one file, each line being the thread's number, `-`, the call's number and `-`, padded with `x` to 1000 bytes
- **THEN** the file holds exactly 1600 lines, each one 1000 bytes long and one of the lines written, and every line written appears exactly once

### Requirement: Marker writes
Rust osq SHALL write each marker, a state file under a change's `.run/`
folder that osq reads back, through `write_durable`, so a crash leaves the
old marker or the new one. The markers are `approved`, `base`, `approver`,
`requirements-base`, `stacked-on`, `rejected.md`, `paused.md`,
`done/<task>`, `dead/<task>.md`, `regressed/<task>.md`,
`regressed/change.md` and `archive-specs.json`. Each writer SHALL create
the marker's folder as it does today and write the same bytes, so every
file each command writes is unchanged. A running lock,
`running/<task>.pid`, keeps its exclusive create, since that is its point,
and a rollback that puts back an earlier file is not a marker write.

#### Scenario: Markers are unchanged
- **WHEN** the tests of the run, approve, retry and archive features and of the storage and sync kernels run, with their goldens
- **THEN** each passes unchanged, so every marker and event file they compare holds the same bytes as before

### Requirement: Plan run record
`osq-kernel-storage` SHALL read and write a change folder's
`.run/plan-run.md` as TypeScript's `readPlanRunRecord` and
`writePlanRunRecord` do. `PlanRunRecord` SHALL be public, exported from the
crate root, derive `Debug`, `Clone`, `PartialEq` and `Eq`, and hold
`outcome: AutoSteerOutcome` from osq-core, `changed: Vec<String>`, `at:
String`, `pid: Option<u32>`, `hash: Option<String>` and `detail:
Option<String>`.

`write_plan_run(folder: &Path, record: &PlanRunRecord) -> io::Result<()>`
SHALL create `<folder>/.run/` when needed and write the file through
`write_durable`, with the bytes TypeScript's `writePlanRunRecord` writes for
the same record: `---\n`, the frontmatter keys `outcome`, `changed`, `at`,
then `pid` and `hash` only when set, as the `yaml` package's `stringify`
writes them, `---\n`, then the detail followed by `\n` unless it already
ends with one, or nothing when there is no detail.

`read_plan_run_record(folder: &Path) -> Option<PlanRunRecord>` SHALL return
`None` for a missing or unreadable file, a frontmatter that does not parse,
an `outcome` that is not one of `AutoSteerOutcome`'s values, a `changed`
that is not a list of strings, or an `at` that is not a string. `pid` and
`hash` are read when they are an integer and a string. `detail` is the body
with one trailing `\n` removed, and `None` when the body is empty or only
whitespace.

`read_plan_run(folder: &Path, proc_root: &Path) -> Option<PlanRunRecord>`
SHALL give the planner run that counts for an unapproved change, as
TypeScript's `currentPlanRun` does for one: `None` when the folder holds
`.run/approved` or no record. A `running` record counts as it is while its
`pid` is set and `<proc_root>/<pid>` exists. Otherwise it reads as `failed`,
with the record's `changed` and `at`, no `pid`, and the detail
`interrupted: the planner process stopped`, and the file is left unchanged.
Any other record counts only while its `hash` equals the text of
`change_folder_seal` for the folder, and is `None` otherwise.

#### Scenario: Plan run records match TypeScript
- **WHEN** `write_plan_run` writes each record of the TypeScript-printed fixtures, and `read_plan_run_record` reads each fixture file
- **THEN** each file it writes is byte for byte the fixture TypeScript's `writePlanRunRecord` printed for that record, and each read gives the fixture's record:

| Record |
|---|
| outcome `running`, no changed paths, at `2026-11-21T10:00:00.000Z`, pid 4242 |
| outcome `ready`, changed `proposal.md` and `tasks/1.md`, at `2026-11-21T10:30:00.000Z`, hash `sha256:ab` |
| outcome `lint_red`, changed `proposal.md`, at `2026-11-21T10:30:00.000Z`, hash `sha256:ab`, detail `- proposal.md: missing ## Surface` |
| outcome `failed`, no changed paths, at `2026-11-21T10:30:00.000Z`, detail `pi exited 1\n` |

#### Scenario: Plan run records that do not read
- **WHEN** `read_plan_run_record` reads a scratch change folder whose `.run/plan-run.md` is the row's text
- **THEN** it returns `None`:

| Text |
|---|
| no file |
| `---\noutcome: done\nchanged: []\nat: 2026-11-21T10:00:00.000Z\n---\n` |
| `---\noutcome: ready\nchanged: proposal.md\nat: 2026-11-21T10:00:00.000Z\n---\n` |
| `---\noutcome: ready\nchanged: []\n---\n` |
| `---\noutcome: [\n---\n` |

#### Scenario: The planner run that counts
- **WHEN** `read_plan_run` reads a scratch change folder holding the row's files, with a scratch proc root that holds a folder named `4242` only
- **THEN** it returns the row's result:

| Files | Result |
|---|---|
| no `.run/plan-run.md` | `None` |
| a `running` record with pid 4242 | that record |
| a `running` record with pid 4243 | outcome `failed`, the record's changed paths and at, no pid, detail `interrupted: the planner process stopped` |
| a `running` record with no pid | outcome `failed`, detail `interrupted: the planner process stopped` |
| a `ready` record whose hash is the folder's seal text | that record |
| a `ready` record whose hash differs from the folder's seal text | `None` |
| `.run/approved` and a `running` record with pid 4242 | `None` |

### Requirement: Queue approval record
`osq-kernel-storage` SHALL read and write `<project_root>/openspec/.run/queue-approval.md`
as TypeScript's `readQueueApproval` and `writeQueueApproval` do. These
items SHALL be public and exported from the crate root:

- `QueueApproval`, deriving `Debug`, `Clone`, `PartialEq` and `Eq`, holding `approved_at: String`, `approver: String`, `items: Vec<QueueApprovalEntry>` and `hash: String`.
- `QueueApprovalEntry`, deriving the same traits, holding `slug: String` and `hash: String`.
- `ItemApproval`, an enum deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, with the variants `Approved`, `Changed` and `Unapproved`.

`write_queue_approval(project_root: &Path, items: &[QueueApprovalEntry],
approver: &str, approved_at: &str) -> io::Result<QueueApproval>` SHALL
create `openspec/.run/` when needed and write the file through
`write_durable`, with the bytes TypeScript's `writeQueueApproval` writes for
the same arguments: `---\n`, the keys `approved_at`, `approver` and `items`
as the `yaml` package's `stringify` writes them, then `---\n`. `items` is
`items: {}` when there is none, and otherwise `items:` followed by one
`  <slug>: <hash>` line per entry. The entries keep their given order,
except that a slug that is a canonical decimal integer below 4294967295,
with no leading zero unless it is `0`, comes first, in ascending numeric
order, as JavaScript orders an object's keys. A slug is written in double
quotes when YAML's core schema would read it as something other than a
string: `true`, `false`, `null`, digits only, `0x` and hex digits, `0o` and
octal digits, and digits, `e`, an optional `-` and digits. Every other slug
is written plain. The approver is written as `""` when empty and otherwise
as the `yaml` package writes a string, which the fixtures fix. It SHALL
return the record it wrote, whose `hash` is `sha256:` followed by the 64
lowercase hexadecimal digits of the SHA-256 of the bytes written, and whose
`items` are the given entries in the given order.

`read_queue_approval(project_root: &Path) -> Option<QueueApproval>` SHALL
return `None` when the file is missing or cannot be read, when its
frontmatter does not parse, when `approved_at` or `approver` is not a
string, when `items` is not a mapping, or when a value in `items` is not a
string. A key in `items` is read as its text, whether written as a string
or as an integer. `hash` is the SHA-256 of the file's text, written as
above, and `items` are in the file's order.

`item_approval(approval: Option<&QueueApproval>, slug: &str, hash: &str)
-> ItemApproval` SHALL return `Unapproved` without a record or when the
record names no entry with that slug, `Approved` when the entry's hash
equals `hash`, and `Changed` otherwise.

#### Scenario: Queue approval records match TypeScript
- **WHEN** `write_queue_approval` writes each row's arguments in a scratch project, and `read_queue_approval` then reads the file back
- **THEN** the file is byte for byte the fixture TypeScript's `writeQueueApproval` printed for that row, the returned record and the read record both have the fixture's `sha256:` hash, and the read record holds the row's approver, time and every entry with its hash:

| Approver | Approved at | Entries |
|---|---|---|
| `Ann Example <ann@example.com>` | `2026-11-22T10:00:00.000Z` | `alpha` `sha256:aa`, `2-b` `sha256:bb`, `123` `sha256:cc` |
| empty | `2026-11-22T10:00:00.000Z` | none |
| `Ann: "Q" <a@b>` | `2026-11-22T10:00:00.000Z` | `true` `sha256:dd`, `null` `sha256:ee` |
| `x #y` | `2026-11-22T10:00:00.000Z` | `zz` `h`, `10` `h`, `2` `h`, `01` `h`, `4294967295` `h`, `1e3` `h`, `1e-3` `h`, `0x1f` `h`, `0o7` `h`, `0b1` `h`, `false` `h`, `nan` `h`, `yes` `h`, `1-2` `h` |

#### Scenario: Queue approval records that do not read
- **WHEN** `read_queue_approval` reads a scratch project whose `openspec/.run/queue-approval.md` is the row's text
- **THEN** it returns `None`:

| Text |
|---|
| no file |
| `---\napprover: a\nitems: {}\n---\n` |
| `---\napproved_at: t\nitems: {}\n---\n` |
| `---\napproved_at: t\napprover: a\nitems: []\n---\n` |
| `---\napproved_at: t\napprover: a\nitems:\n  a: [x]\n---\n` |
| `---\napproved_at: [\n---\n` |

#### Scenario: Item approval
- **WHEN** `item_approval` checks the slug `a` with the hash `sha256:1` against the row's record
- **THEN** it returns the row's approval:

| Record | Approval |
|---|---|
| none | `Unapproved` |
| entries `b` `sha256:1` | `Unapproved` |
| entries `a` `sha256:1` | `Approved` |
| entries `a` `sha256:2` | `Changed` |

### Requirement: Queue item hashes
`read_queue_entries(project_root: &Path) -> Vec<QueueEntry>` in
`osq-kernel-storage` SHALL read `<project_root>/openspec/queue.md` as
"Queue item titles" does and return one `QueueEntry` per item, in file
order, with no item under the same conditions. `QueueEntry` SHALL be
public, exported from the crate root, derive `Debug`, `Clone`, `PartialEq`
and `Eq`, and hold `slug: String`, `title: String` and `hash: String`, the
hash rust-plan "Queue item hash" defines: `sha256:` followed by the 64
lowercase hexadecimal digits of the SHA-256 of the item's raw text, from the
start of its heading line up to the start of the next item's heading line
or the end of the file. `read_queue_titles` SHALL keep returning the same
titles.

#### Scenario: Queue entries carry their hash
- **WHEN** `read_queue_entries` reads a scratch project whose `openspec/queue.md` is `# q\n\n## [a] First item\n\nDepends on: nothing\n\nA brief.\n`, written with `\n` escapes
- **THEN** it returns one entry with slug `a`, title `First item` and hash `sha256:c35d97849fbe6b40784be4564395126955b5465cb25c063c92e0a37cd2609dcb`

#### Scenario: Unreadable queue has no entries
- **WHEN** `read_queue_entries` reads a scratch project with no `openspec/queue.md`, and then one whose queue holds `## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n`
- **THEN** it returns no entry both times

### Requirement: Autopilot marker record
`read_autopilot_marker(folder: &Path) -> Option<AutopilotMarker>` and
`write_autopilot_marker(folder: &Path, marker: &AutopilotMarker) -> io::Result<()>`
in `osq-kernel-storage` SHALL read and write a change folder's
`.run/autopilot.md`, the marker ADR 033 decision 5 names, as TypeScript's
`readAutopilotMarker` and `writeAutopilotMarker` in
`src/core/status/autopilot-marker.ts` do, so either osq reads the other's
marker (ADR 025). `AutopilotMarker` SHALL be public, exported from the
crate root with both functions, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `item: String`, `queue_approval: String`,
`created_at: String`, `planner_started_at: Option<String>` and
`approved_at: Option<String>`.

`write_autopilot_marker` SHALL create `.run/` when it is missing and write,
through `write_durable`, `---`, a newline, the frontmatter TypeScript's
`YAML.stringify` gives for the keys `item`, `queue_approval` and
`created_at`, then `planner_started_at` and `approved_at` when they are
`Some`, with its trailing newline removed, a newline, `---` and a newline.
`read_autopilot_marker` SHALL read the frontmatter with the crate's one
frontmatter reader and give `None` when the file is missing or cannot be
read, when its frontmatter does not parse, or when `item`,
`queue_approval` or `created_at` is not a string. `planner_started_at` and
`approved_at` are `None` when absent or not strings.

#### Scenario: Autopilot markers match TypeScript
- **WHEN** `write_autopilot_marker` writes each row's marker into a scratch change folder with no `.run/` folder, and `read_autopilot_marker` reads it back
- **THEN** the folder's `.run/autopilot.md` equals, byte for byte, the row's file in `crates/kernel/storage/tests/fixtures/autopilot/`, which TypeScript's `writeAutopilotMarker` printed for the same marker, and the marker read back equals the row's marker:

| File | Item | Queue approval | Created at | Planner started at | Approved at |
|---|---|---|---|---|---|
| `marker-created.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | none | none |
| `marker-started.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | `2026-11-29T10:00:05.000Z` | none |
| `marker-approved.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | `2026-11-29T10:00:05.000Z` | `2026-11-29T11:00:00.000Z` |
| `marker-numeric.md` | `123` | `sha256:1` | `2026-11-29T10:00:00.000Z` | none | none |
| `marker-null.md` | `null` | `sha256:1` | `2026-11-29T10:00:00.000Z` | none | none |

#### Scenario: Autopilot markers that do not read
- **WHEN** `read_autopilot_marker` reads a scratch change folder whose `.run/autopilot.md` is the row's text, written with `\n` escapes
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| no file | `None` |
| `---\nitem: a\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n` | `None` |
| `---\nitem: a\nqueue_approval: 7\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n` | `None` |
| `---\nitem: [\n---\n` | `None` |
| `---\nitem: a\nqueue_approval: sha256:1\ncreated_at: 2026-11-29T10:00:00.000Z\napproved_at: 5\n---\n` | item `a`, queue approval `sha256:1`, created at `2026-11-29T10:00:00.000Z`, no planner start, no approval time |

### Requirement: Autopilot stop writer
`write_autopilot_stop(project_root: &Path, stop: &AutopilotStop) -> io::Result<()>`
in `osq-kernel-storage`, exported from the crate root, SHALL write
`<project_root>/openspec/.run/autopilot-stop.md` as TypeScript's
`writeAutopilotStop` in `src/core/status/autopilot-stop.ts` does, creating
`openspec/.run/` when it is missing, through `write_durable`: `---`, a
newline, the frontmatter TypeScript's `YAML.stringify` gives for the keys
`reason`, `item`, `change` when it is `Some`, `command` and `at`, with its
trailing newline removed, a newline, `---`, a newline, and the detail, with
a newline added when it does not end in one, or nothing when it is `None`
or empty. rust-storage "Autopilot stop record" reads it back.

#### Scenario: Autopilot stops match TypeScript
- **WHEN** `write_autopilot_stop` writes each row's stop into a scratch project with no `openspec/.run/` folder, and `read_autopilot_stop` reads it back
- **THEN** the project's `openspec/.run/autopilot-stop.md` equals, byte for byte, the row's file in `crates/kernel/storage/tests/fixtures/autopilot/`, which TypeScript's `writeAutopilotStop` printed for the same stop, and the stop read back equals the row's stop, at `2026-11-29T10:00:00.000Z` in each row:

| File | Reason | Item | Change | Command | Detail |
|---|---|---|---|---|---|
| `stop-queue-unreadable.md` | `queue_unreadable` | empty | none | `osq queue approve` | `openspec/queue.md: malformed queue item heading "## [a]"` |
| `stop-halted.md` | `halted` | `stopped-item` | `040` | `osq retry 040 1` | `task 1 died:\n  verify_red` |
| `stop-no-detail.md` | `not_approved` | `a` | none | `osq queue approve` | none |

### Requirement: Stack circles
`read_stack_circles` SHALL give the circles rust-core "Stack circle rule"
finds among the stacked approvals in the folders it is given, the ones directly
under rust-vcs `stacked_root`. A folder `<path>/<f>` is the stacked approval
`<f>`, whose lines are those of
`<path>/<f>/openspec/changes/<f>/.run/stacked-on`. A folder whose file is
missing or cannot be read as text is left out. It reads no git and writes
nothing.

#### Scenario: Circles on disk
- **WHEN** `read_stack_circles` reads the stacked folders `001-a`, whose file holds `002-b x overlap c`, and `002-b`, whose file is as the row says
- **THEN** it gives the row's circles:

| `002-b`'s file | Circles |
|---|---|
| holds `001-a x` | one, with the folders `001-a` and `002-b`, reject `002-b` |
| holds nothing | none |
| missing | none |
| holds the one byte `0xff`, then ` x` | none |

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
git" when they are missing. It SHALL NOT create the change folder: when that is
missing it gives the error and makes nothing, because a change that was moved
away must not come back. rust-loop "Change lock" decides who waits and who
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
- **WHEN** a test opens the lock of a change whose folder has no `.run/` folder, writes `mine\n` to `.run/.gitignore` and opens the lock again
- **THEN** after the first opening that file holds `/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n`, and after the second it still holds `mine\n`

#### Scenario: Locks that do not open
- **WHEN** `.run/delivery.lock` is a folder and a test opens the change's lock, and then the lock of a change whose folder does not exist
- **THEN** each gives an error, and the missing change folder is still missing

### Requirement: History tables
`HISTORY_TABLES` in `osq-kernel-storage` SHALL be the list of tables a query
may read: sixteen `HistoryTable` values, each a `name` and its `columns`, in
the order of TypeScript's `HISTORY_TABLES` in
`src/core/report/query-tables.ts`, with the columns "Read model tables"
creates.

#### Scenario: History table list
- **WHEN** a test reads `HISTORY_TABLES`, and runs `SELECT * FROM <name>` with `query_history` for each
- **THEN** the names are `changes`, `requirements`, `tasks`, `dead_attempts`, `disclosures`, `notices`, `validator_runs`, `validator_findings`, `focused_runs`, `mutation_picks`, `mutation_survivors`, `link_findings`, `task_outcomes`, `pauses`, `recertifications` and `manual_edits`, in that order, and each query's columns equal the table's

### Requirement: History query
`query_history(root: &Path, select: &str) -> Result<HistoryRows,
HistoryQueryError>` SHALL be the one way to run a select over a project's
history. It checks the select as "History query refusals" says, creates
`<root>/.osq/` and writes `<root>/.osq/.gitignore` holding `*` and a newline
when that file is missing, builds the read model at
`<root>/.osq/read-model.sqlite`, and runs the select on it.

`HistoryRows` SHALL hold the `columns` as the select names them and the
`rows`, each with one `HistoryValue` per column: `Null`, `Integer(i64)`,
`Real(f64)`, `Text(String)`, with bytes that are not UTF-8 replaced, or
`Blob(Vec<u8>)`. No type of SQLite SHALL be part of it. A folder, a read
model or a row that cannot be read or written SHALL be
`HistoryQueryError::Failed` with the cause's text. Both errors display as
their text.

#### Scenario: History query values
- **WHEN** `query_history` runs `SELECT id, title, NULL AS n, 7 AS i, 1.5 AS r, x'0102' AS b, CAST(x'ff61' AS TEXT) AS t FROM changes; `, with its trailing space, on a scratch project whose one archived change `001-first` is titled `First`, and then `SELECT id FROM changes WHERE id = 'x'`
- **THEN** the first gives those seven columns and one row of the texts `001` and `First`, `Null`, `Integer(7)`, `Real(1.5)`, `Blob` of the bytes 1 and 2, and the text of U+FFFD and `a`; the second gives the column `id` and no rows

#### Scenario: History query cache
- **WHEN** `query_history` runs on a scratch project with no `.osq` folder, and again after its `.osq/.gitignore` was changed to `keep` and a newline
- **THEN** the first run leaves `.osq/read-model.sqlite` and a `.gitignore` holding `*` and a newline, and the second leaves the changed file as it is

#### Scenario: Failed history queries
- **WHEN** `query_history` runs `SELECT abs(-9223372036854775808)`, and a select on a project where `.osq` is a file
- **THEN** the first is `Failed` with `integer overflow`, and the second is `Failed`

### Requirement: History query refusals
Before it writes a file, `query_history` SHALL prepare the first statement of
the select on an in-memory database holding only `HISTORY_TABLES`, under an
authorizer that allows a select, a function, a recursive common table
expression and a read of one of those tables, and denies every other action,
remembering the first one. It SHALL prepare under the same authorizer on the
read model. What cannot be prepared SHALL be `HistoryQueryError::Refused`
with the first denial's cause, or SQLite's message when nothing was denied. A
select that, without trailing whitespace and then at most one `;`, is longer
than its prepared statement trimmed the same way holds a second statement and
is refused too.

#### Scenario: Refused history queries
- **WHEN** `query_history` runs the row's select on a scratch project
- **THEN** it is `Refused` with the row's cause, and the project has no `.osq` folder:

| Select | Cause |
|---|---|
| `INSERT INTO changes (id) VALUES ('9')` | `the statement would write to the database` |
| `UPDATE tasks SET done = 1` | `the statement would write to the database` |
| `DELETE FROM changes` | `the statement would write to the database` |
| `DROP TABLE changes` | `the statement would write to the database` |
| `PRAGMA table_info(changes)` | `the statement would run a pragma` |
| `ATTACH DATABASE 'other.db' AS other` | `the statement would attach a database` |
| `DETACH DATABASE other` | `the statement would attach a database` |
| `SELECT name FROM sqlite_master` | `the statement would read a table osq does not expose (sqlite_master)` |
| `BEGIN` | `the statement is not a read-only SELECT over the history tables` |
| `SELECT 1; SELECT 2` | `the input holds a second statement after the first` |
| `SELECT 1;;` | `the input holds a second statement after the first` |
| `;` | `The SQL query contains no statements.` |
| `SELECT nope FROM changes` | `no such column: nope` |

### Requirement: SQLite only in storage
No crate of the workspace but `osq-kernel-storage` SHALL depend directly on
`rusqlite`, dev and build dependencies included, as ADR 034 section 1 says,
so another database changes that crate alone. A corpus test SHALL check it
with rust-linter "Direct dependents".

#### Scenario: Only storage depends on rusqlite
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `rusqlite`
- **THEN** it gives `osq-kernel-storage` alone

### Requirement: Read model updates
`build_read_model` SHALL keep the rows of a change from the database already at
`db_path` when the change is as it was at that build, and read only the others.
The database it leaves SHALL hold the same rows in the same order as one built at
a path where no file exists.

- A change is as it was when each file under its folder, hidden ones included, has
  the same path, size and modification time, no file came or went, and the folder is
  still archived, or still rejected.
- A change is always read when one of its files has a modification time less than two
  seconds before the build or after it, when a file's size or time cannot be read, and
  when an archived and a rejected folder share its name.
- Every change is read when the trial labels, the manual edit records, the ownership of
  the living specs or the osq program itself differ from those of that build, and when
  the file at `db_path` is missing, is no database or does not say what it was built from.
- When every archived and rejected change is as it was, the file SHALL not be written.

The database SHALL record for this one digest of what all rows share, in the table
`model_basis`, and one stamp per change, in the table `model_changes`. Neither is one of
`HISTORY_TABLES`.

A build SHALL hold an exclusive lock on the file `db_path` with `.lock` appended from its
start to its end, so that builds of one database run one after another, in one process or
in several.

#### Scenario: Updated model equals a new one
- **WHEN** a property test makes any sequence of up to 11 edits in a scratch project holding the `history`, `files` and `spec-tables` fixtures: writing a proposal long ago or just now, adding a task, moving a change folder between active, archived and rejected, removing one, and changing a label, an ownership or a manual edit
- **THEN** after each edit, `build_read_model` over the model of before gives the same rows in the same order in every table of `HISTORY_TABLES` as it does at a path without a file

#### Scenario: Unchanged changes keep their rows
- **WHEN** a model of that project, whose files are all old, gets another text written over every `changes` title and `notices` outcome, and `build_read_model` runs twice: at once, and after one change's proposal was replaced by one of the same size with another time, a file was added deep in a second change's `.run/logs/` and a task file of a third was removed
- **THEN** the first run leaves the database file byte for byte as it was, and after the second the written text is gone from those three changes and still there for every other

#### Scenario: Files written just now
- **WHEN** the same is done with a change whose proposal was written at the time of the build, one hour after it, and one hour before it, and with a change folder that is both archived and rejected
- **THEN** a second build reads the change again in every case but the proposal of one hour before, and keeps the rows of the others

#### Scenario: Shared facts that differ
- **WHEN** the same is done and then a trial label, a capability's ownership or a manual edit record changes, `model_basis` holds another digest, that table is missing, or the file holds a text that is no database
- **THEN** the next build gives the rows of a new model, and no written text is left

#### Scenario: Failed update
- **WHEN** the same is done and one change then gets an event file with a line that is refused
- **THEN** the build fails and the database holds the written text for every change

#### Scenario: Builds at the same time
- **WHEN** a test holds the lock file's lock while a second thread builds, then lets it go; and eight threads build a missing database at once
- **THEN** the build has not ended 300 ms after it started and succeeds once the lock is free, and all eight succeed

### Requirement: Failed archive record
`archive_tried(folder: &Path) -> bool` in `osq-kernel-storage`, exported from
the crate root, SHALL say whether a change folder's `.run/archive-tried`, the
record of a failed archive that rust-archive "Done reaction" writes, is a file.

#### Scenario: Failed archive records
- **WHEN** `archive_tried` reads a scratch change folder with the row's files
- **THEN** it gives the row's answer:

| Files | Answer |
|---|---|
| `.run/approved` | false |
| `.run/archive-tried` holding `earlier\n` | true |
| `.run/archive-tried/x` | false |

### Requirement: Archived events
`read_archived_events(entries: &[ChangeEntry]) -> Vec<ArchivedEvents>` in
`osq-kernel-storage` SHALL give one record for each entry whose location is
archived, in the entries' order, so a command that lists the archive needs one
file of each change. `ArchivedEvents` holds `entry: ChangeEntry`;
`archived_at: Option<String>`, the timestamp of the last `archived` event whose
timestamp reads as one; and `validator_runs: Vec<(String, ValidatorRanData)>`,
the timestamp and data of every `validator_ran` event in file order. It reads
only the change's `.run/events/change.jsonl`, and parses only the lines that
hold `"archived"` or `"validator_ran"`. A missing or unreadable file gives no
time and no runs, and a line that does not parse is passed over, so one damaged
change never hides the others. Both names SHALL be public and exported from the
crate root, and `ArchivedEvents` SHALL derive `Clone`, `Debug` and `PartialEq`.

#### Scenario: Archived events of each change
- **WHEN** `read_archived_events` reads the listed changes of a scratch project holding the open change `009-open` and the row's archived changes, where `V` is a `validator_ran` event at `2026-10-01T10:00:00.000Z`, `A1` an `archived` event at that same time and `A2` one at `2026-10-02T10:00:00.000Z`
- **THEN** it returns exactly the rows' records, in this order, and none for `009-open`, whose stream holds `V` and `A2`:

| Change | `change.jsonl` | `archived_at` | `validator_runs` |
|---|---|---|---|
| `001-good` | `V`, `A2` | the time of `A2` | one, at the time of `V` |
| `002-broken` | `{"type":"archived"`, `not json`, an empty line, `A1` | the time of `A1` | none |
| `003-twice` | `A2`, `A1`, an `archived` event at `later` | the time of `A1` | none |
| `004-none` | no file | `None` | none |
| `005-bytes` | the bytes `FF FE` and a newline | `None` | none |

### Requirement: Change document facts
`osq-kernel-storage` SHALL export four readers of a change folder's records
that a page about one change needs. Each takes the change folder, reads its
files on every call, and gives nothing for a record that is missing or does
not read, so one odd line never hides the rest of a change.

- `read_planner(folder) -> Option<String>`: the `planner` of
  `.run/manifest.json`, else the `planner` in `brief.md`'s frontmatter, each
  only when it is text that is not blank, trimmed.
- `read_rejection(folder) -> Option<Rejection>`: the first `rejected` event of
  `.run/events/change.jsonl` whose data has a `reason` that is not blank and
  whose timestamp reads as a time, else the `reason` and `timestamp` of
  `.run/rejected.md`'s frontmatter under the same two conditions. `Rejection`
  holds `reason: String`, trimmed, and `timestamp: String`, as written.
- `read_running_lock(folder, task) -> Option<RunningLock>`: the lock of
  "Marker facts" for one task.
- `read_measured_ms(folder, task) -> Option<i64>`: how long agents worked on
  the task in milliseconds, summed over its stream as "Task sizes" sums
  `duration_ms`, for any task that has such a pair of events.

#### Scenario: Planner of a change
- **WHEN** `read_planner` reads a scratch change folder holding the row's files, where the brief's frontmatter has `planner: " claude "`
- **THEN** it returns the row's planner:

| Brief | `.run/manifest.json` | Planner |
|---|---|---|
| yes | `{"planner":" codex "}` | `codex` |
| yes | `{"planner":"  "}` | `claude` |
| yes | `{"planner"` | `claude` |
| yes | no file | `claude` |
| without frontmatter | no file | none |
| no file | no file | none |

#### Scenario: Rejection of a change
- **WHEN** `read_rejection` reads a scratch change folder holding the row's records, where `M` is a marker with the reason ` By hand ` and the time `2026-10-06T10:00:00.000Z`
- **THEN** it returns the row's reason and time:

| `change.jsonl` | `rejected.md` | Rejection |
|---|---|---|
| `not json`, an `approved` event with a reason, a `rejected` event with a blank reason, then one at `2026-10-06T09:00:00.000Z` with the reason ` Too big ` | `M` | `Too big`, `2026-10-06T09:00:00.000Z` |
| a `rejected` event at `soon` with the reason `Too big` | `M` | `By hand`, `2026-10-06T10:00:00.000Z` |
| no file | `M` | `By hand`, `2026-10-06T10:00:00.000Z` |
| no file | a time and no reason | none |
| no file | no file | none |

#### Scenario: Lock and measured time of a task
- **WHEN** `read_running_lock` and `read_measured_ms` read tasks 1, 2 and 3 of a scratch change folder, where task 1's stream holds `not json`, an event of an unknown type, measured pairs of 1.25 and 2 seconds and a start without an end, and its lock is `{"pid":4242,"startedAt":1759395600000}`; task 2's stream holds no measure and its lock is `4242`; and task 3 has neither file
- **THEN** task 1 gives the pid 4242, the start 1759395600000 and 3250 milliseconds, and tasks 2 and 3 give nothing

### Requirement: Timestamp text
`timestamp_text(ms: i64) -> String`, exported from the crate root, SHALL write
epoch milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, the form
`timestamp_ms` reads, so that reading what it wrote gives the same number for
every time in the years 1601 to 2200.

#### Scenario: Timestamps written and read
- **WHEN** a test writes the row's milliseconds, and then one time on each day from 1601 to 2200
- **THEN** it gives the row's text, and `timestamp_ms` reads each day's text back as the same number:

| Milliseconds | Text |
|---|---|
| 0 | `1970-01-01T00:00:00.000Z` |
| -1 | `1969-12-31T23:59:59.999Z` |
| 951827696789 | `2000-02-29T12:34:56.789Z` |
| 1759395600000 | `2025-10-02T09:00:00.000Z` |
| 4922899200000 | `2126-01-01T00:00:00.000Z` |

### Requirement: Pause end
`PauseRecord` SHALL have the method `ends_after(now_ms: i64) -> Option<i64>`:
the milliseconds of its `until` when that time is later than `now_ms`, else
`None`.

#### Scenario: Pause before, at and after its end
- **WHEN** `ends_after` is asked about a pause until `2025-10-02T09:00:00.000Z` with a clock one millisecond before that, at it and one after, and about a pause until `soon`
- **THEN** it gives 1759395600000 for the first and `None` for the others

### Requirement: Plan files
The storage kernel SHALL list, read, write and delete the files of one change
folder that belong to its plan, with `list_plan_files(folder) ->
Result<Vec<String>, PlanFileError>`, `read_plan_file(folder, path) ->
Result<String, PlanFileError>`, `write_plan_file(folder, path, text)` and
`delete_plan_file(folder, path)`, both `-> Result<(), PlanFileError>`. A path
is relative to the folder, with `/` between its parts.

- A path SHALL be refused as `PlanFileError::Outside` before anything is
  read or written when it holds a backslash or a NUL, when a part is empty,
  `.` or `..`, when its first part is `.run` in any case, or when a part
  that exists leads, through a link, out of the folder or nowhere.
- `list_plan_files` SHALL give every regular file, sorted by path, links and
  the folder's own `.run/` left out.
- `read_plan_file` SHALL give the text unchanged. `write_plan_file` SHALL
  make missing folders and write as "Durable write" says.

`PlanFileError` SHALL display as `path outside the change folder: <path>`
for `Outside`, `file not found: <path>` for `Missing`, and `<path>:
<error>` for `Io`, any other failure. `awaits_approval(folder) -> bool`
SHALL say whether the folder has no `.run/approved`.

#### Scenario: Plan files round trip
- **WHEN** a test writes `tasks/2.md` with 500,000 `å`, an empty `specs/a/spec.md` and `tasks/.run/x` in a change folder that holds `proposal.md`, a link `link.md` to it and `.run/manifest.json`, lists the folder, reads, writes `tasks/2.md` again and deletes it
- **THEN** the list is `proposal.md`, `specs/a/spec.md`, `tasks/.run/x`, `tasks/2.md`; every read gives the text last written, and `link.md` the proposal's; and after the delete, reading and deleting `tasks/2.md` give `file not found: tasks/2.md`

#### Scenario: Paths outside the plan
- **WHEN** a test reads, writes and deletes each path below in a folder with an approval, `escape`, a link to the folder `beside` next to it, `out.md`, a link to a file in `beside`, and `dangling.md`, a link to a missing file there
- **THEN** each call gives `path outside the change folder: <path>`, and nothing in either folder changes:

| Path |
|---|
| an empty text |
| `.` |
| `../beside/x.md` |
| `/tmp/x.md` |
| `tasks/../../beside/x.md` |
| `tasks//1.md` |
| `tasks/` |
| `a\b.md` |
| `a<NUL>b.md` |
| `.run/approved` |
| `.RUN/approved` |
| `escape/x.md` |
| `escape/new.md` |
| `out.md` |
| `dangling.md` |

#### Scenario: Plan files that cannot be used
- **WHEN** a test reads a file that is not UTF-8, writes and deletes `tasks`, a folder, writes `proposal.md/x`, and lists a folder that does not exist
- **THEN** each fails with a text that starts with the path and `: `

#### Scenario: A change that waits
- **WHEN** a test asks `awaits_approval` of a change folder before and after `.run/approved` is written
- **THEN** it is true, then false

### Requirement: Stream activity
`read_stream_activity` SHALL give what each event stream of a change folder,
each `.run/events/<stream>.jsonl` that reads as text, says its runs did: first
the streams named by a number, in number order, then the rest by name. A
folder without streams gives none. Lines that are not JSON are ignored.
`is_task` says whether the stream's name is a number.

Each stream has the number of `started` events as `attempts`, whether the
first attempt reached a `done` event, every finite `cost` in file order, and
the number of attempts that hold such a cost. `measured_ms` is the sum "Task
sizes" calls `duration_ms`. `elapsed_ms` is the time from the first
`started` to the last `exited` event; without both, or with the exit before
the start, it is the time between the earliest and the latest event. A time
that is not above 0 gives none.

`tokens` sums the `tokens` events by harness and model, in the order each pair
first appears. An event's own non-empty `harness` and `model` win over those
of the last `started` event; a null `model` means none; a `started` event
without a model clears it, and one without a harness keeps the last. Each
count is the first member below that is a finite number, else what the last
column says:

| Count | Members | Otherwise |
|---|---|---|
| `input` | `input`, `input_tokens`, `promptTokens`, `prompt` | 0 |
| `output` | `output`, `output_tokens`, `candidateTokens`, `candidate`, `completionTokens` | 0 |
| `reasoning` | `reasoningTokens`, `reasoning`, `thinking_tokens` | 0 |
| `cached_input` | `cached_input`, `cachedTokens`, `cache_read_tokens`, `cache`, `cache.read` | the reported total less the other three, not below 0; 0 without a total |
| `total` | `total`, `totalTokens` | the sum of the other four |

#### Scenario: Streams of a change
- **WHEN** a folder holds the streams `10`, `validator`, `2`, whose first lines are `not json` and blank, and an empty `change`, and a file `3.txt`; another folder holds no streams
- **THEN** the first gives `2`, `10`, `change` and `validator`, of which the first two are tasks, with 1, 1, 0 and 1 attempts, and the second gives none

#### Scenario: Activity of a stream
- **WHEN** a stream holds a `tokens` event with cost 4, a measures start at 03:00:00, a start, a `tokens` event with cost 0.25, a `done`, a measures end at 03:02:00.5, and a second start
- **THEN** it has 2 attempts, a first attempt that passed, the costs 4 and 0.25, 1 attempt with a cost, and 120,500 measured milliseconds

#### Scenario: Time of a stream
- **WHEN** a stream holds the row's events
- **THEN** its elapsed milliseconds are the row's:

| Events | Elapsed |
|---|---|
| `verify_ran` 02:00:00, `started` 03:00:00, `exited` 03:01:00, `started` 03:05:00, `exited` 03:06:00.250, `done` 04:00:00 | 360250 |
| `started` 03:00:00, `done` 03:02:00, `verify_ran` 02:59:00 | 180000 |
| `exited` 03:00:00, `started` 03:01:00 | 60000 |
| `started` 03:00:00, `exited` 03:00:00, `done` 03:09:00 | none |
| `started` 03:00:00 | none |
| `started` with the time `soon` | none |

#### Scenario: Tokens of an event
- **WHEN** a stream holds one `tokens` event with the row's data
- **THEN** its counts are the row's, for an empty harness and no model:

| Data | input | cached | output | reasoning | total |
|---|---|---|---|---|---|
| `{"input":5,"cached_input":3,"output":2,"reasoning":1}` | 5 | 3 | 2 | 1 | 11 |
| `{"input_tokens":5,"cache_read_tokens":3,"output_tokens":2,"thinking_tokens":1,"total":7}` | 5 | 3 | 2 | 1 | 7 |
| `{"promptTokens":5,"candidateTokens":2,"reasoningTokens":1,"totalTokens":20}` | 5 | 12 | 2 | 1 | 20 |
| `{"prompt":5,"candidate":2,"totalTokens":6}` | 5 | 0 | 2 | 0 | 6 |
| `{"input":null,"prompt":5,"completionTokens":2,"cachedTokens":4}` | 5 | 4 | 2 | 0 | 11 |
| `{"input":5,"cache":4}` | 5 | 4 | 0 | 0 | 9 |
| `{"input":5,"cache":{"read":4,"write":9}}` | 5 | 4 | 0 | 0 | 9 |
| `{"input":"5","output":1}` | 0 | 0 | 1 | 0 | 1 |

#### Scenario: Tokens by model
- **WHEN** a stream holds, in order: `tokens` with input 1; `started` with the harness `pi` and the model `a`; `tokens` with input 1; `tokens` with input 2, output 3, cached 4 and reasoning 5; `tokens` with input 1, the harness `agy` and the model `b`; `tokens` with input 1, an empty harness and a null model; `tokens` with input 1 and an empty model; `started` with an empty model; `tokens` with input 1
- **THEN** its uses are, in order, no harness and no model with input 1; `pi` and `a` with input 4, cached 4, output 3, reasoning 5 and total 16; `agy` and `b` with input 1; and `pi` with no model with input 2

### Requirement: Planning sessions
`read_planning_sessions` SHALL give the planning sessions `.run/plan.jsonl` of
a change folder records, by the time of their first `plan_started` record. A
record counts when it is JSON with a non-empty `sessionId` and `timestamp` and
an object `data`. A session without a `plan_started` record is left out; its
first `plan_started` and first `plan_exited` records win over later ones.

A session has its start's `harness`, empty without one, and its non-empty
`model`. An exit gives `wallSeconds`, 0 without one, and from `usage` each of
`inputTokens`, `outputTokens`, `cachedTokens`, `reasoningTokens` and `cost`
that is a finite number of 0 or more. "Planning token models" SHALL read its
sessions the same way.

#### Scenario: Sessions of a plan record
- **WHEN** the file holds an exit of a session that never started, a start of `late` at time 3 with the harness `claude` and an empty model, a start of `early` at 2 with `codex` and `m`, a second start of `early` at 1 with `pi`, two exits of `early` of which the first has 60.5 wall seconds, 1, 2, 3 and 4 tokens and the cost 0.5, a start of `odd` at 4 without data members, an exit of `odd` with -1 wall seconds and the cost `"1"`, a start without a session id, one without a time, a `plan_ready` record and a line that is not JSON
- **THEN** the sessions are `codex` with `m` and its first exit, `claude` with no model and no exit, and one with no harness or model whose exit has 0 wall seconds and nothing reported; a folder without the file gives none

### Requirement: Change times
`read_change_times` SHALL give when a change was created, approved and
archived, each as its file writes it: `created` is the brief's trimmed,
non-blank frontmatter `date`, else the manifest's `createdAt`; `approved` is
the manifest's `approvedAt`, else the time of the first `approved` event in
`.run/events/change.jsonl` whose `targets` is an empty list and whose time
reads as one, both only while `.run/approved` exists; `archived` is the
time of the last `archived` event in `.run/events/change.jsonl` whose time
reads as one. A manifest time that does not read as one counts as absent, and
so does a file that does not read.

#### Scenario: Times of a change
- **WHEN** a change folder holds the row's files, with the manifest's two times 2026-10-01T02:00:00.000Z where the row does not say otherwise
- **THEN** its times are the row's:

| Files | Created | Approved | Archived |
|---|---|---|---|
| a brief dated `2026-10-01`, the manifest, the approval, and `archived` events at 05:00, 06:00 and `soon` before a `landed` one at 07:00 | `2026-10-01` | `2026-10-01T02:00:00.000Z` | `2026-10-01T06:00:00.000Z` |
| the manifest and the approval | `2026-10-01T02:00:00.000Z` | `2026-10-01T02:00:00.000Z` | none |
| the manifest | `2026-10-01T02:00:00.000Z` | none | none |
| a brief with a blank date, a manifest with the times `soon`, and the approval | none | none | none |
| the approval, and `approved` events with the target `1` at 02:00 and with no target at 03:00 | none | `2026-10-01T03:00:00.000Z` | none |
| the approval, the same events, and a manifest whose only time is `approvedAt` at 02:15 | none | `2026-10-01T02:15:00.000Z` | none |
| the approval, and an `approved` event with the target `1` | none | none | none |
| nothing | none | none | none |

### Requirement: Plan file sets
The storage kernel SHALL move every file of a plan at once.
`read_plan_files(folder) -> Result<BTreeMap<String, String>, PlanFileError>`
gives the text of each file that `list_plan_files` lists, by its path.
`replace_plan_files(folder, files)` makes the plan of a folder that exists
exactly those files. It SHALL refuse every path that "Plan files" refuses
before it writes anything, write all files before it deletes one that `files`
leaves out, and never touch the folder's own `.run/`.

#### Scenario: A whole plan replaced
- **WHEN** a change folder holds `proposal.md`, `tasks/1.md` and `.run/manifest.json`, a test reads its files, and replaces them with another `proposal.md` and `specs/a/spec.md`
- **THEN** the read gives the two plan files, a second read gives exactly the two new ones, and `.run/manifest.json` is still there

#### Scenario: A refused path changes nothing
- **WHEN** a test replaces the files of such a folder with `a.md` and the path `../x`, `tasks/../../x`, `.run/approved`, `/x`, `zz/` or an empty one
- **THEN** each call gives `Outside` with that path, and the folder's files are as before

#### Scenario: A plan without a folder
- **WHEN** a test reads and replaces the files of a folder that does not exist
- **THEN** both fail, and the folder still does not exist

### Requirement: Server record
`read_server_record(project_root, home) -> Option<ServerRecord>` SHALL read
`server.json` in the folder of "Watch state records", which TypeScript's server
writes too, so each program sees the other's. `ServerRecord` SHALL hold the
`pid`, the `log` and the `url`. A record counts only while its pid is alive and
when `startedAt`, `log` and `url` are texts.

#### Scenario: Live and dead server records
- **WHEN** a test reads the record of a project whose `server.json` is as the row says
- **THEN** it gives the record or none:

| `server.json` | Result |
|---|---|
| missing, or a list | none |
| the test's own pid and all three texts | the record |
| the pid 0, 4294967295 or a text | none |
| no `startedAt`, no `log` or no `url` | none |

### Requirement: Remembered records
The readers below SHALL keep what they build from each file in a `FileMemo` of
rust-specs "Remembered files", so a process that answers again reads only the
metadata of a file that did not change. Their results SHALL stay as their own
requirements say, and a change of a file SHALL show in the next call.

| Reader | Files |
|---|---|
| `read_task_history`, `read_task_sizes` | `.run/events/<task>.jsonl` |
| `read_stream_activity`, `read_dependencies_added` | each stream they read |
| `read_latest_validation`, and the archive time of `read_change_times` | `.run/events/change.jsonl` |
| `read_task_sizes`, the title and acceptance items | `tasks/<task>.md` |
| `read_change_fixes` | `proposal.md`, or `spec.md` |
| `read_result_disclosures` | `.run/results/<n>.md` |
| `read_now_facts`, whether a task is manual | `.run/done/<task>` |

Parsing an event line SHALL take its `data` out of the parsed line, not copy it.

#### Scenario: A change seen by every reader
- **WHEN** a test writes a change folder, waits until it is kept, calls every reader of the table twice, then writes other values of the same length into every file and calls them again
- **THEN** both first calls give the first values, and the call after the change gives the new ones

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

### Requirement: Change event streams
`ChangeState` SHALL give the text of a change's event streams:

- `events(&self, stream: EventStream<'_>) -> Option<String>` gives one stream's text, and none when it is missing or not UTF-8.
- `event_streams(&self) -> Vec<(String, String)>` gives the name and text of every `.run/events/<name>.jsonl` that is UTF-8, in byte order of the names.

#### Scenario: Event streams of a change
- **WHEN** a test asks a change whose `.run/events/` holds `change.jsonl`, `10.jsonl`, `2.jsonl`, a `3.jsonl` that is not UTF-8 and `notes.txt`
- **THEN** `event_streams` gives `10`, `2` and `change` with their texts, `events` gives the texts of `Change` and `Task("2")` and none for `Task("3")` and `Planner`, and a folder that does not exist has no streams

### Requirement: Step times
`read_step_times(folder: &Path) -> StepTimes` in `osq-kernel-storage` SHALL
give when a change folder reached each step on its way, and every stop. Each
time is one osq wrote down, as its event writes it, and one that nobody wrote
is `None`, never a guess. `StepTimes` and `TaskStop` SHALL be public and
exported from the crate root. `StepTimes` holds:

- `planned`: the `planEditedAt` of the first `approved` event that "Change
  times" would use, else the time of the last `plan_ready` event in
  `.run/plan.jsonl` that is not later than `approved`; none without
  `approved`.
- `approved`: the time "Change times" gives, unless it is later than
  `started`. A change approved again keeps only its newest time in an old
  manifest, and that is not when the person first said yes.
- `started`: the time of the first `started` event of the task streams.
- `built`: the time of the last `done` event of the task streams.
- `archived`: the time "Change times" gives.
- `stops`: one `TaskStop` for each `dead` event of the task streams that has a
  `reason`, in time order, with its `task`, `reason` and `at`.

The task streams are the files of `.run/events/` named by a number. A line or
a time that does not read is passed over.

#### Scenario: Steps of a change
- **WHEN** `read_step_times` reads an approved change folder on 2026-10-01 whose change stream holds an `approved` event with no target at 03:00, its `planEditedAt` at 02:30, one with the target `2` at 05:30 and an `archived` one at 08:00; whose task 1 has `started` 04:00, `dead` 04:10 with the reason `verify_red`, `dead` 04:20 without a reason, the line `not json`, `started` 04:30 and `done` 04:40; whose task 2 has `started` 05:00, `dead` 05:10 with `blocked`, `started` 05:40 and `done` 06:00; and whose validator stream has `started` 01:00 and `done` 09:00
- **THEN** it gives planned 02:30, approved 03:00, started 04:00, built 06:00, archived 08:00 and the stops of task 1 with `verify_red` at 04:10 and task 2 with `blocked` at 05:10; an empty folder gives no time and no stop

#### Scenario: Planned and approved times
- **WHEN** `read_step_times` reads a change folder with the row's records, where "first" is an `approved` event at 03:00 with no target and a `planEditedAt` at 02:30, and "manifest" a manifest whose `approvedAt` is 03:00
- **THEN** it gives the row's times:

| Records | Planned | Approved |
|---|---|---|
| the approval, first | 02:30 | 03:00 |
| the approval, manifest, `plan_ready` at 01:00, 02:00 and 03:30 | 02:00 | 03:00 |
| the approval, manifest, `plan_ready` at 03:00 | 03:00 | 03:00 |
| the approval, first with the `planEditedAt` `soon`, `plan_ready` at 02:00 | 02:00 | 03:00 |
| the approval, manifest, `plan_ready` at 02:00, a task `started` at 02:30 | none | none |
| the approval, manifest, a task `started` at 03:00 | none | 03:00 |
| first, without the approval | none | none |

### Requirement: Planner talk
`read_planner_talk(folder: &Path) -> Vec<TalkMessage>` in
`osq-kernel-storage` SHALL give what a person and the planner said about a
change's plan, oldest first, from the change folder's
`.run/events/planner.jsonl`. Each `plan_asked` event with notes is a message
from the person. The last `text` event before the next `plan_asked` event, or
before the end, is a message from the planner; the texts before it are the
planner thinking aloud and are left out. A line that does not read is passed
over, and a missing file gives no message.

`TalkMessage` SHALL hold `from: Speaker`, `text: String` as written and
`at: String`, the event's time. `Speaker` is an enum of `Person` and
`Planner`. Both SHALL be public and exported from the crate root.

#### Scenario: Messages of a planner stream
- **WHEN** `read_planner_talk` reads a folder without a stream, and then one whose stream holds, a minute apart, the text `From before`, a `plan_asked` with `Make it small`, the text `Reading` with a tool event and a damaged line, the text `Done`, a `plan_asked` without notes and a `plan_asked` with `Why?`
- **THEN** the first gives nothing, and the second gives the planner's `From before`, the person's `Make it small`, the planner's `Done` and the person's `Why?`, each with the time of its event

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

### Requirement: Autopilot stop removal
`remove_autopilot_stop(project_root: &Path) -> io::Result<()>`, exported from
the crate root, SHALL remove `openspec/.run/autopilot-stop.md`. A missing file
is no error, and any other error is given to the caller.

#### Scenario: A removed autopilot stop
- **WHEN** a test removes the stop of a project that has one, removes it again, and then puts a folder in its place and removes it a third time
- **THEN** the file is gone after the first call, the second gives no error, and the third gives an error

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

### Requirement: State copies
`ChangeState` SHALL copy some of a change's records and streams and put them
back, for a command that undoes its writes when git refuses its commit:

- `copy(&self, records: &[StateRecord<'_>], streams: &[EventStream<'_>]) -> StateCopy` copies each one as it is, a missing one as missing. `StateCopy` is exported from the crate root and derives `Clone`, `Debug`, `PartialEq` and `Eq`.
- `put_back(&self, copy: &StateCopy)` makes each of them what it was, and removes those that were missing. It goes on past one it cannot write.

#### Scenario: Records put back
- **WHEN** a test copies the `Regressed("change")` and `Regressed("change.1")` records and the stream `Change` of a change that has a halt and one event, or neither, then writes another halt, keeps it as attempt 1 with an event, and puts the copy back
- **THEN** the halt and the stream are what they were, `last_kept` of the halt is 0, and a new copy equals the first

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

### Requirement: Stored files
Storage SHALL give every file of a change or a project for a copy that leaves
osq. `StoredFile` holds `path: String`, with `/` between names, and
`bytes: Vec<u8>`. It is exported from the crate root and derives `Clone`,
`Debug`, `PartialEq` and `Eq`.

- `stored_change_files(folder: &Path) -> Result<Vec<StoredFile>, StateFileError>` gives every file under the change folder by its path in it, sorted by path.
- `stored_project_files(project: &Path) -> Result<Vec<StoredFile>, StateFileError>` gives `openspec/queue.md` and every file under `openspec/.run/` by its path in the project, sorted by path. Both may be missing.

Neither gives what belongs to a run on this machine: `delivery.lock`, `logs`,
`output`, `running` and `.gitignore` directly in the change's own `.run/`, or in
`openspec/.run/`. A `.run/` further down, as in a fixture, is given whole. A
folder or file that cannot be read is the error.

#### Scenario: Every file of a change
- **WHEN** a test asks for the files of a change that has a proposal, an approval, a dead patch that is no text, an event file, a result, a log and a running record under `fixture/a/.run/`, and one file at each place the requirement leaves out
- **THEN** it gets the first seven with their bytes, sorted by path, and none of the others

#### Scenario: Every file of a project
- **WHEN** a test asks an empty project, then one with a queue, then one that also has `openspec/.run/queue-approval.md`, `openspec/.run/logs/1.log` and a change
- **THEN** it gets nothing, then the queue, then the approval and the queue

#### Scenario: Files that cannot be read
- **WHEN** a test asks for the files of a change folder that is not there, and of one with a link to nothing
- **THEN** each error names the folder or the link

#### Scenario: The whole archive comes back
- **WHEN** the corpus test asks for the files of every archived change of this repository
- **THEN** every file that git tracks there comes back with its bytes, except old `delivery.lock` files

### Requirement: One module opens state
The module `files` of `osq-kernel-storage` SHALL be the only code that opens,
lists, writes, moves or removes a file of osq's state, so that another way to
keep state (ADR 035) has one place to stand behind. State is what is under a
change's `.run/` and under `openspec/.run/`, except the working files that stay
files: the lock `delivery.lock`, logs, harness output and process records.
Source files that use `std::fs` for something else SHALL be listed in the test
of this requirement, each with what it reads.

#### Scenario: Files that reach the disk
- **WHEN** a test lists the files under the crate's `src/` that name `std::fs`
- **THEN** they are exactly the files of its list, where each has a reason

### Requirement: Events that cannot be listed
`read_change` SHALL give `StorageError::Read` with the path of `.run/events`
when that folder is there and cannot be listed, so a change never looks as if
nothing happened to it. A change without the folder has no events.

#### Scenario: Events that cannot be listed
- **WHEN** a test reads a change without `.run/events`, and again with a file in that folder's place
- **THEN** the first reads, and the second gives `StorageError::Read` with the path of `.run/events`

### Requirement: State in a database
A project whose `osq.toml` names `[state] database = "<id>"` SHALL keep its
state in the SQLite file `<HOME>/.osq/projects/<id>/osq.db` and not in files.
State is what "One module opens state" says. The working files stay files: the
lock, `.run/.gitignore`, logs, harness output and process records. Every
function of the crate SHALL give the same answer as with files, and without the
setting nothing changes.

- A change is known by its folder's name, so the checkout, a worktree and an archive share one state.
- A git worktree follows the `osq.toml` of the checkout it belongs to, since its own can be older. Any other folder follows its own.
- An event stream is kept line by line, each line with a number that rises by one and the byte it starts at. An event is only ever added.
- An agent writes its result to `.run/results/<task>.md` as before. The next read of the change's state stores a file that is newer than the stored one. A result that osq removes or keeps under another name also loses that file, so it is not stored again.
- `.run/.gitignore` next to the lock holds only `*`, since git keeps nothing of that folder.
- The read model SHALL read a change again when a write changed its state, and only then.

#### Scenario: A project moved into a database
- **WHEN** a test imports the state of the project of the history fixtures, removes the state files, names the database in `osq.toml` and builds the read model
- **THEN** every table and every stored file equals that of the files, and after one more event in `001-run` an update reads only that change again

#### Scenario: The same writes on both
- **WHEN** random writes of records, events, kept attempts, copies put back, task holds, cursors and drafts run on a change with files and on one with a database
- **THEN** each gives the same result, every reader sees the same after each step, the stored files are equal, and the second change has no `.run` folder

#### Scenario: A result an agent writes
- **WHEN** a test writes `.run/results/1.md` as an agent, reads the result, writes the file again later, reads it, and keeps the result as attempt 1
- **THEN** it reads the first and then the second text, and afterwards there is no result and one kept attempt

#### Scenario: A worktree of the project
- **WHEN** a folder with a `.git` file that names a worktree of a project with a database is read, while its own `osq.toml` names another database
- **THEN** it shows the state of the project, and with a `.git` file that names no worktree and no `osq.toml` it shows its own files

#### Scenario: The lock's ignore file
- **WHEN** a test opens the lock of a change with a database and of one with files
- **THEN** the first ignore file is `*`, and the second is what it is today

### Requirement: Record and event together
With a database, `write_with_event` and `keep` SHALL write their records and
their event together or not at all.

#### Scenario: A record without its event
- **WHEN** the database refuses every event, and a test writes a done record with its event and keeps a dead one
- **THEN** both give an error, there is no done record, and the dead one is where it was

### Requirement: State check
`check_state(root) -> io::Result<()>` SHALL give an error when the project's
database is missing, or has tables of another version than this osq reads, and
SHALL make no file. The messages are:

- `this project's database is missing: <file>` and on the next line `Backups are in <folder of the file>/backups, or in the state.backupDir of osq.toml. To go back to one, stop osq, remove osq.db-wal and osq.db-shm, and copy the backup to osq.db.`
- `<file> has tables of version <n>, and this osq reads version <m>.` and on the next line `Use the osq that wrote it.`

A write to such a database, and to a project whose `osq.toml` has a `[state]`
table and does not parse, SHALL fail and SHALL NOT fall back to files.

#### Scenario: A database that cannot be used
- **WHEN** `osq.toml` names a good database, none, a missing one, one of a later version, or has half a `[state]` table
- **THEN** the first two pass the check, the next two give their message, no database is made, and writes to the last three fail without a `.run` folder

### Requirement: State wake files
A write to a database SHALL touch the file `changed/<change>` next to it, or
`changed/project` for a record of the whole project, once for writes that
belong together. A delivery cursor touches nothing.
`state_wake_folder(root) -> Option<PathBuf>` gives the folder `changed`, or
`None` when the state is in files.

#### Scenario: Writes that wake
- **WHEN** a test writes a record, a record with its event, an event, a kept attempt and a task hold, removes a record, moves a cursor and reads
- **THEN** each touches the change's file but the last two

### Requirement: State import
`import_state(project: &Path, file: &Path) -> Result<ImportCount, ImportError>`
SHALL read the state files of the project and of every change into a new
database at `file`, read each back and compare the bytes. It gives the number of
changes with state and of files. The project's files SHALL stay as they are.
`ImportError` names the file and what is wrong with it. An import that stops
leaves no database, and one whose `file` exists changes nothing.

#### Scenario: An import
- **WHEN** a test imports a project with an active and an archived change, a record of the project, a log and a process record
- **THEN** the database holds the state and not the working files, an event stream has a row per line, the count is 2 changes and 4 files, and every file is still there

#### Scenario: An import that stops
- **WHEN** a rejected change has the name of an archived one, and then when a database is already there
- **THEN** the first names the second change's file and leaves an empty folder, a new try without that change works, and the last leaves the database as it was

### Requirement: Commit notes
With a database, git does not show that a task ended without its commit. So
`ChangeState::note_commit(record)` SHALL note that the commit of a done or dead
record was made, and `uncommitted_tasks()` SHALL give the `StateTask::Done` and
`StateTask::Dead` whose record has no note as new as itself, in task order. The
whole change and kept attempts are no tasks. An import notes every done and dead
record, because files were committed with them. A note is osq's own bookkeeping,
so `stored_change_files` leaves it out.

`is_state_in_database(root)` says whether a database keeps the state of the tree
at `root`. `state_in_database(path)` gives `None` for a path that is no state in
a database, and else the text that is there, if any. `folder_of_state(path)`
gives the folder whose state a path is, and the path itself when it is no state.

#### Scenario: Tasks without their commit
- **WHEN** a test imports a done and a dead task, writes other done and dead records and one of the whole change, notes two commits, writes one of those records again and keeps the other
- **THEN** first no task misses its commit, then each written one does in task order, then all but the noted ones, and at last also the one written again

#### Scenario: Notes stay out of an export
- **WHEN** a test imports a done task and reads the stored files of the change
- **THEN** they equal the files from before, and `state_in_database` gives the approval's text, `Some(None)` for a missing record, and `None` for a log and for `proposal.md`, and `folder_of_state` gives the change's folder for a record and `src/main.rs` as it is

### Requirement: State backups
`back_up_state(root, rule: &BackupRule, now)` SHALL copy the database of the
project at `root` to `<folder>/<day of now>.db`, with the day in UTC as
`YYYY-MM-DD`, and give that path. `BackupRule` has `folder: Option<PathBuf>`, the
folder for every project's backups, and `keep: usize`. `backup_folder(root, rule)`
gives `<folder>/<id>`, or `backups` next to the database without a folder, and
`None` when files keep the state. `day_of(time)` gives the day.

- It gives `None` and copies nothing when there is a backup of that day, when nothing was written since the newest one, or when files keep the state.
- After a copy only the newest `keep` backups stay. A file whose name is no day is none and stays.
- The copy is one file that SQLite makes while others go on writing. It has its name only once it is complete, and a failed one is removed.
- Opening a backup that was put in place of the database works like opening the database.

#### Scenario: A backup a day
- **WHEN** a test backs up with `keep` 2 on four days, writes again before some, tries one day twice and one without a write, and has another file `0000-notes.db` in the folder
- **THEN** the second try and the day without a write give `None`, the others their path, and the two newest backups and the other file are all that is there

#### Scenario: A backup put back
- **WHEN** a backup is made in another folder, a record changes, and a new process reads and writes the project after the backup was copied over the database
- **THEN** it reads the record from before the change, and then what it wrote

#### Scenario: No backup
- **WHEN** a test backs up a project of files, one to a folder that is a file, and one where the unfinished copy's name is taken
- **THEN** the first gives `None`, the others an error and no file, and the last one works when tried again

### Requirement: State owner
A database SHALL belong to one clone on a machine, because its id is in
`osq.toml` and so in every clone. The table `owner` holds the folder of that
clone, with links resolved. A git worktree counts as the checkout it belongs to.

`check_state(root)`, which every command and every operation that may write
calls first, SHALL make the clone at `root` the owner when there is none or when
the owner's folder is gone. While another owner is there it SHALL give the error
`this project's state belongs to another clone on this machine: <owner>` and on
the next line `Run osq there. Once that folder is gone, this clone takes over.`

#### Scenario: Two clones of a project
- **WHEN** a test checks a project on a database, then a second clone with the same `osq.toml`, a worktree of the first, and the first by another spelling of its path
- **THEN** only the second is refused, with the text above

#### Scenario: A clone that takes over
- **WHEN** the owner's folder is moved and checked there, a clone appears in the old place, and a new process checks that one
- **THEN** the moved clone passes, and the one in the old place is refused and told where the owner is
