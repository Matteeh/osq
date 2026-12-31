# Spec Delta: rust-approve

## MODIFIED Requirements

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
`openspec/changes/archive/<folder>/.run/approved` as a file. With git on,
`approve` SHALL first do what "Halted stacked approval" says. With git on and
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

## ADDED Requirements

### Requirement: Halted stacked approval
With git on, `approve` SHALL look for the stacked copies, as "Stacked cut" step 1
names them, whose folder the query's id names, which hold
`.run/regressed/change.md`, and whose `openspec/changes/<folder>` the checkout
does not hold:

- When the branch `osq/<folder>` exists by exact name, a cut had started and only has to go on. `approve` SHALL change nothing and fail with `<folder> halted while its worktree was being made; run osq retry <id> change`.
- Otherwise it SHALL give the change back to the checkout as a draft, the way "Stacked rejection" restores one but with no `rejected` event, and then approve that draft as any other.

A stacked copy that is not halted stays as it is, and so does one beside a draft
in the checkout, which is approved instead of it as "Stacked approval" says.

#### Scenario: Approving a halted waiting change again
- **WHEN** a test builds the repository of "Cut onto an archived dependency" up to the stacked approval of `002-b`, runs `approve` with `2`, then writes the stacked copy's `.run/regressed/change.md`, creates a branch `osq/002-b-old`, and runs `approve` with `2` again
- **THEN** the first run fails with rust-core "Change not found"'s text and changes nothing; the second approves, the stacked copy holds the same `.run/approved` and no `.run/regressed/`, and the checkout holds no `openspec/changes/002-b/`

#### Scenario: Approving a draft beside a halted waiting change
- **WHEN** a test halts the stacked copy of `002-b` by writing `.run/regressed/change.md`, puts a draft of `002-b` with one more line in its `proposal.md` in the checkout, and runs `approve` with `2`
- **THEN** it approves the draft: the stacked copy's `proposal.md` has the line, and it holds no `.run/regressed/`

#### Scenario: Approving after a failed cut
- **WHEN** a test halts the cut of `002-b` with `prepare = "exit 3"`, as "Cut fails and resumes" does, and runs `approve` with `2`
- **THEN** it fails with `002-b halted while its worktree was being made; run osq retry 002 change`, the stacked copy keeps its halt with the reason `stack_cut_failed`, and the checkout holds no `openspec/changes/002-b/`
