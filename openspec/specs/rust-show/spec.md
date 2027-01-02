# rust-show Specification

## Purpose
The show feature prints one change's details as TypeScript's `osq show` does. It holds the feature's logic and its command, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/show/** -->
The rust-show capability SHALL own the `osq-feature-show` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Show crate ownership
- **WHEN** file ownership is resolved for the show feature
- **THEN** system maps `crates/features/show/**` to rust-show

### Requirement: Show command
`osq-feature-show` SHALL expose one public item, `ShowFeature`, a unit
struct that implements core's `Feature`. Its `name()` is `show`. Its
`commands()` are three `Command`s, in this order: `show`, with the summary
`show detailed change information, tasks, and event timeline` and the usage
`[--json] <id>`; then `spec`, with the summary
`list living capabilities and their requirements, or print one requirement`
and the usage `[capability] [requirement]`; then `status`, with the summary
`show status overview of change folders and tasks` and the usage `` (empty
text). `run` refuses every other command with
`FeatureError::unknown_command` naming the invocation's command. The crate
depends on no other feature crate.

#### Scenario: Show feature commands
- **WHEN** a test asks `ShowFeature` for its name and commands, and runs it with the command `inbox` and no arguments on a scratch project root
- **THEN** its name is `show`, it lists exactly the `show` command, then the `spec` command, then the `status` command with those summaries and usages, and the run returns `FeatureError::unknown_command` displaying as `unknown command: inbox`

### Requirement: Show arguments
Before it reads any file, `show` SHALL take every argument `--json`, in any
position and any number of times, as the request for JSON output, and
exactly one other argument as the change id. With no other argument or more
than one, it fails with `FeatureError::usage("show", "expected <id>")`. An
id that is empty after trimming fails with `FeatureError::usage("show",
"specify a spec ID to show (e.g. osq show 001)")`, TypeScript's text after
its `Error: ` prefix.

#### Scenario: Show argument errors
- **WHEN** a test runs `show` with the row's arguments on a root that holds no `openspec/` folder
- **THEN** it gives the row's `Usage` error, displayed as the row's text:

| Arguments | Text |
|---|---|
| none | `usage of show: expected <id>` |
| `1`, `2` | `usage of show: expected <id>` |
| two spaces | `usage of show: specify a spec ID to show (e.g. osq show 001)` |

#### Scenario: Show JSON arguments
- **WHEN** a test runs `show` with the row's arguments, on a root that holds no `openspec/` folder for an error row and on a scratch copy of `tests/fixtures/show-project` for the output row
- **THEN** it gives the row's result:

| Arguments | Result |
|---|---|
| `--json` | `Usage` error displayed `usage of show: expected <id>` |
| `1`, `--json`, `2` | `Usage` error displayed `usage of show: expected <id>` |
| `--json`, two spaces | `Usage` error displayed `usage of show: specify a spec ID to show (e.g. osq show 001)` |
| `--json`, `approved`, `--json` | output text equal to `tests/fixtures/json-golden/approved-002.json` once the copy's path is replaced by `<base>/checkout` |

### Requirement: Show lookup
`show` SHALL find the change as TypeScript's `resolveSpecFolder` does,
except for how an id names a folder.
With `vcs.enabled` and git on, as "Show git state" says, the listing is
the storage kernel's `list_tree_changes` over `change_trees` of the root,
every `worktree_list` entry as a tree candidate, and the folders under
`stacked_root` of the vcs config, the repository root and `HOME`, as the
inbox reads them; otherwise it is `list_changes` of the root. A trimmed id
holding `/` that names a directory, absolute or under the root, is that
folder, archived or rejected by its parent folder. Any other id is the
first change in the listing's order whose folder the id names when
rust-core `parse_change_id` reads it with `slug` true, as rust-core
"Change ids" says, found with rust-storage `find_change` with `slug` true
and the active, archived and rejected locations, as rust-storage "Change id
lookup" says. When `parse_change_id` refuses the id, `show` SHALL
fail with `FeatureError::failed("show", ..)` and the `ChangeIdError`'s
display in place of the not-found text of "Show lookup errors".

#### Scenario: Show lookup forms
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's first line is the golden's first line

#### Scenario: Show lookup edge forms
- **WHEN** a test runs `show` with the row's argument on a scratch root whose one active change folder is the row's folder, holding only a `proposal.md` of `---\ntitle: Edge\n---\n## Goal\n\nGoal.\n`
- **THEN** the output's first line is the row's line, or it gives the `Failed` error for the command `show` with the row's message:

| Argument | Folder | Result |
|---|---|---|
| `0002` | `0002` | line `Spec: 0002 (0002)` |
| `02` | `02-x` | line `Spec: 02-x (02)` |
| `2` | `002-x` | line `Spec: 002-x (002)` |
| `x` | `002-x` | line `Spec: 002-x (002)` |
| `x-alpha` | `x-alpha` | line `Spec: x-alpha (x-alpha)` |
| `alpha` | `x-alpha` | message `no change matches "alpha"; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `002-x-y` | `002-x` | message `no change matches "002-x-y"; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `-2` | `0-2-x` | message `"-2" is not a change id; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |
| `2]` | `002-x` | message `"2]" is not a change id; give the change's number, such as 7 or 007, its full folder name, or that name without its number` |

### Requirement: Show lookup errors
When nothing matches, `show` SHALL fail with `FeatureError::failed("show",
..)` and the display of the rust-storage `find_change` error, rust-core
"Change not found"'s text for the id as given with `slug` true. A found
folder without `proposal.md` fails with the text `Neither proposal.md nor
spec.md found in <folder>`, `<folder>` the root joined with the folder's
path, which is TypeScript's text after its `Show error: ` prefix.

#### Scenario: Show errors equal TypeScript's
- **WHEN** a test runs `show` with the row's argument on a scratch copy of `tests/fixtures/show-project`
- **THEN** it gives the `Failed` error whose message equals the row's golden in `tests/fixtures/golden/` with its `Show error: ` prefix and final newline removed and `<root>` replaced by the scratch root, except that a golden holding TypeScript's not-found text `Spec "<id>" not found in specs or archive` stands for rust-core "Change not found"'s text for `<id>` with `slug` true:

| Argument | Golden |
|---|---|
| `999` | `unknown-999.err.txt` |
| `012` | `no-proposal-012.err.txt` |

### Requirement: Show text
`show` SHALL return `Output::text` holding TypeScript's `formatShowText`
for the found change and one newline, as `osq show <id>` prints it with
vcs off, with the line of
"Show runs after" below `Depends on:` and the lines of "Show notices" before the
digest. Event data values print as JavaScript's `String()` prints them,
keys in file order. The goldens in `tests/fixtures/golden/` are
TypeScript's output for `tests/fixtures/show-project`, printed by
`print-goldens.mjs.txt` beside them, which adds the notice lines TypeScript's
`osq approve` prints, changed as rust-specs "Approval notices" says, and also writes the
`.run/running/1.pid` marker of `003-running` that git does not keep.

#### Scenario: Show text equals TypeScript's
- **WHEN** a test runs `show` with the row's argument on a scratch copy of `tests/fixtures/show-project`
- **THEN** the output text equals the row's golden in `tests/fixtures/golden/`, byte for byte:

| Argument | Golden |
|---|---|
| `1` | `active-001.txt` |
| `approved` | `approved-002.txt` |
| `003` | `running-003.txt` |
| `004-dead` | `dead-004.txt` |
| `5` | `steering-005.txt` |
| `006` | `blocked-006.txt` |
| `007` | `unplanned-007.txt` |
| `10` | `archived-010.txt` |
| `openspec/changes/archive/010-archived` | `archived-010.txt` |
| `011` | `rejected-011.txt` |

#### Scenario: Show outline
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's outline equals its golden's outline, and for the arguments `5` and `006` the whole output equals the golden. The outline of a text is its lines before the line `Planning Sessions:`, without the `Verification:` and `Validation:` blocks (each heading line and the lines after it that start with a space) and without the run lines: lines that start, after their indent, with `Pre-spawn verify:`, `Retries:`, `Stuck:`, `Focused runs:`, `Mutation:`, `Survived:`, `Dependencies added:`, `Instructions changed after approval:` or `Disclosures:`

#### Scenario: Show run history
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's `Tasks:` and `Event Timeline:` sections equal its golden's, and for the arguments `approved`, `003` and `004-dead` the whole output equals the golden. A section is its heading line and the lines after it that start with a space

#### Scenario: Show approval digest
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's `Planning Sessions:` section (its heading line and the lines after it that start with a space) equals its golden's; for the arguments `1` and `007` the digest without its flag lines equals the golden's; and for the argument `011` the whole output equals the golden. The digest is the text from its line that starts with `Change: ` to the end, and its flag lines are the lines that start with `Flag: `

#### Scenario: Show digest flags
- **WHEN** a test runs `show` with the arguments `1` and `007` on a scratch copy of the fixture
- **THEN** each whole output equals its golden

#### Scenario: Show archived change
- **WHEN** a test runs `show` with the arguments `10` and `openspec/changes/archive/010-archived` on a scratch copy of the fixture
- **THEN** each whole output equals `archived-010.txt`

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

### Requirement: Show git state
`show` SHALL read the root's `osq.toml` with the config kernel's
`load_config`, and fail with `FeatureError::failed("show", ..)` and the
config error's display when it refuses the file. Git is on, as TypeScript's
`selectVcs` decides, when the vcs kernel's `GitVcs` at the root, bounded by
the config's `timeouts`, gives a `root()` that names the root itself, both
paths with their symlinks resolved; a `root()` of none or an error means git
is off. With git on, every later git read that fails makes `show` fail with
`FeatureError::failed("show", ..)` and the `VcsError`'s display. The default
branch is the vcs kernel's `default_branch` with `vcs.defaultBranch`, or
`main` when unset, as its fallback.

#### Scenario: Show refuses a bad config
- **WHEN** a test runs `show 10` on a scratch copy of `tests/fixtures/show-project` whose `osq.toml` holds `[vcs]` with `enabled = "yes"`
- **THEN** it gives the `Failed` error for `show` whose message equals the display of the error `load_config` gives for that root

### Requirement: Show land lines
For an archived change, `show` SHALL print TypeScript's `landLines`
after the `Event Timeline:` section. With git off the headline stays
`Land: git is off`. With git on, the change is landed when the default
branch holds the path `openspec/changes/archive/<folder>`, and its branch
is `osq/<folder>` when `list_branches` gives that exact name. The headline
is then `Land: landed`; for a change that has not landed and has no branch,
`Land: not landed; branch osq/<folder> not found`; and otherwise, with `<n>`
the `count_commits(branch, default branch)`, `Land: not landed; <default
branch> has not moved since archive` when `<n>` is 0, or `Land: not landed;
<default branch> has <n> new commit since archive, so osq land will sync and
verify again`, with `commits` for every `<n>` but 1. When the branch exists,
the line `  Diff: <files> files, +<added> -<removed>` from
`diff_stat(default branch, branch, ["openspec"])` follows the gate lines,
and no line prints when `diff_stat` gives none. After the `Halted:` line,
whatever git says, the line `  Sync stopped: <reason>: <first line of
message>` prints for the last `sync_stopped` event of the change's
`.run/events/change.jsonl` that holds string `reason` and `message` data,
when it comes after the last `synced` event holding a string
`defaultBranch` and a number `commits`, or no such sync exists, as
TypeScript's `readLastSync` reads them.

The goldens `land-*.txt` in `tests/fixtures/golden/` are TypeScript's
`osq show 10` output for a scratch copy of `tests/fixtures/show-project`
with `003-running`'s `.run/running/1.pid` marker written, each built as
`print-land-goldens.mjs.txt` beside them says: `git init -b main` in the
root and commits by `osq <osq@example.com>`. Its `landed` setup commits
every file on `main`. Its `no branch` setup commits every file but
`openspec/changes/archive/010-archived` on `main` and leaves that folder
untracked. Its `worktree, <m> moves` setup commits every file but that
folder on `main`, adds a worktree outside the root on a new branch
`osq/010-archived`, copies the folder there, adds the line `export const
more = 2;` to that worktree's `src/alpha.ts` and commits both on the
branch, then commits on `main` `<m>` times, the `<k>`th time adding the
line `export const move<k> = <k>;` to `src/beta.ts`. Its `sync stopped`
setup runs no git and appends to the archived change's
`.run/events/change.jsonl` a `synced` event at `2026-10-06T08:00:00.000Z`
with `defaultBranch` `main` and `commits` 2, then a `sync_stopped` event at
`2026-10-06T09:00:00.000Z` with `reason` `conflict` and `message`
`src/alpha.ts conflicts`, a newline and `second line`. A row with
`vcs.enabled` writes `osq.toml` with `[vcs]` holding `enabled = true` and
`author = "osq <osq@example.com>"` before the first commit, where the
script writes the same two keys in `osq.config.ts`.

#### Scenario: Show land lines equal TypeScript's
- **WHEN** a test builds the row's setup on a scratch copy of `tests/fixtures/show-project`, with `vcs.enabled` when the row says yes, and runs `show 10` on its root
- **THEN** the output text equals the row's golden in `tests/fixtures/golden/`, byte for byte, and these are its `Next:` and `Land:` lines:

| Setup | vcs.enabled | Golden | Next line | Land line |
|---|---|---|---|---|
| landed | no | `land-landed-010.txt` | `Next: landed` | `Land: landed` |
| no branch | no | `land-no-branch-010.txt` | `Next: landed` | `Land: not landed; branch osq/010-archived not found` |
| no branch | yes | `land-no-branch-vcs-010.txt` | `Next: archived (not landed) — osq land 010` | `Land: not landed; branch osq/010-archived not found` |
| worktree, 0 moves | yes | `land-unmoved-010.txt` | `Next: archived (not landed) — osq land 010` | `Land: not landed; main has not moved since archive` |
| worktree, 1 moves | yes | `land-one-commit-010.txt` | `Next: archived (not landed) — osq land 010` | `Land: not landed; main has 1 new commit since archive, so osq land will sync and verify again` |
| worktree, 2 moves | yes | `land-two-commits-010.txt` | `Next: archived (not landed) — osq land 010` | `Land: not landed; main has 2 new commits since archive, so osq land will sync and verify again` |
| sync stopped | no | `land-sync-stopped-010.txt` | `Next: landed` | `Land: git is off` |

The three worktree rows print `  Diff: 1 files, +1 -0`, and the sync stopped row prints `  Sync stopped: conflict: src/alpha.ts conflicts`.

### Requirement: Spec command
`spec` SHALL print what TypeScript's `specCommand` prints through
`lookupRequirement`, reading the living specs under `<root>/openspec/specs`
with the specs kernel. An empty argument counts as a missing one, as
TypeScript's check does.

- The capabilities are the names of the folders directly under
  `openspec/specs` that hold an entry named `spec.md`, file or not, sorted by byte order; a missing
  `openspec/specs` gives none.
- With no capability, `spec` prints each capability on its own line.
- With a capability that is not one of them, `spec` fails with
  `No living capability "<capability>". Capabilities: <capabilities joined by ", ">`
  and reads no path built from the argument.
- With a capability and no requirement, `spec` reads its `spec.md` with the
  specs kernel's `read_living_spec` and prints each requirement's `name` on
  its own line.
- With a requirement too, `spec` prints the `raw` block, then a newline, of
  the first requirement whose `name` equals the argument after the specs
  kernel's `normalize_requirement_name`. With none, `spec` fails with
  `<capability> has no requirement "<requirement>". osq spec <capability> lists them.`,
  naming the requirement as given.

A failure is `FeatureError::failed("spec", <message>)`, so the CLI writes
`spec failed: <message>` and a newline to stderr and exits 1. A `spec.md`
that cannot be read fails with the `SpecsError`'s display as the message.

#### Scenario: Spec equals TypeScript's
- **WHEN** a test runs `spec` with each row's arguments of `crates/features/show/tests/fixtures/spec-golden/spec.json`, on `crates/features/show/tests/fixtures/spec-project/` for the root `project` and on a new empty folder for the root `empty`
- **THEN** a row with code 0 gives output text equal to its `stdout`, and a row with code 1 gives a `Failed` error for the command `spec` that displays as `spec failed: ` and its `stderr` without the final newline:

| Row | Arguments | Result |
|---|---|---|
| `capabilities` | none | `alpha`, `beta` |
| `capabilities-blank-argument` | empty | `alpha`, `beta` |
| `alpha-requirements` | `alpha` | `First rule`, `Closed name`, `Last rule` |
| `alpha-requirements-blank-argument` | `alpha`, empty | `First rule`, `Closed name`, `Last rule` |
| `beta-no-requirements` | `beta` | no output |
| `first-rule` | `alpha`, `First rule` | the `First rule` block |
| `closed-name-padded` | `alpha`, `  Closed name  ` | the `Closed name ##` block |
| `closed-name-hashes` | `alpha`, `Closed name ##` | the `Closed name ##` block |
| `last-rule` | `alpha`, `Last rule` | the `Last rule` block without its trailing blanks |
| `unknown-capability` | `gamma` | `No living capability "gamma". Capabilities: alpha, beta` |
| `folder-without-spec` | `notes` | `No living capability "notes". Capabilities: alpha, beta` |
| `path-like-capability` | `../alpha` | `No living capability "../alpha". Capabilities: alpha, beta` |
| `unknown-requirement` | `alpha`, `first rule` | `alpha has no requirement "first rule". osq spec alpha lists them.` |
| `fenced-header` | `alpha`, `Fenced header` | `alpha has no requirement "Fenced header". osq spec alpha lists them.` |
| `empty-root-capabilities` | none | no output |
| `empty-root-unknown` | `alpha` | `No living capability "alpha". Capabilities: ` |

#### Scenario: Spec read failure
- **WHEN** a test runs `spec` with the argument `alpha` on a new folder whose `openspec/specs/alpha/spec.md` is a folder
- **THEN** it gives a `Failed` error for the command `spec` whose display starts with `spec failed: ` and the path of that `spec.md`

### Requirement: Spec arguments
Before it reads any file, `spec` SHALL take at most two arguments. With more,
it fails with
`FeatureError::usage("spec", "expected [capability] [requirement]")`;
TypeScript's command parser refuses them with its own text.

#### Scenario: Spec argument errors
- **WHEN** a test runs `spec` with the arguments `a`, `b` and `c` on a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error that displays as `usage of spec: expected [capability] [requirement]`

### Requirement: Status command
`status` SHALL refuse any argument with
`FeatureError::usage("status", "takes no arguments")` before it reads any
file. It reads the root's `osq.toml` and decides whether git is on as "Show
git state" says, failing as it says. It reads the watch state, the
after-land failure and the autopilot stop only through rust-storage
`read_watch_state`, `read_after_land_failure` and `read_autopilot_stop`,
and the failing validator run only through `validator_failing` over
`read_archived_events`, with the
home taken from the `HOME` environment variable; without `HOME` there is no
watch state, so the watcher line reads not running, and no after-land
failure. With git on, it reads the names of the archived folders on the
default branch with one `Vcs::list_folder`, and an archived change whose folder
is among them has landed: status starts no git process for it and reads no
other file of it. It returns `Output::text` holding the status text followed by one
newline.

#### Scenario: Status argument error
- **WHEN** a test runs `status` with the argument `1` on a root that holds no `openspec/` folder
- **THEN** it gives the `Usage` error displayed as `usage of status: takes no arguments`

#### Scenario: Damaged landed change
- **WHEN** a test runs `status` on a copy of `show-project` with git on, committed to `main`, before and after the `proposal.md` of `010-archived` becomes the bytes `FF FE` and a newline
- **THEN** both runs give the same text, which holds the line `Archived specs: 1`

### Requirement: Status text equals TypeScript's
The status text SHALL equal what TypeScript's `statusCommand` prints for the
same files, as `formatStatusOverview` and `formatWatcherLine` give it:

- `Active specs:`, then for each active change in every tree, in listing
  order, the line `<folder>: <title> [<status>] (approved|unapproved)`, for a
  change in a worktree its `  worktree: <path>` line, the running warning
  when a task runs, and its last sync lines, then `  next: <next step>` as
  "Show status and next step" gives it, then one line per task as `show`
  prints it, or `  (no tasks)`; a change folder with neither `proposal.md`
  nor `spec.md` is left out, and no change gives `  (none)`.
- A blank line, `Archived specs: <n>` counting the archived changes in every
  tree, and, with git on, `Not landed:` and one line
  `  <id>: <title> — osq land <id>` for each archived change whose next step
  is `archived (not landed)`, in numeric order.
- A blank line, `Rejected specs:` and one line per rejected change,
  `<folder>: <title> [rejected] (reason: <reason>, at: <timestamp>)`, each
  missing value read as `unavailable`, or `  (none)`.
- A blank line, then the watcher line; `Log: <path>` when `watch.log`
  exists; `After-land command failed for <id>: <command> — osq land <id>`
  for an after-land failure;
  `Validator <outcome> <runs>× in a row, last on <id>: <error> — osq show <id>`
  for a failing validator run; and
  `Autopilot stopped at <item>[ (change <change>)]: <reason> — <command>` for
  an autopilot stop.

The watcher line is `Watcher: running in the background, osq v<version>
(<commit>), pid <service pid>` with a service and a watcher record,
`Watcher: restarting in the background, pid <service pid>` with only a
service record, `Watcher: running in a terminal, osq v<version> (<commit>),
pid <watcher pid>` with only a watcher record, each followed by
`, waiting: <waiting>` when the watcher record has a waiting reason, and
`Watcher: not running — osq watch --background` with neither.

#### Scenario: Status text equals TypeScript's
- **WHEN** a test runs `status` on the row's scratch root, built as `golden/print-status-goldens.mjs.txt` in the crate's test fixtures builds the row's case, with `HOME` set to a fresh empty folder holding the row's watch records
- **THEN** its output equals the row's golden file in the crate's test fixtures, after `<state>` is replaced by the root's watch state folder, `<pid>` by the pid the row's live records name, and `<root>` by the scratch root:

| Case | Golden |
|---|---|
| a copy of `show-project` with 003-running's running marker | `status-project.txt` |
| an empty folder | `status-empty.txt` |
| the copy with a live terminal watcher record | `status-watch-terminal.txt` |
| the copy with live service and background watcher records, a waiting reason, and `watch.log` | `status-watch-background.txt` |
| the copy with only a live service record | `status-watch-restarting.txt` |
| the copy with a terminal watcher record naming a dead pid | `status-watch-dead.txt` |
| the copy with an after-land failure, a failing validator run on 010-archived and an autopilot stop | `status-pending.txt` |
| the copy under git with 002-approved running in worktree `<root>-wt` after a sync and a sync stop, and 010-archived in worktree `<root>-wt2`, not landed | `status-git.txt` |

### Requirement: Show JSON
With `--json`, `show` SHALL return `Output::text` holding TypeScript's
`formatShowJson` for the found change and one newline, as `osq show <id>
--json` prints it: JavaScript's `JSON.stringify` of the change details with
two-space indentation. Every value is the one the text view derives for the
same change; nothing is read twice in a different way.

The document's members are, in this order, each optional member left out
when absent: `id`, `folderName`, `folderPath` (the found folder's path),
`isArchived`, `location`, `title`, `status`, `approvedHash`, `dependsOn`,
`features` (`reads`, `writes`), `goal`, `contract`, `nonGoals`, `delta`,
`tasks`, `planningSessions`, `recertifications`, `timeline`; then, for an
active or archived change, `next` (`state`, `command`, `detail`) and
`afterLanding` when the after-landing steps are not empty; then `runsAfter`, as
"Show runs after" says; then, for an archived change, `validation` when its change stream holds a
`validator_ran` event, `land`, and `verification` when its events hold a
check or verification row; and last `digest`, the approval digest of a
change without an approval seal and `null` for every other change.

- A task is `taskNumber`, `fileName`, `title`, `status`, `verify`, `scope`, `entry`, `skills`, `acceptance`, then each of `deadReason`, `deadDiagnostic`, `regressedReason`, `regressedDiagnostic` and `resultContent` that is set, then `events`.
- An event is `taskNumber`, `type`, `timestamp`, then `data` when the line holds object or array data.
- A planning session is `sessionId`, `startTime`, `harness`, `model`, `agent` when set, `exitCode`, `wallSeconds`.
- A recertification is `taskNumber`, `timestamp`, `outcome`, `differingPaths`, `attribution` (each `path`, `attribution`), `verify`, `exitCode`, `timedOut`.
- `validation` is the data of the latest `validator_ran` event of the change stream by timestamp, as the file holds it.
- `land` is `folderName`, `landed`, `defaultBranch`, `mainCommits`, `gates` (each `kind`, `task`, `command`, `outcome`, `exitCode`, `durationSeconds`, `timestamp`, `findings`), `diff` (`files`, `added`, `removed`), `capabilities` (each `name`, `added`, `modified`, `removed`, `renamed`, a rename being `from`, `to`), `disclosures` (each `task`, `deviated`, `outsideScope`), `halt` (`reason`, `message`), `lastSync` (`timestamp`, `defaultBranch`, `commits`) and `lastSyncStop` (`timestamp`, `reason`, `message`). With git off, `landed`, `defaultBranch` and `mainCommits` are `null`.
- `verification` is `checks` (each `time`, `command`, `exitCode`) and `outcomes` (each `time`, `outcome`, `note`).
- `digest` is `change`, `goal`, `tasks` (each `number`, `title`, `scopeFiles`, `testsModify`, `existingTests`), `capabilities` (each `name`, `added`, `modified`, `removed`, `creates`), `decisions` (each `number`, `rule`), `humanSteps`, `beforeApproval` and `flags` (each `id`, `label`, `excerpt`), a flag's `id` being one of `shared_file`, `sensitive_path`, `verify_without_test`, `removed_requirement`, `unknown_capability`, `verify_starts_conflict`, `adr_departure` and `adr_check_modified`.

Strings are escaped as `JSON.stringify` escapes them. A number prints as
JavaScript prints the same 64-bit float: `1.0` in a file prints `1`. Event
data and `validation` keep the file's keys in JavaScript's own-property
order: keys that are canonical array indexes first, ascending, then the
others in file order, a repeated key keeping its first place and its last
value. A task's `scenarios` are never printed, as the text view does not
print them.

The goldens in `tests/fixtures/json-golden/` are TypeScript's output,
printed by `print-json-goldens.mjs.txt` beside them, with the scratch base
folder's path replaced by `<base>`. Each case's base folder holds
`checkout`, a copy of `tests/fixtures/show-project` with `003-running`'s
`.run/running/1.pid` marker written, `home`, its HOME, and for a worktree
setup `worktree`. A test replaces its own base folder's path, as given and
with symlinks resolved, by `<base>` in the output before it compares. Git
setups match "Show land lines": `landed` commits every file on `main`;
`no branch` commits every file but `openspec/changes/archive/010-archived`
on `main` and leaves that folder untracked; `worktree <folder>, <m> moves`
commits every file but `<folder>` on `main`, adds the worktree on a new
branch `osq/<folder name>`, copies the folder there, adds the line `export
const more = 2;` to that worktree's `src/alpha.ts`, commits both on the
branch, then commits on `main` `<m>` times, the `<k>`th time adding the line
`export const move<k> = <k>;` to `src/beta.ts`; `sync stopped` runs no git
and appends the `synced` and `sync_stopped` events "Show land lines" names.
A row with `vcs.enabled` writes `osq.toml` with `[vcs]` holding `enabled =
true` and `author = "osq <osq@example.com>"` before the first commit, where
the script writes the same two keys in `osq.config.ts`.

#### Scenario: Show JSON of a change that is not archived
- **WHEN** a test runs `show` with the row's argument and `--json` on the `checkout` of a fresh base folder, with no git
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals the row's golden in `tests/fixtures/json-golden/`, byte for byte:

| Argument | Golden |
|---|---|
| `1` | `active-001.json` |
| `approved` | `approved-002.json` |
| `003` | `running-003.json` |
| `004-dead` | `dead-004.json` |
| `5` | `steering-005.json` |
| `006` | `blocked-006.json` |
| `007` | `unplanned-007.json` |
| `011` | `rejected-011.json` |

#### Scenario: Show JSON head of an archived change
- **WHEN** a test runs `show` with the argument `10`, and then `openspec/changes/archive/010-archived`, and `--json` on the `checkout` of a fresh base folder, with no git
- **THEN** the head of each output, with the base folder's path replaced by `<base>`, equals the head of `archived-010.json`, where the head of a text is its text before its first line that starts with `  "validation": `, `  "land": `, `  "verification": ` or `  "digest": `

#### Scenario: Show JSON of an archived change
- **WHEN** a test builds the row's setup in a fresh base folder, with `vcs.enabled` when the row says yes, and runs `show` with the row's argument and `--json` on its `checkout`
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals the row's golden in `tests/fixtures/json-golden/`, byte for byte:

| Setup | vcs.enabled | Argument | Golden |
|---|---|---|---|
| none | no | `10` | `archived-010.json` |
| none | no | `openspec/changes/archive/010-archived` | `archived-path-010.json` |
| landed | no | `10` | `land-landed-010.json` |
| no branch | yes | `10` | `land-no-branch-vcs-010.json` |
| worktree `openspec/changes/archive/010-archived`, 0 moves | yes | `10` | `land-unmoved-010.json` |
| worktree `openspec/changes/archive/010-archived`, 2 moves | yes | `10` | `land-two-commits-010.json` |
| sync stopped | no | `10` | `land-sync-stopped-010.json` |

#### Scenario: Show JSON of a worktree change
- **WHEN** a test builds the setup worktree `openspec/changes/002-approved`, 1 moves, in a fresh base folder with `vcs.enabled`, and runs `show 2 --json` on its `checkout`
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals `worktree-002.json`, byte for byte, whose `folderPath` is `<base>/worktree/openspec/changes/002-approved`

### Requirement: Show land mode
When rust-specs `read_proposal_land` of the change's `proposal.md` gives a
`land` other than `Absent`, or a `try_text`, `show`'s text SHALL hold,
directly after its `Approval:` line, `Land: <mode>`, the mode being the
proposal's or, when it is `Absent` or `Invalid`, the config's
`land.default`, and then, when `try_text` is set, `Try: <try_text>`. A
proposal with neither key prints no land line, so "Show text" stays
TypeScript's text for it; these lines are Rust's only addition to it.
`show --json` does not change.

#### Scenario: Land lines
- **WHEN** a test adds the row's lines to the frontmatter of `001`'s proposal in a scratch copy of `tests/fixtures/show-project` and runs `show` with `1`
- **THEN** the output is `active-001.txt` with the row's lines inserted after its `Approval:` line

| Lines | Inserted |
|---|---|
| `land: manual` and `try: pnpm preview` | `Land: manual`, `Try: pnpm preview` |
| `land: auto` | `Land: auto` |
| `try: pnpm preview` | `Land: auto`, `Try: pnpm preview` |

### Requirement: Change operation
`ShowFeature` SHALL offer as its first operation `change`, with the summary `One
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
- **THEN** the first has the name, summary, access, path and input above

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
`/api/changes/<id>`, with the same members and values. Its members are:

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
- `runsAfter`, as "Show runs after" says.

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
the digest's lines as `show` prints them, without the `Flag:` lines;
`notices`, as "Show notices" says; `need`, as "Show plan review" says; and `deltas`, one object per capability the change writes, in name order, with its
`capability` and `requirements`.

A delta's requirements come in the order added, modified, removed, renamed.
Each has `operation`, `name`, `from`, the old name of a renamed one or null,
`proposed`, the block the delta holds for an added or modified one or null, and
`living`, the block of that name, for a renamed one of its old name, in the
project's living spec, or null when there is none and for an added one.

#### Scenario: Fixture change reviews
- **WHEN** the operation is called with the row's input on a `checkout` set up as "Fixture change documents" says
- **THEN** the document, changed the same way and without `need`, equals the row's golden:

| Input | Golden | What it proves |
|---|---|---|
| `1` | `active-001.json` | a review without living specs |
| `001-active` | `review-001.json` | every kind of delta requirement, a brief and a prompt |
| `007` | `unplanned-007.json` | a template proposal |
| `7` | `planned-007.json` | a planner run that ended with lint errors |
| `7` | `planning-007.json` | a planner run of a live process |

### Requirement: Graph operation
`ShowFeature` SHALL offer as its second operation `graph`, with the
summary `Every change and capability, and which change needs, reads or writes
which`, `Access::Read`, the path `graph` and no input. It answers with "Graph
document" and writes nothing. A config or git that cannot be read SHALL give
`FeatureError::failed`.

#### Scenario: Graph operation offered
- **WHEN** `ShowFeature` is asked for its operations, and `graph` is called on a folder whose `osq.toml` sets `vcs.enabled` to a text
- **THEN** the operations are `change`, `graph` and `actions`, the second as above, and the call gives an error whose text starts with `graph failed: `

### Requirement: Graph document
The document SHALL hold the members `capabilities`, `changes` and `edges`, with
the member names and values of TypeScript's `/api/graph`.

`capabilities` lists by name every folder of `openspec/specs/` with a
`spec.md`, apart from names that start with `_` or `.`: `kind` `capability`,
`id` and `folderKey` its name, `spec` the file's text, and `group` the sidecar's
or null. `changes` holds "Graph changes". `edges` lists each edge once, by the
bytes of its `key`, `<kind>:<from>-><to>`, with `key`, `kind`, `from` and `to`:

- `depends_on`, from a change to the one change a dependency names by its folder or its number. A dependency that names none or several gives no edge.
- `reads`, from a change to a capability in the list that its proposal reads.
- `writes`, from a change to each capability it has a delta spec for.

#### Scenario: Fixture graphs
- **WHEN** the operation is called on a fresh copy of `tests/fixtures/graph-project`, on `show-project` without git, and on `show-project` with git on, whose `010-archived` only its worktree's branch holds while `main` is one commit ahead
- **THEN** each document equals its golden in `tests/fixtures/graph-golden/`, compared as JSON with the golden's edges ordered by key

### Requirement: Graph changes
`changes` SHALL list every change folder with a `proposal.md` among those "Show
lookup" lists, by number, then name, those without a number last. Each has
`kind` `change`, `folderKey`, `id`, `slug`, `title`, `state`, `rejection` and
`planner` as "Change document" gives them; `created` and `approved` from
rust-storage "Change times", and `landed`, the archived time of an archived
change; `taskCount`, `doneCount` and `taskStates` in number order; `autoSteer`
null; and `attempts`, `execution` and `planning` as "Graph activity" says. A change whose plan waits for approval also
has `reviewNeed`, as "Show plan review" says, and no other change has that member.

`nextStep` is the change document's, or null for a change that is landed or
rejected. A change whose files do not read SHALL keep its node: its title is
its folder name and its `nextStep` null.

#### Scenario: An odd change hides nothing
- **WHEN** the proposal of `004-active` in a copy of `graph-project` has the frontmatter `title: [`
- **THEN** its node has the title `004-active`, a null `nextStep` and 2 done tasks, and `001-first` still has the title `The first`

#### Scenario: The next step in both documents
- **WHEN** both documents of every change are read on `show-project` in each git state of `tests/git_repo`: without git, landed, without a branch, with a worktree for `010-archived` or for `002-approved`, and with a stopped sync
- **THEN** each node's `nextStep` equals the change document's, or is null where that one's state is `landed` or `rejected`

### Requirement: Graph activity
`attempts` SHALL be the attempts of the change's tasks together. `execution`
sums the task streams of rust-storage "Stream activity", and `planning` its
"Planning sessions". Both have:

- `cost`, the sum of the reported costs, or null when none was reported;
- `costCoverage`, with the attempts or sessions that reported one, `reported`, and all of them, `total`;
- `tokens`, one entry for each harness and model by their bytes, with `harness`, `model`, `input`, `cachedInput`, `output`, `reasoning` and `total`. A planning session's total is its input and output, and one that reported no count gives no entry;
- `durations`, in seconds, of each task with a measured time or each session that ended;
- `firstAttemptPass`, with the tasks that passed at the first attempt, `reported`, and those that were tried, `total`; both 0 for `planning`.

TypeScript keeps only the last task's tokens of a harness and model. Rust SHALL
sum them over the tasks.

#### Scenario: Tokens of several tasks
- **WHEN** three tasks of a change each use 5 input tokens in `pi`, the first and third with the model `b` and the second with `a`
- **THEN** `execution.tokens` has the input 5 for `a` and then 10 for `b`

### Requirement: Show notices
For a change that is active and not approved, `show` SHALL print rust-specs
"Notice lines" of its folder, read with the config's `notices`, right before
the digest's `Change:` line, and the change document's review SHALL hold
`notices`: an object with `notices`, each with `id`, `severity`, `label` and
`detail`, then `maxShown` and `unusual`. For any other change `show` prints no
notice line. `show --json` does not change.

#### Scenario: Notices of an open plan
- **WHEN** a copy of `show-project` has the notice settings `maxShown = 1`, `maxTasks = 1` and `rulePaths = ["src/beta.ts"]`, and `007-unplanned` has the one assumption `It is fast.`
- **THEN** `show` prints for `001-active` the lines `Notices:`, `  RED scope reaches osq's rules — task 3: src/beta.ts` and `  6 more: removes requirements, departs from an ADR, 3 tasks, package.json in scope, tests.modify, new capability` before its `Change:` line, and for `007-unplanned` the lines `Notices: Nothing unusual` and `  GREY 1 assumption — It is fast.`; their documents have `unusual` true and false, and the first `maxShown` 1 and the first notice `rules_path`; and `002-approved` and `011-rejected` have no notice line and a null review

### Requirement: Show runs after
With git on, `show` SHALL say what an active change waits for: the entries of
rust-vcs "Awaited changes" once it is approved, and of "Awaited for approval"
before that. With git off, and for a change that is not active or waits for
nothing, there SHALL be no line and no member.

The text SHALL have the line `Runs after: <entries>` right after
`Depends on:`, the entries joined by `, `: `<folder> (depends_on)`, or
`<folder> (also writes <capabilities>)` with the capabilities joined by `, `
and `; approved again since` before the closing bracket when the entry is
`reapproved`. `show --json` and the change document SHALL have `runsAfter`, one
object per entry with `folder`, `capabilities`, null for a declared entry, and
`reapproved`, true, only when it is.

#### Scenario: A change that runs after another
- **WHEN** `001-a` is approved and writes `orders`, and `show`, `show --json` and the change document read `002-b` as the row says
- **THEN** all three say the same:

| `002-b` | Line | `runsAfter` |
|---|---|---|
| not approved, writes `orders` | `Runs after: 001-a (also writes orders)` | `[{"folder":"001-a","capabilities":["orders"]}]` |
| not approved, writes `billing`, depends on `001` | `Runs after: 001-a (depends_on)` | `[{"folder":"001-a","capabilities":null}]` |
| not approved, writes `billing` | none | none |
| approved, with the line `001-a sealed overlap orders`, `001-a`'s hash | `Runs after: 001-a (also writes orders)` | `[{"folder":"001-a","capabilities":["orders"]}]` |
| approved, with the line `001-a old overlap orders` | `Runs after: 001-a (also writes orders; approved again since)` | `[{"folder":"001-a","capabilities":["orders"],"reapproved":true}]` |
| archived | none | none |
| not approved, depends on `001`, git off | none | none |

### Requirement: Actions operation
`ShowFeature` SHALL offer as its third and last operation `actions`, with the
summary `What a person can do with one change`, `Access::Read`, no path and
one input, `change`, described as `the change's id or full folder name`. It has
no path because the server answers it together with the write token. It finds
the change as "Change operation" does and gives the same errors, with the
command `actions`. It answers with `folderKey`, the change's folder name,
`actions` and `manual`, as "Offered actions" says, and writes nothing.

#### Scenario: Actions operation offered
- **WHEN** `ShowFeature` is asked for its operations, and `actions` is called with `{}` and with `{"change":"099"}`
- **THEN** the last operation has the name, summary, access and input above and no path, and the calls give a `Usage` error displayed `usage of actions: expected a change` and `NotFound` with `Change "099" was not found`

### Requirement: Offered actions
`actions` SHALL list what a person can do with the change now, each as its
`verb`, the whole `command` it stands for, and `target`, the task or `change`
of a retry and null otherwise, in this order:

1. `approve`, `osq approve <id>`, when the next step is `ready-for-approval`.
2. Unless the next step's detail starts with `needs steering`: for an active
   change that regressed, `retry` with the target `change` and `reject`, `osq
   reject <id> --reason <text>`; for each of its dead or regressed tasks,
   `retry` with the task's number. For an archived change with git on, only
   `retry` with the target `change`, and only when its regression's reason is
   `commit_failed`.
3. `land`, `osq land <id>`, when nothing is listed so far, git is on, the
   change does not need steering, and it is archived on a branch of its own
   that has not landed.
4. `plan`, `osq plan <id> --run`, as "Planner offer" says.

`manual` SHALL hold the next step's command when it is none of the listed ones
and does not start with `osq show ` or `osq land `, and SHALL be empty
otherwise. A change without a next step has no action.

#### Scenario: Actions equal TypeScript's
- **WHEN** the operation answers for the row's change of a copy of `show-project`, with the row's git setup and halts
- **THEN** each document equals the row's member of the golden `actions-golden/actions.json`, which TypeScript's `getWebActions` printed for the same setup, without its `plan` actions, because no row has a `[planner]`:

| Member | What is listed |
|---|---|
| `active`, `approved`, `running`, `blocked`, `archived`, `rejected` without git | `approve` for the first, nothing for the others |
| `dead` | `retry` of task 1 |
| `steering`, `unplanned` without git | nothing, and `osq plan <id>` in `manual` |
| `regressed`: the change regressed and its task 2 died | `retry` of the change, `reject`, `retry` of task 2 |
| `active-vcs` | `approve` |
| `dead-vcs` | `retry` of task 1 |
| `steering-vcs`, `unplanned-vcs` | nothing, and `osq plan <id>` in `manual` |
| `landed-vcs`, `no-branch-vcs` | nothing |
| `unmoved-vcs`: archived in its worktree | `land` |
| `commit-failed-vcs`: the archive commit failed there | `retry` of the change |

### Requirement: Planner offer
`plan` SHALL be offered only when `osq plan <id> --run` would start a planner
by rust-plan "Plan run checks": git is on, `osq.toml` names a `[planner]` whose
harness osq can start, as rust-config "Startable harnesses" says, the change is unplanned or ready for approval, and its folder
holds `plan-prompt.md`. TypeScript offers it more often, because its planner
also runs on other harnesses and steers an approved change.

#### Scenario: When a planner can start
- **WHEN** the operation answers for the row's change of `show-project` in a git repository
- **THEN** the verbs are the row's, and `plan` has the command `osq plan <id> --run` and a null target:

| Change | `osq.toml` | `plan-prompt.md` | Verbs |
|---|---|---|---|
| `001-active` | git on, `[planner]` with `pi` | yes | `approve`, `plan` |
| `007-unplanned` | the same | yes | `plan` |
| `005-steering` | the same | yes | none |
| `007-unplanned` | the same | no | none |
| `007-unplanned` | git on, no `[planner]` | yes | none |
| `007-unplanned` | git on, `[planner]` with `claude` | yes | `plan` |
| `007-unplanned` | git on, `[planner]` with `codex` | yes | none |
| `007-unplanned` | `[planner]` with `pi`, git not on | yes | none |

### Requirement: Graph git commands
The graph operation SHALL start the same number of git commands however many
archived changes there are. Whether an archived change landed comes from the one
listing of the default branch's archive folder. The branch, the commit count and
the diff of a change, which no graph node shows, SHALL NOT be read.

#### Scenario: Git commands of a long archive
- **WHEN** a test counts the git commands of the graph operation on `show-project` with a landed archive, then commits three more archived changes with a dead marker and counts again
- **THEN** the second document has three more changes and the count is the same

### Requirement: Show plan review
For a change whose next step is `ready-for-approval`, both documents SHALL say
how much review its plan needs, as rust-specs "Plan review" does with the
config's `notices` and with how many parts use each part, counted from rust-linter
"Part uses" of the root: an object with `level` and `reasons`, in the change
document as its review's `need` and in the graph as the node's `reviewNeed`. For
any other change `need` is null. A workspace that does not read gives no counts
and SHALL NOT fail a document. `show` and `show --json` do not change.

#### Scenario: Need of a waiting plan
- **WHEN** both documents read `show-project`
- **THEN** `001-active` is `careful`, its first reason is `Removes 1 requirement`, and both say the same
- **AND** `002-approved`, `007-unplanned` and `011-rejected` have none

#### Scenario: Need of a used part
- **WHEN** two crates of other parts use the crate of `alpha`, of which `001-active` changes a requirement, and `wideUses` is 2, then 3, and then `Cargo.lock` is gone
- **THEN** the first says `Changes alpha, which 2 parts use`, the second does not, and the third ends with `osq could not read which parts use each other`
