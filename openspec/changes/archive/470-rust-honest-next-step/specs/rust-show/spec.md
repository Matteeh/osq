# Spec Delta: rust-show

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
`read_usage_pause` ends after now, the detail is `paused until <time>`. Without
such a pause, and when a task is pending and none runs, the detail is
`no task runs right now`; TypeScript prints none there, so a golden with such a step has
that detail added. Both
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
| approved | `Status: [pending]` | `Next: running (no task runs right now) — osq show 001` | `[ ] 1. When a runs, it works [pending]` |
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
- **THEN** `show 001` holds the line `Next: blocked (001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again) — osq reject 002 --reason "waits in a circle"`; its `--json` has the `next` object with that state, command and detail; `show 003` holds `Next: running (no task runs right now) — osq show 003`; and `status` holds the first line's text after `  next: ` for `001-a` and `002-b` alike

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
| none | `Next: running (no task runs right now) — osq show 001` |
| `.run/done/1` and `.run/regressed/change.md` with `reason: commit_failed` | `Next: dead — osq retry 001 change` |

#### Scenario: Next step of a planned or paused change
- **WHEN** a test runs `show 1` and `status` on a scratch root whose only change is `001-a`, with a verify command and one task, and the row's records, where the planner's record began at `2026-10-02T09:30:59.000Z`
- **THEN** both print the row's next step, and `show 1` prints `landed` for the archived folder `archive/001-a` with a live planner and a pause until 2126:

| Records | Next |
|---|---|
| a planner whose process, the test's own, is alive | `planning (since 2026-10-02 09:30 UTC) — osq show 001` |
| a planner whose process has ended | `ready for approval — osq approve 001` |
| approved, a planner whose process is alive | `running (no task runs right now) — osq show 001` |
| approved, a pause until `2126-01-02T03:04:59.000Z` | `running (paused until 2126-01-02 03:04 UTC) — osq show 001` |
| approved, a pause until `2026-10-02T03:04:05.000Z` | `running (no task runs right now) — osq show 001` |
| a pause until `2126-01-02T03:04:59.000Z` | `ready for approval — osq approve 001` |
| approved, that pause, task 1 dead with `verify_red` | `dead — osq retry 001 1` |

### Requirement: Show dependency readiness
A dependency of an approved active change SHALL count as met, as
TypeScript's `isDependencyDone` says, when rust-core `parse_change_id`
reads it with `slug` false into an id that names an archived change folder,
or an active change folder whose every task file has a done marker, as
rust-core "Change ids" says. A dependency `parse_change_id` refuses is
never met. A rejected change, a missing one and an active one
without task files never count as met, and an unmet dependency makes the
change `blocked`.

A stacked approval, a change in a folder directly under rust-vcs `stacked_root`,
lies outside the project, so its proposal's dependencies are not looked up
beside it. It waits for the entries of rust-vcs "Awaited changes" for it, those
of its overlap lines included, except one that any tree lists as archived: the
loop cuts it onto that one. Each is named by its folder's leading digits, or its
folder name without any, in the order of the entries.

#### Scenario: Dependency readiness from folders
- **WHEN** a test runs `show 1` on a scratch root built as "Status and next step from markers" says, for the row
- **THEN** the output's `Status:` line, `Next:` line and first task line, trimmed, are the row's:

| Row | Status | Next | Task line |
|---|---|---|---|
| depends 002 missing | `Status: [blocked]` | `Next: blocked (waiting for 002) — osq show 002` | `[ ] 1. When a runs, it works [pending]` |
| depends 2 archived | `Status: [pending]` | `Next: running (no task runs right now) — osq show 001` | `[ ] 1. When a runs, it works [pending]` |
| depends 002 rejected | `Status: [blocked]` | `Next: blocked (waiting for 002) — osq show 002` | `[ ] 1. When a runs, it works [pending]` |
| depends 002 active unfinished | `Status: [blocked]` | `Next: blocked (waiting for 002) — osq show 002` | `[ ] 1. When a runs, it works [pending]` |
| depends 002 active done | `Status: [pending]` | `Next: running (no task runs right now) — osq show 001` | `[ ] 1. When a runs, it works [pending]` |
| depends 002 active no tasks | `Status: [blocked]` | `Next: blocked (waiting for 002) — osq show 002` | `[ ] 1. When a runs, it works [pending]` |

#### Scenario: Waiting changes of a repository
- **WHEN** a test builds a git repository with git on, whose checkout holds the approved `001-a`, whose worktree on `osq/002-b` holds the archived `002-b`, and whose stacked approvals are as the rows say, each with one task, and runs `show` for each and `status`
- **THEN** the `Status:` and `Next:` lines are the row's, and `status` prints the same next step:

| Stacked approval | Status | Next |
|---|---|---|
| `003-c`, depends on `001` | `[blocked]` | `blocked (waiting for 001) — osq show 001` |
| `004-d`, with overlap lines on `001-a`, `002-b` and `003-c` | `[blocked]` | `blocked (waiting for 001, 003) — osq show 001` |
| `005-e`, depends on `002` | `[pending]` | `running (no task runs right now) — osq show 005` |
