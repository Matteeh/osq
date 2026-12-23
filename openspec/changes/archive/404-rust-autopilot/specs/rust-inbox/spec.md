## ADDED Requirements

### Requirement: Autopilot planner items
An active change folder that is not approved, whose rust-storage
`read_autopilot_marker` gives a marker, and whose `read_plan_run`, with the
proc root `/proc`, gives a record whose outcome is neither `running` nor
`ready`, SHALL contribute, in place of the planning or approval item of
"Needs-you items", one planning item with the command `osq plan <id>`, so a
human sees that autopilot's planner stopped on that item, as ADR 033
decision 9 says. Its line is
`  <id>: <title> — autopilot planner <outcome> — osq plan <id>`, where
`<outcome>` is the record's outcome as the file writes it, such as
`unchanged`, `failed`, `timed_out` or `lint_red`, and its JSON object
holds `autopilotPlanner` with that `outcome`. A change without the marker,
or whose record is `running` or `ready` or reads as none, keeps the item
"Needs-you items" gives it.

#### Scenario: Autopilot planner outcomes
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project with no `osq.toml` whose one change is the unapproved active `001-a`, titled `A`, whose proposal's `verify` is `cargo test` and which holds the row's files, where the marker is a `.run/autopilot.md` for the item `a`, and each plan-run record has the folder's seal text as its hash unless the row says otherwise
- **THEN** its Needs you group holds exactly the row's line:

| Files | Needs-you line |
|---|---|
| the marker, and a `failed` plan-run record | `  001: A — autopilot planner failed — osq plan 001` |
| the marker, and an `unchanged` plan-run record | `  001: A — autopilot planner unchanged — osq plan 001` |
| the marker, and a `lint_red` plan-run record | `  001: A — autopilot planner lint_red — osq plan 001` |
| the marker, and a `timed_out` plan-run record | `  001: A — autopilot planner timed_out — osq plan 001` |
| the marker, and a `running` plan-run record whose pid no process has | `  001: A — autopilot planner failed — osq plan 001` |
| the marker, and a `running` plan-run record with the test process's pid | `  001: A — osq approve 001` |
| the marker, and a `ready` plan-run record | `  001: A — osq approve 001` |
| the marker, and a `failed` plan-run record with the hash `sha256:0` | `  001: A — osq approve 001` |
| the marker, and no plan-run record | `  001: A — osq approve 001` |
| a `failed` plan-run record, and no marker | `  001: A — osq approve 001` |

#### Scenario: Autopilot planner item in JSON
- **WHEN** `InboxFeature::new()` runs `inbox` with `--json` on the project of the first row of "Autopilot planner outcomes"
- **THEN** its `needsYou` array holds one object, `{"kind": "planning", "change": {"id": "001", "title": "A"}, "task": null, "command": "osq plan 001", "autopilotPlanner": {"outcome": "failed"}}`, written with two-space indentation as "Inbox JSON" says

## MODIFIED Requirements

### Requirement: Inbox JSON
With `--json`, the inbox SHALL print TypeScript's
`JSON.stringify(inbox, null, 2)` of the same groups the text prints, as
`osq --json` prints it: an object of `needsYou`, `running` and `landed`,
each an array in the text's order, with two-space indentation and strings
escaped as `JSON.stringify` escapes them.

- A needs-you item is `kind`, `change` (`id`, `title`), `task` (`null`, or `number` and `title`), `command`, then each of these that the item has: `beforeApproval` (`true`, for an approval item with steps first), `stuck` (`fingerprint`, the dead marker's `fingerprint`, for a task that died stuck), `steering` (`trigger`, `reason`), `blocked` (`need`), `validatorFailing` (`outcome`, `runs`, `error`), `autopilotStopped` (`reason`, `item`, `change`, `detail`, the last two `null` when absent), `queueItem` (`slug`, and `approval`, `unapproved` or `changed`) and `autopilotPlanner` (`outcome`, for a planning item "Autopilot planner items" gives).
- A `kind` is `planning`, `approval`, `task-dead`, `task-regressed`, `change-regressed`, `change-archived`, `after-land-failed`, `validator-failing`, `autopilot-stopped` or `queue-item`; an archived change that needs steering is a `change-regressed` item.
- A blocked need in JSON is the stated text as read, its whitespace kept; only the text line collapses it.
- A running item is `change`, `task`, `pid`, `startedAt` (the lock's time written as `toISOString()` writes it), `elapsedSeconds` and `command`; a paused item is `change`, `task`, `pausedUntil` (the pause's `until` as written) and `command`.
- A landed item is `change`, `archivedAt`, `command`, then `disclosures` (`deviated`, `missingContext`, `outsideScope`, each a count) when one of the counts is above 0.

The goldens in `tests/fixtures/json-golden/` are TypeScript's output,
printed by `print-inbox-goldens.mjs.txt` beside them at the time
`2026-10-24T12:00:00.000Z`, with the running lock's pid replaced by
`<pid>`. Each case's base folder holds `checkout`, a copy of its fixture,
and `home`, an empty home folder. The `records` case copies
`tests/fixtures/json-records/` and builds, as the script's header says, a
git repository on `main` without `openspec/changes/archive/033-wait`, the
worktree `<base>/worktree` on the branch `osq/033-wait` that adds it, a
running lock for task 1 of `030-run` started 125 seconds before the time,
and an `after-land.json` for the change `035-gone`; its Rust test writes
`osq.toml` with `[vcs]` holding `enabled = true` and `author = "osq
<osq@example.com>"` before the first commit, and its own pid in the lock.

#### Scenario: Inbox JSON equals TypeScript's
- **WHEN** `InboxFeature::at(1792843200000)` with the case's empty scratch home runs `inbox` with the row's arguments on the case's `checkout`, built as "Inbox JSON" says
- **THEN** its output text, with its own pid replaced by `<pid>`, equals the row's golden, byte for byte, and after each `--json` run the copy's cursor file holds `{"lastLook":"2026-10-24T12:00:00.000Z"}` and one newline:

| Case | Arguments | Golden |
|---|---|---|
| repo | `--json` | `repo.json` |
| repo, cursor at `2026-10-01T10:00:00.000Z` | `--json` | `repo-cursor.json` |
| records | `--json` | `records.json` |
| records | none | `records.txt` |
