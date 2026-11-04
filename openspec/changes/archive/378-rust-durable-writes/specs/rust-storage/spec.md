## ADDED Requirements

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
