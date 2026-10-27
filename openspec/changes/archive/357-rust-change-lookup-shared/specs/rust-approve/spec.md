## MODIFIED Requirements

### Requirement: Approve arguments
`ApproveFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `approve` and `reject`. An
`approve` invocation's arguments `--base-ok` and `--ignore-dirty` are
flags, which may appear anywhere and more than once, and every other
argument is a change id. `approve` SHALL return
`FeatureError::usage("approve", "expected one change id, got <n>")` for an
invocation with `n` change ids when `n` is not 1, before it reads any
file. The flags change only what "Approval refusals with git on" refuses.
Every other failure of `approve` SHALL be `FeatureError::failed` with the
command `approve` and the message the other approve requirements name.

#### Scenario: Approve argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `approve` with no args | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `queue` with args `1` | `UnknownCommand` error displayed `unknown command: queue` |
| `approve` with args `--base-ok`, `--ignore-dirty` | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `--base-ok`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `approve` with args `--ignore-dirty`, `9`, `--base-ok`, `--base-ok` | `Failed` error displayed `approve failed: no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Approve lookup
`approve` SHALL approve the first active change folder whose name matches
the query, found with rust-storage `find_change` with `slug` false and the
active location, as rust-storage "Change id lookup" says: a folder matches
when rust-core `parse_change_id` reads the query into an id that names the
folder, as rust-core "Change ids" says, and a query it refuses matches no
folder. With git off, as "Worktree approval" says, the folders are
rust-storage `list_changes` of the root, in its order. With git on, they are
the active entries of rust-storage `list_tree_changes` over `change_trees`
for the root, built from the `worktree_list` of a `GitVcs` at the root with
the config's `timeouts` and no stacked folders, in that order, so a change
approved into its osq worktree is found there, as TypeScript's
`findSteeringChange` finds it; a failing worktree listing SHALL fail with
the `VcsError`'s display. The worktrees `change_trees` is built from are
each one on a branch `osq/<folder>` that holds
`openspec/changes/<folder>/.run/approved` or
`openspec/changes/archive/<folder>/.run/approved` as a file. With git on and
no active match, `approve` SHALL take the first archived entry of those
trees, in that order, that lies in a tree whose `folder` is not none,
matches the query, and has steering triggers as "Steering refusal" derives
them, as TypeScript's `listArchivedSteering` finds one, taking the matching
archived entries from rust-storage `changes_named`. With no match,
`approve` SHALL fail with the display of the `find_change` error: rust-core
"Change not found"'s text for the query as given with `slug` false, or,
when `parse_change_id` refuses the query, the `ChangeIdError`'s display;
`approve` and `reject` fail so at the point they would refuse a query that
matches nothing. No other archived folder, and no rejected folder, ever
matches.

#### Scenario: Approved folder for a query
- **WHEN** `approve` runs with the row's query on a root whose active change folders are `001-alpha`, `012-beta`, `012-beta-two` and `x-y`, and whose archived folder is `003-gamma`, each a valid change folder
- **THEN** it approves the row's folder, writing its `.run/approved`, and no other folder gains one, or it gives the row's `Failed` error:

| Query | Result |
|---|---|
| `1` | `001-alpha` |
| `001` | `001-alpha` |
| `  1  ` | `001-alpha` |
| `001-alpha` | `001-alpha` |
| `12` | `012-beta` |
| `012-beta-two` | `012-beta-two` |
| `x` | `no change matches "x"; give the change's number, such as 7 or 007, or its full folder name` |
| `x-y` | `x-y` |
| `3` | `no change matches "3"; give the change's number, such as 7 or 007, or its full folder name` |
| `alpha` | `no change matches "alpha"; give the change's number, such as 7 or 007, or its full folder name` |
| `012-beta-t` | `no change matches "012-beta-t"; give the change's number, such as 7 or 007, or its full folder name` |
| `1]` | `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `0O1` | `"0O1" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |

#### Scenario: Reject refuses a query that is not a change id
- **WHEN** `reject` runs with the arguments `1]`, `--reason`, `why` on a root whose one active change folder `001-a` holds `proposal.md` and `tasks/1.md`
- **THEN** it gives a `Failed` error for the command `reject` with the message `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name`, and leaves every file in place

#### Scenario: Archived changes found for steering
- **WHEN** `approve` runs with the query `1`, calling the feature's `run`, on a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds the case `merge-001`, with the `osq.toml` of "Default-branch worktree approvals", changed as the row says
- **THEN** it gives a `Failed` error displayed `approve failed: ` and the row's message, every `osq/` branch points where it pointed before the run, the tree record gains no line, and every file under the worktree's `openspec/changes/` keeps its bytes:

| Change | Message |
|---|---|
| `.run/regressed/change.md` holds `reason: verify_red` | `Change 001-alpha-twice needs steering: change regression (verify_red). Rust approve steers an archived change only past a default-branch trigger.` |
| no `.run/regressed/change.md` | `no change matches "1"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Reject refusals
`reject` SHALL find the change as "Approve lookup" does, then refuse, in
this order and writing nothing, with `FeatureError::failed("reject", ..)`:
no match, with the "Approve lookup" text; then, with TypeScript's
`rejectSpec` texts, a folder already under `openspec/changes/rejected/`,
any `.run/running/*.pid` file, and an approved change that has not failed.
Approved means `.run/approved` holds non-blank text. Failed means the
"Reject eligibility" rule holds.

#### Scenario: Reject outcomes
- **WHEN** `reject` runs with the arguments `1`, `--reason`, `why` on a root whose one active change folder `001-a` holds `proposal.md`, `tasks/1.md` and `tasks/2.md` and the row's other files, every marker holding the text `x`
- **THEN** it gives the row's `Failed` message, displayed after `reject failed: `, and leaves every file in place, or, where the row says rejected, it moves the folder to `openspec/changes/rejected/001-a`:

| Other files | Result |
|---|---|
| none | rejected |
| `.run/approved` holding `sha` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/approved` holding two spaces | rejected |
| `.run/approved` holding `sha`, `.run/dead/1.md` | rejected |
| `.run/approved` holding `sha`, `.run/dead/1.md`, `.run/done/1` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/approved` holding `sha`, `.run/regressed/change.md` | rejected |
| `.run/approved` holding `sha`, `.run/regressed/2.md`, `.run/done/2` | rejected |
| `.run/approved` holding `sha`, `.run/dead/9.md` | `Change 001-a is approved and healthy; only a failed change may be rejected.` |
| `.run/running/1.pid`, `.run/dead/1.md` | `Change 001-a has a running task; rejection is refused.` |
| `.run/approved` holding `sha`, `.run/running/zz.pid`, `.run/regressed/change.md` | `Change 001-a has a running task; rejection is refused.` |
| the folder `openspec/changes/rejected/001-a` | `Cannot reject 001-a: destination "openspec/changes/rejected/001-a" already exists.` |

#### Scenario: Reject with no match
- **WHEN** `reject` runs with the arguments `7`, `--reason`, `why` on the "Reject outcomes" root with no other files
- **THEN** it fails with `no change matches "7"; give the change's number, such as 7 or 007, or its full folder name`, and writes nothing
