## ADDED Requirements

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

## MODIFIED Requirements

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
