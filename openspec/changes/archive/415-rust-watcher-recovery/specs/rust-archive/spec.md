## MODIFIED Requirements

### Requirement: Done reaction
`ArchiveFeature`'s `reacts_to` SHALL give `EventKind::Done`,
`EventKind::DoneManual` and `EventKind::Retry`, in that order, and its
`react` SHALL archive a change whose tasks are all done, as ADR 031
section 1 says. For an event of one of those kinds delivered to a change
folder, with `<line>` the event as rust-core `event_line` writes it
followed by `\n`, `react` SHALL, in order:

1. give an `Output` with empty text and write nothing when the folder is
   not a directory, when it holds a `tasks/<n>.md` with no `.run/done/<n>`
   marker, or when its `.run/archive-tried` holds exactly `<line>`;
2. fail as `<folder> waits for the run of task <n> to end` and write nothing
   when `.run/running/` holds a `<n>.pid`, `<n>` being the first by name: the
   run that wrote the event still commits its task, or a crash left it to be
   finished (rust-run "Ended task recovery"). Delivery keeps its cursor before
   the event, so the archive is tried again once the lock is gone;
3. remove `.run/archive-tried` when it exists, so an archived folder never
   holds it;
4. archive the change as `archive` with the folder's name as its one
   argument does at the reaction's root, as every other archive requirement
   says, gates, sync and verifies included;
5. give an `Output` with empty text when the archive succeeds. When it
   fails, write `<line>` to `.run/archive-tried` through rust-storage
   `write_durable` when the change folder is still a directory, and fail
   with the archive's `FeatureError`, whether or not that write succeeded.

So a failed archive is a reaction failure once per event: delivery leaves
its cursor before the event, the next delivery finds the event remembered,
gives no failure and moves on, and a later `done`, `done_manual` or `retry`
event tries again. What a failed archive records, such as a `verify_red`
marker, is what `archive` records. For an event of any other kind `react`
SHALL give an `Output` with empty text and write nothing.

The reaction SHALL sit in its own module of the crate, and `archive`'s own
run SHALL not change.

#### Scenario: Archive reacts to done events
- **WHEN** a test reads `ArchiveFeature`'s `reacts_to`
- **THEN** it is `[EventKind::Done, EventKind::DoneManual, EventKind::Retry]`

#### Scenario: Last done archives the change
- **WHEN** `react` runs with a `Reaction` for the row's event, at a fresh scratch copy of `tests/fixtures/project` and its change folder `openspec/changes/007-sample`
- **THEN** it gives an `Output` with empty text, `openspec/changes/007-sample` does not exist, and the copy holds the same paths as a second fresh copy on which `archive` ran with the argument `007`, with the same bytes in every file outside `.run/logs/` and `.run/events/`:

| Event |
|---|
| a `done` event whose `task` is `2` |
| a `done_manual` event whose `task` is `2` |
| a `retry` event whose `target` is `change` |

#### Scenario: Open task and other events
- **WHEN** `react` runs for the row's event on a fresh scratch copy of `tests/fixtures/project` after the row's edit to `007-sample`
- **THEN** it gives an `Output` with empty text, and every file and folder of the copy is as it was before `react` ran, byte for byte:

| Edit | Event |
|---|---|
| remove `.run/done/2` | a `done` event whose `task` is `1` |
| remove `.run/done/1` | a `retry` event whose `target` is `1` |
| none | a `dead` event whose `task` is `2` |
| none | a `rejected` event |

#### Scenario: Failed archive is reported once per event
- **WHEN** a test appends the line `More.` to `proposal.md` of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, and runs `react` for a `done` event `A` whose `task` is `2`, then for `A` again, then for a `done` event `B` that differs from `A` only in its timestamp
- **THEN** the first run fails with the `Failed` error displayed as `archive failed: 007-sample changed since it was approved` and leaves `.run/archive-tried` holding `A`'s line and `\n`; the second run gives an `Output` with empty text and changes no file; the third fails with the same error and leaves `.run/archive-tried` holding `B`'s line and `\n`; and after each run `openspec/changes/007-sample` exists and `openspec/changes/archive` does not

#### Scenario: Red verify is recorded as archive records it
- **WHEN** a test writes `process.exit(1);` and a line break to `verify.cjs` at the root of a fresh scratch copy of `tests/fixtures/project`, and runs `react` for a `done` event whose `task` is `2`, then again for the same event
- **THEN** the first run fails with the `Failed` error displayed as `archive failed: 007-sample: verify of task 1 failed`, `007-sample/.run/regressed/1.md` holds the line `reason: verify_red`, and `.run/archive-tried` holds the event's line and `\n`; the second run gives an `Output` with empty text and changes no file

#### Scenario: Successful try leaves no record
- **WHEN** `react` runs for a `done` event whose `task` is `2` on a fresh scratch copy of `tests/fixtures/project` whose `007-sample/.run/archive-tried` holds the text `earlier\n`
- **THEN** it gives an `Output` with empty text, and `openspec/changes/archive/007-sample/.run/archive-tried` does not exist

#### Scenario: Command delivers the last done
- **WHEN** a test runs rust-loop `run_command` with the features `ArchiveFeature` and a test feature listing the command `noop`, which writes nothing, with the invocation of `noop` at a fresh scratch copy of `tests/fixtures/project`
- **THEN** the command's result is `Ok`, the failures and warnings are empty, `openspec/changes/archive/007-sample` exists, and `openspec/changes/007-sample` does not

#### Scenario: Command reports a failed archive once per event
- **WHEN** a test appends the line `More.` to `proposal.md` of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, whose event streams hold two `done` lines, and runs the `run_command` of "Command delivers the last done" four times
- **THEN** the first and second runs each give exactly one failure, displayed as `archive could not handle done for 007-sample: archive failed: 007-sample changed since it was approved`, the third and fourth give none, and the fourth changes no file

#### Scenario: Pass archives a finished change
- **WHEN** a test runs `Loop::pass` twice, with a registry giving `ArchiveFeature` and `LaneMode::OneTask`, at a fresh scratch copy of `tests/fixtures/project`
- **THEN** the first pass's `started`, `failures` and `warnings` are empty, `openspec/changes/archive/007-sample` exists and `openspec/changes/007-sample` does not; the second pass's `failures` and `warnings` are empty and it changes no file under `openspec/`

#### Scenario: Running lock holds the archive
- **WHEN** a test writes `.run/running/2.pid` and `.run/running/1.process.json` in `007-sample` of a fresh scratch copy of `tests/fixtures/project`, runs `react` for a `done` event whose `task` is `2` twice, removes `2.pid`, and runs `react` for the same event again
- **THEN** the first two runs fail with the `Failed` error displayed as `archive failed: 007-sample waits for the run of task 2 to end` and change no file, and the third gives an `Output` with empty text and archives the change
