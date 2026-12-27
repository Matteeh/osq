## ADDED Requirements

### Requirement: Circle items
With git on, the Needs you group SHALL hold one item for each circle
rust-storage `read_stack_circles` finds among the stacked folders "Inbox trees"
reads. Its change is the circle's `reject` folder, with its id as "Needs-you
items" says and the title of the first listed change with that folder name, or
empty text. Its command is the circle's `command()`, and its line is
`  <id>: <title> — <detail> — <command>` with the circle's `detail()`. The
items the changes in the circle have for other reasons stay as they are. With
git off there is none.

#### Scenario: Inbox names a circle
- **WHEN** the inbox runs as text and with `--json` on a scratch git repository on `main` whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, and whose only changes are the approved stacked approvals `001-a`, titled `First`, with the lines `002-b x overlap c`, and `002-b`, titled `Second`, with `001-a x`, each with one task
- **THEN** the Needs you group is the one line `  002: Second — 001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again — osq reject 002 --reason "waits in a circle"`, and the `needsYou` array holds the one object `{"kind":"waiting-circle","change":{"id":"002","title":"Second"},"task":null,"command":"osq reject 002 --reason \"waits in a circle\"","waitingCircle":{"changes":["001-a","002-b"],"detail":"001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again"}}`

#### Scenario: No circle item
- **WHEN** the inbox runs on the repository of "Inbox names a circle" after the row's change
- **THEN** its text is `Inbox empty.` and a newline:

| Change |
|---|
| `002-b`'s `.run/stacked-on` holds nothing |
| `osq.toml` sets `enabled = false` |

## MODIFIED Requirements

### Requirement: Needs-you order
The Needs you group SHALL list, as TypeScript's `readInbox` does, the
items of "Needs-you items", then those of "Archived items", then the item
of "After-land failed item", then that of "Validator failing item", then
that of "Autopilot stopped item", then those of "Queue approval items",
then those of "Circle items", sorted stably by id.

#### Scenario: Items of one change in TypeScript's order
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project with no `osq.toml` holding the unapproved active change `049-draft`, titled `Draft`, and the archived change `050-all`, titled `All`, whose change stream's one event is `validator_ran` at `2026-10-22T09:00:00.000Z` with the outcome `failed` and the output `boom`, with `{"change":"050-all","command":"pnpm build","exitCode":1,"failedAt":"2026-10-22T10:00:00.000Z"}` as its `after-land.json` under the real home's `watch_state_dir` of that project, removed when the test ends, and an `openspec/.run/autopilot-stop.md` with `reason: land_stopped`, `item: all-item`, `change: "050"`, `command: osq land 050`, `at: 2026-10-22T10:00:00.000Z` and an empty body
- **THEN** its output text is exactly these lines, each followed by a newline:

| Line |
|---|
| `Needs you` |
| `  049: Draft — osq approve 049` |
| `  050: All — after-land command failed — osq land 050` |
| `  050: All — validator failed 1× in a row: boom — osq show 050` |
| `  050: All — autopilot stopped: land_stopped — osq land 050` |
| `Running` |
| `  (none)` |
| `Landed since last look` |
| `  (none)` |

### Requirement: Inbox JSON
With `--json`, the inbox SHALL print TypeScript's
`JSON.stringify(inbox, null, 2)` of the same groups the text prints, as
`osq --json` prints it: an object of `needsYou`, `running` and `landed`,
each an array in the text's order, with two-space indentation and strings
escaped as `JSON.stringify` escapes them.

- A needs-you item is `kind`, `change` (`id`, `title`), `task` (`null`, or `number` and `title`), `command`, then each of these that the item has: `beforeApproval` (`true`, for an approval item with steps first), `stuck` (`fingerprint`, the dead marker's `fingerprint`, for a task that died stuck), `steering` (`trigger`, `reason`), `blocked` (`need`), `validatorFailing` (`outcome`, `runs`, `error`), `autopilotStopped` (`reason`, `item`, `change`, `detail`, the last two `null` when absent), `queueItem` (`slug`, and `approval`, `unapproved` or `changed`) `autopilotPlanner` (`outcome`, for a planning item "Autopilot planner items" gives) and `waitingCircle` (`changes`, the circle's folders, and `detail`, for the item "Circle items" gives, which TypeScript does not have).
- A `kind` is `planning`, `approval`, `task-dead`, `task-regressed`, `change-regressed`, `change-archived`, `after-land-failed`, `validator-failing`, `autopilot-stopped`, `queue-item` or `waiting-circle`; an archived change that needs steering is a `change-regressed` item.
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
