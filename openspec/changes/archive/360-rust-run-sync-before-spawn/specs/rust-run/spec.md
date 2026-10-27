## ADDED Requirements

### Requirement: Run sync
For a change in an osq worktree, `run` SHALL, after "Run approval check"
and before "Pre-spawn verify", take the default branch into the change's
branch with rust-sync `sync_change`, as watcher-and-harness "Watcher sync"
does before a spawn, when no task of the change has a `.run/done/<n>`
marker or the task's attempt, as "Run attempts" reads it, is above 1. The
request names the worktree's root, the change's folder, `SyncKind::Active`,
the default branch rust-vcs `default_branch` gives with the config's
`vcs.defaultBranch`, or `main`, as its fallback, the config's `vcs`,
`timeouts` and `limits`, and `SyncOptions` with `records: false`,
`verify: true` and `tasks: None`. It SHALL not sync while any folder
rust-storage `read_land_facts` lists in `stacked_on` is missing from the
default branch under `openspec/changes/archive/`, since a stacked
dependent's branch holds its dependency's archive until the dependency
lands. A `SyncStop` SHALL halt the change as "Worktree halt" says, with
the regression reason named like the stop's reason and the stop's message
as the detail, and the task does not start. `run` SHALL read the task file
after the sync.

#### Scenario: Sync before the first task
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits `src/other.txt` holding `main\n` on `main` in the checkout, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 1 of 001-a done\n`, the worktree holds `src/other.txt`, and the subjects of `osq/001-a` after the approval commit are, in order, `osq: 001 sync main` and `osq: 001 task 1 verified`

#### Scenario: Sync by attempt
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits in the worktree the change's `tasks/2.md`, a copy of `tasks/1.md` with `verify_starts: any`, the change's new seal in `.run/approved`, `src/a.txt` holding `a\n` and `.run/done/1`, writes the row's `.run/events/2.jsonl`, commits `src/other.txt` holding `main\n` on `main`, and runs `run` with `1` and `2` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 2 of 001-a done\n`, and the row says whether the worktree holds `src/other.txt` and the branch has an `osq: 001 sync main` commit before `osq: 001 task 2 verified`:

| Events of task 2 | Synced |
|---|---|
| none | no |
| a `retry` event for attempt 2, as rust-storage "Retry context" writes it | yes |

#### Scenario: Sync stop halts the run
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits `src/keep.txt` holding `branch\n` in the worktree and `src/keep.txt` holding `main\n` on `main` in the checkout, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives a `Failed` error for the command `run` with the message `spec 001 halted (sync_conflict)`, the worktree's `openspec/changes/001-a/.run/regressed/change.md` starts with `---\nreason: sync_conflict\n---\n` and holds `src/keep.txt`, the last line of its `.run/events/change.jsonl` is a `regressed` event whose `task` is `change` and whose `reason` is `sync_conflict`, no `.run/events/1.jsonl` line is a `started` event, and the tip of `osq/001-a` is the worktree's `src/keep.txt` commit

#### Scenario: Stacked dependent waits for its dependency
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits in the worktree the change's `.run/stacked-on` holding `000-base sha256:0\n`, commits `src/other.txt` holding `main\n` on `main` with the row's other files, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 1 of 001-a done\n`, and the row says whether the worktree holds `src/other.txt` and the branch has an `osq: 001 sync main` commit:

| `main` also holds | Synced |
|---|---|
| nothing else | no |
| `openspec/changes/archive/000-base/proposal.md` | yes |

## MODIFIED Requirements

### Requirement: Worktree halt
A halt of a change in an osq worktree SHALL be recorded as TypeScript's
`haltWorktreeChange` records it: `.run/regressed/change.md` of the change
holding `---\nreason: <reason>\n---\n<detail>\n`, then one `regressed`
event appended to `.run/events/change.jsonl` with the `task` `change`,
the `reason` and the `output` `<detail>`, where `<detail>` is the tail
TypeScript's `tailVerifyOutput` keeps of the halt's detail with the
config's `limits.markerOutputLines` and `limits.markerLineChars`. The
reasons are rust-core's `worktree_off_branch`, `worktree_dirty` and
`commit_failed`, and, from "Run sync", `sync_conflict`,
`requirement_changed`, `sync_verify_red` and `sync_failed`. `run` then
fails with `spec <id> halted (<reason>)`, `<id>` being the folder's
leading digits, unless the requirement that halts gives another text.

#### Scenario: Failed commits halt the change
- **WHEN** a test runs the "Verified task commit fails" and "Dead task commit fails" cases
- **THEN** each also leaves the worktree's `openspec/changes/001-a/.run/regressed/change.md` starting with `---\nreason: commit_failed\n---\n` and holding `refused by hook`, and the last line of its `.run/events/change.jsonl` parses with core's `parse_event_line` as a `regressed` event whose `task` is `change`, whose `reason` is `commit_failed` and whose `output` holds `refused by hook`

### Requirement: Worktree run
After it loads the config, `run` SHALL find the change as "Run refusals"
says when git is off, and with git on SHALL instead match the id, as
rust-approve "Approve lookup" matches it, against the active changes of
rust-storage `list_tree_changes` of rust-storage `change_trees` of the
root, with one candidate per entry of rust-vcs `worktree_list` of a
`GitVcs` at the root with the config's `timeouts`, and no stacked folders,
in that order. A git error fails with its display. Git is on when
`vcs.enabled` is true and rust-vcs `GitVcs::root`, run in the root, gives
a folder that is the root itself once both are canonicalized. The change
sits in the tree whose root its path starts with, and that tree's root is
the root every other run requirement names: the git check, the executor's
folder, the prompt, the scope audit's status, the verify runs and the
paths they write use it. With git off, and for a change in the root, `run`
behaves as the other run requirements say and makes no commit.

The scratch repository the run tests build for a worktree run SHALL carry
its own git identity in its local config, so `run`'s commits get a
committer on a machine with no global or system git config. Its default
branch SHALL be `main`, and `main` SHALL never hold the change: the
worktree's branch is cut from `main`'s tip and the change is committed
only there, so "Run sync" merges nothing unless a test moves `main`.

#### Scenario: Worktree run finds its tree
- **WHEN** a test builds a scratch git repository from the run fixture whose `osq.toml` turns git on with the author `Osq Bot <bot@example.com>`, adds the worktree `<scratch>/trees/001-a` on a new branch `osq/001-a` holding the change, approved there with its seal and committed, removes the change from the checkout, runs the fake pi in the `done` mode, and runs `run` with `1` and `1`
- **THEN** it gives the output `Task 1 of 001-a done\n`, the worktree holds `src/a.txt` and `openspec/changes/001-a/.run/done/1`, and the checkout holds neither

#### Scenario: Worktree test repository identity
- **WHEN** a test builds the scratch repository "Worktree run finds its tree" builds
- **THEN** `git config --local` run in the checkout and in the worktree gives `Osq Test` for `user.name` and `osq@example.com` for `user.email`
