# rust-storage

## MODIFIED Requirements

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

## ADDED Requirements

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
