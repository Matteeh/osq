## MODIFIED Requirements

### Requirement: Needs-you items
The Needs you group SHALL hold, as TypeScript's `projectNeedsYou`,
`applySteeringItems` and `formatInboxText` do under `DEFAULT_CONFIG`, the
items of each active change whose snapshot has `proposal`, in listing
order, placed with the group's other items as "Needs-you order" says. A
change's id is its snapshot id, or its folder name when that is empty; its
title is its snapshot title, or empty text. A task's title is its
`TaskFile` title, or `<id>.md` when that is empty.

A change contributes, in this order:

1. When it is not approved: a planning item when its verify, trimmed, is
   empty or the placeholder, with the command `osq plan <id>` when its
   snapshot has `brief`, else `osq lint <id>`; otherwise an approval item
   with the command `osq approve <id>`, which asks for the steps first when
   its snapshot's `before_approval` is not `None`. The placeholder is a
   verify that splits into exactly three words, `node`, then `-e` or
   `--eval`, then a word that reads `process.exit(0)` once its whitespace is
   removed and its trailing `;` characters are dropped. Words split on
   whitespace, and a single or double quote groups text up to the same
   quote and is removed.
2. When its folded change record has regressed: a change-regressed item
   with the command `osq retry <id> change`.
3. For each task, in task id order, whose folded status is `Dead` or
   `Regressed`: a task-dead or task-regressed item with the command
   `osq retry <id> <n>`.

An approved change has steering triggers, in this order: from its
`change_regressed` marker, `conflict` for the reason `sync_conflict`,
`requirement_changed` for `requirement_changed`, and `regression` for
`verify_red`, `verify_path_missing` or `sync_verify_red`; then for each
task in task id order, `regression` with the regressed marker's reason when
the task has one, unless that reason is `scope_regression` and the marker's
`verification_passed` is true; else nothing when the task's `done` marker
exists; else, from its dead marker, `blocked` for the reason `blocked` or
`entry_missing`, or `stuck` when the marker's `stuck` is true. Each trigger
carries the marker's reason. When a change has a trigger, only the item its
first trigger targets stays, the change-regressed item for the change's
trigger and the task-dead or task-regressed item of the task otherwise, and
the change's other items are dropped. The item that stays gets the command
`osq plan <id>` and that trigger. A `blocked` trigger on a task also
carries a need: for `entry_missing`, `missing entry files ` followed by the
dead marker's entries joined by `, `, or `(not stated)` when there are no
entries; otherwise the task's `blocked` section, or `(not stated)` when it
has none. Every run of whitespace in a need reads as one space.

Each item is one line, with `<head>` for `  <id>: <title>`:

| Item | Line |
|---|---|
| planning | `<head> — unplanned — <command>` |
| approval | `<head> — <command>` |
| approval with steps first | `<head> — do the steps before approval first — <command>` |
| change-regressed | `<head> — change regressed — <command>` |
| task-dead or task-regressed | `<head> — task <n>: <task title> — <command>` |
| change-regressed with a trigger | `<head> — needs steering: <trigger> (<reason>) — <command>` |
| change-regressed with the trigger `regression` and reason `sync_verify_red` | `<head> — needs steering: regression (sync_verify_red) — <command>, or osq retry <id> change if the red verify came from outside the change` |
| task item with a trigger | `<head> — task <n>: <task title> — needs steering: <trigger> (<reason>) — <command>` |
| task item with a trigger and a need | `<head> — task <n>: <task title> — needs steering: <trigger> (<reason>): <need> — <command>` |

#### Scenario: Needs you of the active fixture
- **WHEN** `InboxFeature::new()` runs `inbox` on the crate fixture `tests/fixtures/needs-you/`, a copy of the golden fixture without its `archive/` folder
- **THEN** its output text is exactly these lines, each followed by a newline:

| Line |
|---|
| `Needs you` |
| `  001: Unplanned with a brief — unplanned — osq plan 001` |
| `  002: Unplanned without a brief — unplanned — osq lint 002` |
| `  003: Ready plan — osq approve 003` |
| `  004: Steps first — do the steps before approval first — osq approve 004` |
| `  005: Plain halts — change regressed — osq retry 005 change` |
| `  005: Plain halts — task 2: When two runs, it crashes — osq retry 005 2` |
| `  006: Blocked task — task 1: When the key is missing, the task blocks — needs steering: blocked (blocked): The task needs the API key from the human. — osq plan 006` |
| `  007: Missing entry files — task 1: When the entry is read, it exists — needs steering: blocked (entry_missing): missing entry files src/missing.rs, lib/gone.rs — osq plan 007` |
| `  008: Stuck task — task 1: When it runs, it times out — needs steering: stuck (timeout) — osq plan 008` |
| `  009: Change regression to steer — needs steering: regression (verify_red) — osq plan 009` |
| `  010: Passing scope regression — task 1: When its files change, it recertifies — osq retry 010 1` |
| `Running` |
| `  (none)` |
| `Landed since last look` |
| `  (none)` |

#### Scenario: Placeholder verifies
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project whose one active change `001-plan` holds `brief.md` and a `proposal.md` with the title `Plan` and the row's verify
- **THEN** its one needs-you line is the row's line:

| Verify | Line |
|---|---|
| `node -e "process.exit(0)"` | `  001: Plan — unplanned — osq plan 001` |
| `node --eval 'process.exit( 0 );;'` | `  001: Plan — unplanned — osq plan 001` |
| `node -e "process.exit(1)"` | `  001: Plan — osq approve 001` |
| `node -p "process.exit(0)"` | `  001: Plan — osq approve 001` |
| `node -e "process.exit(0)" extra` | `  001: Plan — osq approve 001` |

#### Scenario: Blocked task without a stated need
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project whose one active change `001-ask`, titled `Ask`, is approved and has one task `1`, titled `When asked, it blocks`, whose event file ends with a `dead` event with the reason `blocked`, whose dead marker has the reason `blocked`, and which has no result file
- **THEN** its one needs-you line is `  001: Ask — task 1: When asked, it blocks — needs steering: blocked (blocked): (not stated) — osq plan 001`

#### Scenario: Change triggers of each reason
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project whose approved active changes `001-conflict`, `002-requirement`, `003-path` and `004-sync`, titled `Conflict`, `Requirement`, `Path` and `Sync`, each have one task and `.run/regressed/change.md` with the reason `sync_conflict`, `requirement_changed`, `verify_path_missing` and `sync_verify_red`
- **THEN** its Needs you group is exactly these lines:

| Line |
|---|
| `  001: Conflict — needs steering: conflict (sync_conflict) — osq plan 001` |
| `  002: Requirement — needs steering: requirement_changed (requirement_changed) — osq plan 002` |
| `  003: Path — needs steering: regression (verify_path_missing) — osq plan 003` |
| `  004: Sync — needs steering: regression (sync_verify_red) — osq plan 004, or osq retry 004 change if the red verify came from outside the change` |

### Requirement: Archived items
Each archived change from a worktree tree SHALL give at most one needs-you
item, as TypeScript's `readNotLanded` and `archivedSteeringItem` do, sorted
with the rest by id. With steering, its first trigger prints
`<head> — needs steering: <trigger> (<reason>) — osq plan <id>`, which
ends `, or osq retry <id> change if the red verify came from outside the
change` for the trigger `regression` with reason `sync_verify_red`, as
"Needs-you items" says. Without,
`<head> — archived, not landed — osq land <id>` prints when the default
branch lacks `openspec/changes/archive/<folder>` and `osq/<folder>` holds
its `.run/approved`. `<head>` is `  <id>: <title, else folder>`.

#### Scenario: Archived worktree changes
- **WHEN** `InboxFeature::new()` runs `inbox` with vcs on, as "Worktree changes with vcs on and off" says, on a scratch git repository on `main` whose commit holds the active change `001-draft` titled `Draft change`, unapproved, where every change has one task `tasks/1.md` titled `When run, it works`, and which has one worktree per row on the branch `osq/<folder>`, each holding the row's change and committed on its branch
- **THEN** its Needs you group holds, in this order, `  001: Draft change — osq approve 001` and then the row's lines:

| Folder | Worktree holds | Line |
|---|---|---|
| `002-wait` | approved archived change titled `Waiting change`, with an `archived` event | `  002: Waiting change — archived, not landed — osq land 002` |
| `003-steer` | approved archived change with no title and `.run/regressed/change.md` with `reason: sync_verify_red` | `  003: 003-steer — needs steering: regression (sync_verify_red) — osq plan 003, or osq retry 003 change if the red verify came from outside the change` |
| `004-noapproved` | archived change with no `.run/approved` | none |
| `006-blocked` | approved archived change titled `Blocked archive` with `.run/dead/1.md` with `reason: blocked` | `  006: Blocked archive — needs steering: blocked (blocked) — osq plan 006` |
| `007-merged` | approved archived change titled `Merged change`, its branch merged into `main` | none |
| `008-active` | approved active change titled `Active change` with `.run/dead/1.md` with `reason: verify_red`, uncommitted | `  008: Active change — task 1: When run, it works — osq retry 008 1` |
