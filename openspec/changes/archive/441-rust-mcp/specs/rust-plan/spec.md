## ADDED Requirements

### Requirement: Prepare again
For an unapproved change in the root that holds a `brief.md`, `plan <id>`
SHALL build the prompt "Plan prompt" describes again, from the change's
`brief.md` as it is now and from today's `PLANNER.md`, specs, decisions and
history, and write only that change's `plan-prompt.md`. The title is the
proposal's, or the folder's name without one. The dependencies are the
proposal's `depends_on` ids that name an archived change in the root, in
their order. The section `## Active failures` is left out. The output SHALL
be the text of "Plan handoff" with the next step `unapproved`, and with
`--print` "Plan print" applies.

#### Scenario: A plan prepared again
- **WHEN** `plan --next` makes `005-beta` in a copy of `tests/fixtures/plan-repo`, its `plan-prompt.md` is overwritten with `old`, and `plan` runs with `5`, then after the same overwrite with `005-beta --print`, then with `5` once `.claude/commands/osq-plan.md` exists
- **THEN** the first and third run write the prompt `plan --next` wrote, byte for byte, and no other file; their output is that of `plan --next` with `next: unapproved`, the third one with the Claude Code line; and the second one prints the prompt and leaves `old`

#### Scenario: A plan without a readable proposal
- **WHEN** `plan 9` runs on a change `009-bare` with only a `brief.md`, and again when its `proposal.md` has no title and the `depends_on` `["77", 3, "x]"]`
- **THEN** the prompt holds `# Change: 009 - 009-bare`, `Change ID: 009`, `Change Folder: 009-bare`, no dependencies, and the brief

### Requirement: Plan file operations
The plan feature SHALL offer five operations on the files of one change that
waits for approval, each marked as a tool and without a path. Each takes a
`change`, the change's id or full folder name, and answers with a text:

| Operation | Access | Further inputs | Answer |
|---|---|---|---|
| `list_files` | `Read` | none | one path per line, sorted |
| `read_file` | `Read` | `path` | the file's text |
| `write_file` | `Plan` | `path`, `text` | `wrote <path> (<bytes> bytes)` |
| `edit_file` | `Plan` | `path`, `old_text`, `new_text` | `edited <path>` |
| `delete_file` | `Plan` | `path` | `deleted <path>` |

They SHALL reach files only through rust-storage "Plan files".
`edit_file` SHALL replace `old_text` only when it occurs exactly once, and
otherwise change nothing. The change SHALL be an active one in the root that
rust-storage `find_change` finds and `awaits_approval`. Each refusal below
changes no file:

| Case | Error |
|---|---|
| an input is missing or not a text | `usage`, `<name> must be a string` |
| `old_text` is empty | `usage`, `old_text is empty` |
| the change is approved or archived, in the root, a worktree or a stacked folder | `conflict`, `change <folder> is approved; only an unapproved change's files move` |
| no change matches, or only a rejected one | `not_found`, rust-storage `ChangeLookupError`'s text |
| storage finds no file | `not_found`, its text |
| storage refuses in another way | `conflict`, its text |
| `old_text` does not occur | `conflict`, `old_text not found in <path>` |
| `old_text` occurs more than once | `conflict`, `old_text occurs <n> times in <path>` |

#### Scenario: Plan file operation data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** they are the five of the first table, in that order, each a tool with the access and inputs of its row and no path

#### Scenario: Plan files of a change that waits
- **WHEN** `write_file` writes `hå` to `tasks/1.md` of `001-demo`, and `list_files`, `read_file`, `delete_file` and `read_file` again run for it by the ids `001` and `1`
- **THEN** they answer `wrote tasks/1.md (3 bytes)`, `proposal.md` and `tasks/1.md`, `hå`, `deleted tasks/1.md`, and the error `file not found: tasks/1.md`

#### Scenario: Plan file edits
- **WHEN** `proposal.md` holds `a b b` and `edit_file` runs with the row's `old_text` and the `new_text` `c`
- **THEN** it gives the row's result:

| `old_text` | Result | `proposal.md` after |
|---|---|---|
| `a` | `edited proposal.md` | `c b b` |
| `z` | `old_text not found in proposal.md` | `a b b` |
| `b` | `old_text occurs 2 times in proposal.md` | `a b b` |
| empty | `old_text is empty` | `a b b` |

#### Scenario: Plan file refusals
- **WHEN** `write_file` runs for the approved `002-sealed`, the archived `003-old`, the rejected `004-no` and the id `x]`, with the path `../x.md`, and with the path `7`, a number, and the operation `move_file` is called
- **THEN** each gives the error of its case, `move_file` gives `unknown_operation`, and no file changes

#### Scenario: Plan files of a change in a worktree
- **WHEN** `read_file` runs in a git project for a change that sits approved in a worktree only
- **THEN** it gives `change 005-away is approved; only an unapproved change's files move`

## MODIFIED Requirements

### Requirement: Steering lookup
`plan <id>` SHALL read the root's config with rust-config `load_config` and
list the changes it may steer. With `vcs.enabled` off, they are rust-storage
`list_changes` of the root. With it on, they are rust-storage
`list_tree_changes` of rust-storage `change_trees` of the root, with one
candidate per entry of rust-vcs `worktree_list` of a `GitVcs` at the root
with the config's `timeouts`, and no stacked folders. A change is matched
when rust-core `parse_change_id` reads the id with `slug` false into an id
that names its folder, as rust-core "Change ids" says, taking the matches
from rust-storage `changes_named` as rust-storage "Change id lookup" says,
and read with rust-storage `read_change`. An id `parse_change_id` refuses matches no
change; for `plan <name> --brief <file>` it is then a name for a new
change and is not refused.

`plan <id>` SHALL steer the first active change that matches; else, with
vcs on, the first archived change that matches, sits in a tree that names
it, and has a trigger. Its steering triggers are those TypeScript's
`deriveSteering` gives, in its order: none unless `.run/approved` exists;
then the change trigger of `.run/regressed/change.md`, `conflict` for
`sync_conflict`, `requirement_changed` for `requirement_changed` and
`regression` for `verify_red`, `verify_path_missing` or `sync_verify_red`;
then each task file's trigger in task order, `regression` for a regressed
marker unless its reason is `scope_regression` and `verification_passed`
is `true`, else, for a task with no done marker, `blocked` for a dead marker
whose reason is `blocked` or `entry_missing` and `stuck` for one whose
`stuck` is `true`.

When the active change that matches has no trigger, no `.run/approved` and a
`brief.md`, `plan` SHALL do what "Prepare again" says. When no change
matches, or the active change that matches sits in the root and has neither
a trigger nor a plan to prepare again, `plan` SHALL fail with
`No active change matching "<id>" needs a plan or steering.`
and write nothing, or, when `parse_change_id` refuses the id, with the
`ChangeIdError`'s display. When the active change that matches sits in a tree that
names it and has no trigger, `plan` SHALL fail with
`<folder> is approved and needs no steering; osq plan <id> reopens an approved change only when it needs steering`,
`<id>` being the folder's leading digits, and write nothing. When
`read_change` fails, `plan` SHALL fail with `Cannot read <folder>: <error>`,
and a config or git error SHALL fail `plan` with its display, each writing
nothing.

#### Scenario: Nothing to steer
- **WHEN** `plan` runs with the row's id on a copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** it gives a `Failed` error for the command `plan` with the row's message, and every file in the copy is unchanged:

| Id | Message |
|---|---|
| `8` | `No active change matching "8" needs a plan or steering.` |
| `99` | `No active change matching "99" needs a plan or steering.` |

#### Scenario: Steering refuses an id that is not a change id
- **WHEN** `plan` runs with the row's id on a copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** it gives a `Failed` error for the command `plan` with the row's message, and every file in the copy is unchanged:

| Id | Message |
|---|---|
| `8]` | `"8]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `009-unapproved-x` | `No active change matching "009-unapproved-x" needs a plan or steering.` |
