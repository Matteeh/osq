## ADDED Requirements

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
- `read_measured_ms(folder, task) -> Option<i64>`: the milliseconds between
  the task stream's `measures` events of phase `start` and `end`, summed as
  "Task sizes" sums `duration_ms`, for any task that has such a pair.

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
