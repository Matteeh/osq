## ADDED Requirements

### Requirement: Report operation
`ReportFeature` SHALL offer one operation, `report`, with the summary `What the
project's changes took: tasks, attempts, time, tokens and cost`,
`Access::Read`, the path `report` and no input. It answers with the document
that `report --json` prints and writes nothing. Another operation SHALL give
`FeatureError::unknown_operation`, and a config or worktree listing that cannot
be read `FeatureError::failed`.

#### Scenario: Report operation offered
- **WHEN** `ReportFeature` is asked for its operations
- **THEN** it lists exactly one, with the name, summary, access and path above and no input

#### Scenario: Report operation answers
- **WHEN** the operation `report` and then `query` is called on a copy of `usage-project`, and `report` again after `osq.toml` sets `vcs.enabled` to a text
- **THEN** the first answers with the document `report --json` prints there, the second gives `UnknownOperation`, and the third an error whose text starts with `report failed: `

### Requirement: Report usage
The `durations`, `planning` and `tokens` members of `report --json` SHALL sum
rust-storage "Stream activity" and "Planning sessions" over every change that
is not rejected, with the member names of TypeScript's report.

- `durations` counts the task streams that took time: `totalMs`, and `avgMs`,
  that total by the number of those streams. `totalSeconds` and `avgSeconds`
  are those by 1000. Each is rounded half up, and 0 without a stream.
  `formattedTotal` and `formattedAvg` write the seconds as `<m>m <s>s`,
  without a part that is 0, and `0s` for none.
- `tokens` sums `input`, `cached_input`, `output`, `reasoning` and `total` of
  every stream. `cacheSharePercent` is the cached part of both inputs, with one
  decimal, and 0 without input.
- `planning` has `sessions`; `changesWithPlanningRecords`, the changes with a
  session; `wallSeconds` and `wallSecondsByChange`; `tokens` with `input`,
  `output`, `cached` and `reasoning`; `cost` with `total`, `formattedTotal` as
  "Report cost text" writes a cost, and the `provenance` `harness-reported`;
  and `coverage` with `totalSessions` and `reportedSessions`, those that
  reported a token count or a cost.

TypeScript also counts the time of the validator's and the change's own
streams as task time. Rust SHALL count only the tasks'.

#### Scenario: Validator time is not task time
- **WHEN** a change has a stream `1` and a stream `validator`, each with a start, a `tokens` event with input 3 and an exit 90 seconds after the start
- **THEN** the report's `durations.formattedTotal` is `1m 30s` and its `tokens.input` is 6

#### Scenario: Planning that cost nothing
- **WHEN** a change's one planning session reported the cost 0, and in another project no cost
- **THEN** `planning.cost.formattedTotal` is `$0.0000`, and `not reported` in the other

## MODIFIED Requirements

### Requirement: Report summary
`report` SHALL return the text TypeScript's `reportCommand` returns without
`--json`, byte for byte, from its first line through the last line of its
`Coverage:` section, the line before the first blank line after `Coverage:`,
with no newline at the end. The text is:
`osq Delivery Metrics Report`, a blank line, `Specs Summary:`, then
`  Total specs: <total> (<active> active, <archived> archived)`, a blank
line, `Now:`, then `  Total tasks:`, `  Done:`, `  Verified done:`,
`  Manual done:`, `  Dead:`, `  Regressed:`, `  Running:`, `  Pending:`
and `  Unmarked:`, each followed by a space and its count, then
`  Completion rate: <rate>%`, then the `History:` lines that rust-report
"Report history" gives, then the lines that rust-report "Report history
blocks" and "Report sizes" give, then, when rust-report "Report validation"
gives a section, a blank line and its lines, then a blank line and the lines
rust-report "Report coverage" gives. With `--json`, `report` SHALL return
the `completionRate`, `coverage`, `now`, `specs` and `validation` members of
TypeScript's `report --json` object, `validation` left out when "Report
validation" gives none, the `durations`, `planning` and `tokens` members that
rust-report "Report usage" gives, and its `history` member with only the
`attempts`, `cost`, `deadByReason`, `dependencies`, `disclosures`,
`preSpawnVerify`, `rejections`, `retries`, `rework`, `scopeRegressions`,
`sizes`, `unexplainedReruns` and `verifyRuns` members, of which
`dependencies`, `disclosures` and `rework` are left out when they would be
empty. They are written as `serializeSortedJson` writes them: keys in
sorted order, two-space indents, `{}` and `[]` for an empty object and an
empty array, and no newline at the end. Every number SHALL be written as
JavaScript writes a number: a whole number with no fraction, such as `0`
and `100`, and any other as its shortest decimal, such as `31.25` and
`0.7000000000000001`.

Rust reads no traceability setting, so no capability opts in, and `report`
SHALL print no `Traceability:` section and write no `traceability` member,
as TypeScript leaves them out for a project with
`traceability.capabilities` empty, its default.

#### Scenario: Report summary equals TypeScript's
- **WHEN** each row runs `report` on a fresh scratch copy of its project from `tests/fixtures/summary/`, or on a new empty scratch folder for `empty`, after writing the row's lock files into `openspec/changes/003-running/.run/running/` of the copy, once with no args and once with `--json`
- **THEN** the text equals `tests/fixtures/summary/golden/<case>.txt` and the JSON equals `tests/fixtures/summary/golden/<case>.json`, byte for byte, and the `report-project` case also gives that JSON for the args `--json`, `--json`:

| Case | Project | Lock files | Completion rate |
|---|---|---|---|
| `empty` | none | none | `0` |
| `report-project` | `report-project` | none | `31.25` |
| `report-project-running` | `report-project` | `7.pid` holding `not json\n`, `8.pid` holding `{"pid":1,"startedAt":1}\n` | `31.25` |
| `all-done` | `all-done` | none | `100` |
| `thirds` | `thirds` | none | `66.67` |
| `history-project` | `history-project` | none | `0` |
| `sizes-project` | `sizes-project` | none | `0` |
| `coverage-project` | `coverage-project` | none | `0` |
| `usage-project` | `usage-project` | none | `0` |
