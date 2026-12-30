# rust-report

## MODIFIED Requirements

### Requirement: Report operation
`ReportFeature` SHALL offer the operation `report`, with the summary `What the
project's changes took: tasks, attempts, time, tokens and cost`,
`Access::Read`, the path `report` and no input, and after it the one "Steps
operation" names. `report` answers with the document
that `report --json` prints and writes nothing. Another operation SHALL give
`FeatureError::unknown_operation`, and a config or worktree listing that cannot
be read `FeatureError::failed`.

#### Scenario: Report operation offered
- **WHEN** `ReportFeature` is asked for its operations
- **THEN** it lists exactly `report` and `steps`, in that order, each with the summary, access and path its requirement gives and no input

#### Scenario: Report operation answers
- **WHEN** the operation `report` and then `query` is called on a copy of `usage-project`, and `report` again after `osq.toml` sets `vcs.enabled` to a text
- **THEN** the first answers with the document `report --json` prints there, the second gives `UnknownOperation`, and the third an error whose text starts with `report failed: `

## ADDED Requirements

### Requirement: Steps operation
`ReportFeature` SHALL offer the operation `steps`, with the summary `When the
newest finished changes reached each step, and where their tasks stopped`,
`Access::Read`, the path `steps` and no input. It writes nothing and answers
with `{"changes": [...]}`: the 60 archived changes with the newest readable
archive time, newest first and by folder name backwards on a tie, over the
folders "Report changes" lists. A longer history costs no more time. Each
change holds:

- `change`, its folder's name;
- `planned`, `approved`, `started`, `built` and `finished`: the `planned`,
  `approved`, `started`, `built` and `archived` of rust-storage "Step times";
- `landed`: the time of the newest commit that rust-vcs "Land times" gives for
  the folder on the default branch, as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC;
- `stops`: its stops in time order, each with `task`, `reason` and `at`.

A time nobody recorded is `null`, and with git off `landed` is `null`
everywhere. An `osq.toml` or a worktree listing that cannot be read SHALL give
`FeatureError::failed`.

#### Scenario: Steps of finished changes
- **WHEN** `steps` is called on a git repository whose `main` has a commit with `Osq-Change: 001-a` made at 2026-10-01T09:00:00Z, and which holds the archived changes `001-a` and `004-same`, both archived at 2026-10-01T08:00, `002-b` a day later and `005-soon` at `soon`, each first approved at 03:00 with a plan edited at 02:30 and one task that started at 04:00, stopped at 04:10 with `verify_red` and was done at 06:00, and an active change; then with git off; then with an `osq.toml` that does not read
- **THEN** the first answers with `002-b`, `004-same` and `001-a`, where `001-a` has those times, `finished` at 08:00, `landed` at 09:00 and the one stop, and `002-b` has `landed` null; the second has `landed` null for `001-a`; and the third fails with a text that starts with `report failed: `

#### Scenario: A long history
- **WHEN** `steps` is called with git off on a project without changes, and again when it holds 61 archived changes, `001-x` to `061-x`, each archived a minute after the one before
- **THEN** the first answers `{"changes":[]}` and the second gives 60 changes, from `061-x` to `002-x`
