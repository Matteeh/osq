# Spec Delta: rust-retry

## MODIFIED Requirements

### Requirement: Active worktree retry
With `vcs.enabled` and a rust-vcs `GitVcs` root, `retry` SHALL look for
the active change among the active entries of rust-storage
`list_tree_changes`, over `change_trees` built from the root's
`worktree_list` worktrees and its stacked folders, the folders directly under
rust-vcs `stacked_root` for the config's `vcs`, the git root and the process's
`HOME`; without `HOME`, or when that folder cannot be read, there are none. So a
change that waits for another one is found too. A failing worktree listing SHALL
fail `retry` with the `VcsError`'s display. With vcs off, it SHALL look among the active
entries of `list_changes` for the root. Refusals 3 to 7, rust-retry
"Retry record" and rust-retry "Scope recertification" SHALL then apply to
the folder that entry names, in its own tree. A retry of an active change
SHALL commit nothing.

#### Scenario: Active worktree retry equals TypeScript's
- **WHEN** a test builds the row's scratch repository as `crates/features/retry/tests/fixtures/active-golden/print-active-goldens.mjs.txt` describes, from the change folders in `crates/features/retry/tests/fixtures/active-project/`, with `osq.toml` naming git on or off as the row says, and runs `retry` with the row's arguments at `<scratch>/repo`
- **THEN** the result, the worktree change folder's `.run/` tree, the tip subject of `osq/<folder>` and the worktree's `git status --porcelain --untracked-files=all` equal the row's golden in `crates/features/retry/tests/fixtures/active-golden/`, a copy of `openspec/changes/324-rust-retry-active-worktree/golden/`, written as that script writes them, except that a golden's `Failed` message line in TypeScript's not-found form `Spec "<id>" not found in <root>/openspec/changes` stands for rust-core "Change not found"'s text for `<id>` with `slug` false:

| Arguments | Git | Edit | Golden |
|---|---|---|---|
| `1`, `1` | on | none | `dead-001.txt` |
| `2`, `change` | on | none | `change-002.txt` |
| `3`, `1` | on | none | `recert-003.txt` |
| `4`, `1` | on | plan edits | `plan-edits-004.txt` |
| `4`, `1` | on | tasks ticked and a `.run` file | `tasks-only-004.txt` |
| `1`, `1` | on | a draft `001-dead` in the checkout | `draft-001.txt` |
| `1`, `1` | off | none | `git-off-001.txt` |

#### Scenario: A waiting change that halted
- **WHEN** a test puts the change folder `002-change` of `active-project` in the stacked approvals of a scratch repository whose `osq.toml` turns git on and names a scratch `worktreeRoot`, with no branch `osq/002-change`, and runs `retry` with `2`, `change`
- **THEN** the text is that of `change-002.txt`, the stacked copy's `.run/regressed/change.md` is now `change.1.md`, its `.run/events/change.jsonl` has the retry's event, and every other file keeps its bytes

#### Scenario: A waiting change whose plan was edited
- **WHEN** a test does the same after adding a line to the stacked copy's `proposal.md`
- **THEN** it fails with ``Change 002 no longer matches its approved hash. Run `osq approve 002` before retrying.``, and every file keeps its bytes

### Requirement: Plan edits refusal
After it finds an active change in a tree that names a folder, and before
refusal 3, `retry` SHALL refuse a change whose worktree holds plan edits
its last commit lacks, as TypeScript's `assertPlanCommitted` does, writing
nothing. It SHALL read rust-vcs `status` with a `GitVcs` at the tree's
root and the config's `timeouts`, failing with the `VcsError`'s display
when that fails. A plan edit is an entry's `path` or `from` that lies under
the change folder, relative to the tree's root with `/`, other than the
folder's `tasks.md` and anything under its `.run/`. The edits, relative to
the change folder, sorted by bytes and without repeats, give the refusal
`Change <id> has plan edits not committed in its worktree: <edits joined by ", ">. Run osq approve <id> to approve them.`
A change in the root's own tree, or in a stacked folder, which is no git
worktree, is never refused this way.

#### Scenario: Plan edits refused
- **WHEN** a test builds the git-on repository of "Active worktree retry equals TypeScript's", then in `004-plan-edits`'s worktree renames `tasks/1.md` to `tasks/2.md` with `git mv` and writes `.run/extra.txt`, and runs `retry` with `4`, `1`
- **THEN** it gives a `Failed` error for the command `retry` with the message `Change 004 has plan edits not committed in its worktree: tasks/1.md, tasks/2.md. Run osq approve 004 to approve them.`, and the worktree's change folder is unchanged apart from those two edits
