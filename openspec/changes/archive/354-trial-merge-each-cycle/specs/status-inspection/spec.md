## ADDED Requirements

### Requirement: Change halt in show
For an active change whose `.run/regressed/change.md` exists, `SpecDetails`
SHALL carry `halt: { reason, message }`, read as the land view reads its
halt: `reason` is the marker's `reason`, or null when absent or blank, and
`message` is its trimmed body. `osq show` SHALL print `Halted: <reason>:
<first line of the message>` on the line after `Next:`, with `unknown` for a
null reason, and `osq show --json` SHALL carry `halt`. An active change
without the marker, and every archived or rejected change, SHALL carry no
`halt` and print no such line; an archived change keeps its `Halted:` line in
the `Land:` section.

#### Scenario: Halted active change
- **WHEN** active change `002`'s `.run/regressed/change.md` has `reason: sync_conflict` and the body `002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files`
- **THEN** `osq show 002` prints `Halted: sync_conflict: 002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files` on the line after `Next:`, and `--json` holds `halt` with that reason and message

#### Scenario: No halt line
- **WHEN** `osq show` runs on an active change without `.run/regressed/change.md`, and on an archived change with one
- **THEN** neither prints a `Halted:` line before `Location:`, and neither `--json` has a `halt` key
