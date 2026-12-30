## ADDED Requirements

### Requirement: Change operation
`ShowFeature` SHALL offer one operation, `change`, with the summary `One
change: its plan, tasks, next step, and review or landing facts`,
`Access::Read`, the path `changes/{change}` and one input, `change`, described
as `the change's id or full folder name`. It answers with "Change document" of
the one change the input names, among the folders "Show lookup" lists, and
writes nothing.

As in TypeScript's `resolveWebChange`, the input, trimmed, names the change
whose folder name it equals, else the change whose folder starts with the
number it is. No match SHALL give `FeatureError::not_found`, and several
`FeatureError::conflict`. Another operation SHALL give
`FeatureError::unknown_operation`, an input without a text `change`
`FeatureError::usage("change", "expected a change")`, and a change that cannot
be read `FeatureError::failed`.

#### Scenario: Change operation offered
- **WHEN** `ShowFeature` is asked for its operations
- **THEN** it lists exactly one, with the name, summary, access, path and input above

#### Scenario: Change operation refusals
- **WHEN** the feature is called with the operation `changes`, and with `change` and the inputs `{}` and `{"change":7}`
- **THEN** the first gives `UnknownOperation` and the others a `Usage` error displayed `usage of change: expected a change`

#### Scenario: Change not found or ambiguous
- **WHEN** the operation is called with the row's input on a copy of `show-project` that also holds `archive/010-second`, `archive/012-both` and `rejected/012-both`
- **THEN** it gives the row's error, and the input `010-archived` still answers with that change:

| Input | Error | Text |
|---|---|---|
| two spaces | `NotFound` | `Change selector is empty` |
| `099` | `NotFound` | `Change "099" was not found` |
| `active` | `NotFound` | `Change "active" was not found` |
| `../001-active` | `NotFound` | `Change "../001-active" was not found` |
| `10` | `Conflict` | `Change id "10" matches 2 preserved folders` |
| `012-both` | `Conflict` | `Change selector "012-both" matches folders in more than one location` |

### Requirement: Change document
The document of a change SHALL be the one TypeScript's `getWebChange` gives for
`/api/changes/<id>`, with the same members and values, without `runsAfter` and
without the review's `notices`; a client treats both as optional. Its members
are:

- `folderKey`, the folder name; `id`, its leading number or null; `slug`, the
  name after that number and a hyphen; `title`, else the folder name; `state`
  and `location`, both `active`, `archived` or `rejected`.
- `planner`, `rejection` (`reason` and `timestamp`, null unless rejected), from
  rust-storage "Change document facts".
- `brief`, the text of `brief.md` below its frontmatter, or null; `goal`;
  `dependsOn`, `reads` and `writes`.
- `review`, as "Change document review" says.
- `land`, the `land` object of `show --json`, or null for a change that is not
  archived.
- `nextStep`, the `state`, `command` and `detail` of `show`'s next step, or
  null for a rejected change.
- `planHandoff`, null for a rejected change, else `text`, two lines that hand
  the change's `plan-prompt.md` to a planner, and `promptReady`, whether that
  file exists.
- `autoSteer`, always null: Rust osq does not steer on its own.
- `planRun`, null unless an active change has a `read_plan_run` record, else
  its `outcome`, `detail` and `startedAt`, the record's time only while it is
  `running`.
- `asOf`, the time of the call as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
- `tasks`, as "Change document tasks" says.

The fixtures in `tests/fixtures/document-golden/` are TypeScript's output,
printed by the script `print-document-goldens.mjs.txt` beside them with the
clock `2026-10-02T12:00:00.000Z`.

#### Scenario: Fixture change documents
- **WHEN** the operation is called with the row's input on the `checkout` of a fresh base folder that is set up as the row's case in `print-document-goldens.mjs.txt` says, with `vcs.enabled` where the case has it
- **THEN** `asOf` is a time after the goldens' clock, and with it set to that clock, the running task's elapsed seconds counted to that clock, and the base folder's path replaced by `<base>`, the document equals the row's golden:

| Input | Golden |
|---|---|
| `002` | `approved-002.json` |
| `003` | `running-003.json` |
| `004-dead` | `dead-004.json` |
| ` 5 ` | `steering-005.json` |
| `006` | `blocked-006.json` |
| `011` | `rejected-011.json` |
| `2` | `measured-002.json` |
| `2` | `worktree-002.json` |
| `10` | `archived-010.json` |
| `10` | `land-landed-010.json` |
| `10` | `land-no-branch-vcs-010.json` |
| `10` | `land-unmoved-010.json` |
| `10` | `land-two-commits-010.json` |
| `10` | `land-sync-stopped-010.json` |

#### Scenario: Change document fallbacks
- **WHEN** the operation is called on a copy of `show-project` where `001-active` has a brief of the planner `claude` and the text `Text.` and a manifest of the planner `codex`, `011-rejected` has only its `rejected.md` with the reason `From the marker` and a time, and `020-no-title` has a proposal without a title
- **THEN** the documents give the planner `codex`, the brief `Text.` and a newline, that reason and time, and the title `020-no-title`, and the rejection is null once the marker has no time

### Requirement: Change document tasks
`tasks` SHALL hold one object per task in task order, with `taskNumber`,
`title`, `declaredScope`, `acceptance`, `verify`, `state` and `result` as
`show --json` reads them, and:

- `resolvedScope`, the files the scope names under the project root, each with
  `relativePath` and `absolutePath`, null when no such file exists; a pattern
  that matches nothing gives none.
- `attempts`, `cost` (the sum, null when no attempt reported one) and
  `costCoverage` (`reported` and `total` attempts), from rust-storage "Task
  history", and `duration`, the seconds of `read_measured_ms`, or null.
- `reason`, the dead marker's, else the regressed marker's, else null.
- `runningStart`, the time of the running task's lock, and
  `runningElapsedSeconds`, the whole seconds from it to `asOf`, never below 0;
  both null for a task that does not run or has no readable lock.
- `recertifications`, the task's rows of `show --json`, each with `actor`
  `human`.

#### Scenario: Running task without a readable lock
- **WHEN** the operation is called for `003-running` on a copy of `show-project` whose running task's lock is `4242`, and again with a lock that starts in the year 2126
- **THEN** the task is `running` both times, first with a null `runningStart` and `runningElapsedSeconds`, then with the lock's time and 0 seconds

### Requirement: Change document review
`review` SHALL be null unless the change is active and not approved. Then it
holds what a person reads before approving: the proposal's `goal`, `nonGoals`,
`surface`, `decisions`, `humanSteps` and `contract`, each without HTML comments
and trimmed; `digest`, the `digest` object of `show --json`, and `digestText`,
the digest's lines as `show` prints them, without the `Flag:` lines; and
`deltas`, one object per capability the change writes, in name order, with its
`capability` and `requirements`.

A delta's requirements come in the order added, modified, removed, renamed.
Each has `operation`, `name`, `from`, the old name of a renamed one or null,
`proposed`, the block the delta holds for an added or modified one or null, and
`living`, the block of that name, for a renamed one of its old name, in the
project's living spec, or null when there is none and for an added one.

#### Scenario: Fixture change reviews
- **WHEN** the operation is called with the row's input on a `checkout` set up as "Fixture change documents" says
- **THEN** the document, changed the same way, equals the row's golden:

| Input | Golden | What it proves |
|---|---|---|
| `1` | `active-001.json` | a review without living specs |
| `001-active` | `review-001.json` | every kind of delta requirement, a brief and a prompt |
| `007` | `unplanned-007.json` | a template proposal |
| `7` | `planned-007.json` | a planner run that ended with lint errors |
| `7` | `planning-007.json` | a planner run of a live process |

## MODIFIED Requirements

### Requirement: Show status and next step
`show` SHALL print the `Status:` line, the `Next:` line and each task's
status as TypeScript does. An archived change is `done` and `landed`, or
`dead (needs steering) — osq plan <id>` when its markers hold a steering
trigger; without one, with `vcs.enabled` and git on, an archived change
the default branch does not hold, as "Show land lines" decides landed, is
`archived (not landed) — osq land <id>`. A rejected change prints no
`Next:` line. An active change follows `readActiveNextStep` without the
auto-steer record: `planning`, `unplanned`, `ready for approval`,
`dead (needs steering)`, `dead` with a retry command, a circle, `blocked`,
a stopped archive, then `running`. An approved active change has a stopped
archive when it has a task, every task is done and its `.run/archive-tried`
(rust-archive "Done reaction") is a file: its state is `blocked`, with the
detail `its archive stopped; this command says why, or archives it` and the
command `osq archive <id>`, in the text, in `status` and in `--json`. An approved active change with no running task is in a circle
when git is on and rust-storage `read_stack_circles`, given the folders
directly under rust-vcs `stacked_root`, names its folder in a circle's
`folders`; its state is `blocked`, with the circle's `detail()` as the detail
and its `command()` as the command, in the text, in `status` and in `--json`.
TypeScript has neither step.

An active change whose rust-storage `read_plan_run`, with the process table
`/proc`, gives a `running` record is `planning`, with the detail `since <time>`
and the command `osq show <id>`, before any other step; an approved change has
no such record. When an active change's step is `running` and its
`read_usage_pause` ends after now, the detail is `paused until <time>`. Both
times are written `YYYY-MM-DD HH:MM UTC`, seconds cut off. `show`, `status`,
`--json` and "Change document" give the same step.

For an active or archived change whose first steering trigger
is its change-level regression marker with reason `sync_verify_red`, the
detail `needs steering` SHALL read `needs steering, or osq retry <id>
change if the red verify came from outside the change`, as TypeScript's
"Next step detail and format" says.

#### Scenario: Status and next step from markers
- **WHEN** a test runs `show 1` on a scratch root holding only the files `golden/print-status-table.mjs.txt` in the change folder writes for the row: `openspec/changes/001-a/proposal.md` titled `A works` with the row's frontmatter, its `tasks/1.md` titled `When a runs, it works`, and the row's other files, paths relative to the change folder
- **THEN** the output's `Status:` line, `Next:` line and first task line, trimmed, are the row's:

| Row | Status | Next | Task line |
|---|---|---|---|
| unapproved | `Status: [unapproved]` | `Next: ready for approval — osq approve 001` | `[ ] 1. When a runs, it works [pending]` |
| unapproved, no verify | `Status: [unapproved]` | `Next: unplanned — osq lint 001` | `[ ] 1. When a runs, it works [pending]` |
| unapproved, sentinel verify | `Status: [unapproved]` | `Next: unplanned — osq lint 001` | `[ ] 1. When a runs, it works [pending]` |
| unapproved, sentinel verify, brief | `Status: [unapproved]` | `Next: unplanned — osq plan 001` | `[ ] 1. When a runs, it works [pending]` |
| approved | `Status: [pending]` | `Next: running — osq show 001` | `[ ] 1. When a runs, it works [pending]` |
| approved, done 1 | `Status: [done]` | `Next: running — osq show 001` | `[x] 1. When a runs, it works [done]` |
| approved, running 1 | `Status: [running]` | `Next: running — osq show 001` | `[>] 1. When a runs, it works [running]` |
| dead verify_red | `Status: [dead]` | `Next: dead — osq retry 001 1` | `[!] 1. When a runs, it works [dead] (reason: verify_red)` |
| dead blocked | `Status: [dead]` | `Next: dead (needs steering) — osq plan 001` | `[!] 1. When a runs, it works [dead] (reason: blocked)` |
| dead entry_missing | `Status: [dead]` | `Next: dead (needs steering) — osq plan 001` | `[!] 1. When a runs, it works [dead] (reason: entry_missing)` |
| dead stuck | `Status: [dead]` | `Next: dead (needs steering) — osq plan 001` | `[!] 1. When a runs, it works [dead] (reason: crashed)` |
| dead blocked, done 1 | `Status: [dead]` | `Next: running — osq show 001` | `[!] 1. When a runs, it works [dead] (reason: blocked)` |
| regressed 1 scope_regression passed | `Status: [regressed]` | `Next: dead — osq retry 001 1` | `[ ] 1. When a runs, it works [regressed]` |
| regressed 1 scope_regression | `Status: [regressed]` | `Next: dead (needs steering) — osq plan 001` | `[ ] 1. When a runs, it works [regressed]` |
| regressed change sync_conflict | `Status: [done]` | `Next: dead (needs steering) — osq plan 001` | `[x] 1. When a runs, it works [done]` |
| regressed change requirement_changed | `Status: [done]` | `Next: dead (needs steering) — osq plan 001` | `[x] 1. When a runs, it works [done]` |
| regressed change verify_red | `Status: [done]` | `Next: dead (needs steering) — osq plan 001` | `[x] 1. When a runs, it works [done]` |
| regressed change verify_path_missing | `Status: [done]` | `Next: dead (needs steering) — osq plan 001` | `[x] 1. When a runs, it works [done]` |
| regressed change sync_verify_red | `Status: [done]` | `Next: dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001` | `[x] 1. When a runs, it works [done]` |
| regressed change other | `Status: [done]` | `Next: dead — osq retry 001 change` | `[x] 1. When a runs, it works [done]` |

#### Scenario: Archived change stopped by a red verify after sync
- **WHEN** a test runs `show` with the arguments `1` and `openspec/changes/archive/001-a` on a scratch root whose only change is the archived folder `openspec/changes/archive/001-a`, an approved one-task change titled `A works` whose task is done and whose `.run/regressed/change.md` holds `reason: sync_verify_red`
- **THEN** the output's `Next:` line, trimmed, is `Next: dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001`

#### Scenario: Next step in a circle
- **WHEN** a test runs `show 001`, `show 001 --json`, `show 003` and `status` on a scratch git repository on `main` whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, and whose only changes are the approved stacked approvals, each with one task: `001-a` with the lines `002-b x overlap c`, `002-b` with `001-a x`, and `003-c` with `001-a x`
- **THEN** `show 001` holds the line `Next: blocked (001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again) — osq reject 002 --reason "waits in a circle"`; its `--json` has the `next` object with that state, command and detail; `show 003` holds `Next: running — osq show 003`; and `status` holds the first line's text after `  next: ` for `001-a` and `002-b` alike

#### Scenario: Steering and running come before a circle
- **WHEN** a test runs `show 001` on the repository of "Next step in a circle" after `001-a`'s stacked copy gains the row's file
- **THEN** its `Next:` line, trimmed, is the row's:

| File | Next |
|---|---|
| `.run/regressed/change.md` with `reason: sync_conflict` | `Next: dead (needs steering) — osq plan 001` |
| `.run/running/1.pid` | `Next: running — osq show 001` |

#### Scenario: Next step of a stopped archive
- **WHEN** a test runs `show 1`, `show 1 --json` and `status` on a scratch root whose only change is the active `001-a`, titled `A works`, approved, with one task, `.run/archive-tried` holding a line, and the row's other files
- **THEN** the `Next:` line of `show`, trimmed, is the row's, the `next` object of `--json` has that state, detail and command, and `status` holds the line's text after `  next: `:

| Files | Next |
|---|---|
| `.run/done/1` | `Next: blocked (its archive stopped; this command says why, or archives it) — osq archive 001` |
| none | `Next: running — osq show 001` |
| `.run/done/1` and `.run/regressed/change.md` with `reason: commit_failed` | `Next: dead — osq retry 001 change` |

#### Scenario: Next step of a planned or paused change
- **WHEN** a test runs `show 1` and `status` on a scratch root whose only change is `001-a`, with a verify command and one task, and the row's records, where the planner's record began at `2026-10-02T09:30:59.000Z`
- **THEN** both print the row's next step, and `show 1` prints `landed` for the archived folder `archive/001-a` with a live planner and a pause until 2126:

| Records | Next |
|---|---|
| a planner whose process, the test's own, is alive | `planning (since 2026-10-02 09:30 UTC) — osq show 001` |
| a planner whose process has ended | `ready for approval — osq approve 001` |
| approved, a planner whose process is alive | `running — osq show 001` |
| approved, a pause until `2126-01-02T03:04:59.000Z` | `running (paused until 2126-01-02 03:04 UTC) — osq show 001` |
| approved, a pause until `2026-10-02T03:04:05.000Z` | `running — osq show 001` |
| a pause until `2126-01-02T03:04:59.000Z` | `ready for approval — osq approve 001` |
| approved, that pause, task 1 dead with `verify_red` | `dead — osq retry 001 1` |
