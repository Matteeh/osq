## ADDED Requirements

### Requirement: Archive sync
For a change in an osq worktree, `archive` SHALL, after "Archive gates" and
the stopped-archive refusal and before "Archive merge", take the default
branch into the change's branch with rust-sync `sync_change`, as
watcher-and-harness "Watcher sync" does before it archives. The request
names the tree's root, the change's folder, `SyncKind::Active`, the default
branch rust-vcs `default_branch` gives with the config's
`vcs.defaultBranch`, or `main`, as its fallback, the config's `vcs`,
`timeouts` and `limits`, and `SyncOptions` with `records: false`,
`verify: true` and `tasks: None`. It SHALL not sync while any folder
rust-storage `read_land_facts` lists in `stacked_on` is missing from the
default branch under `openspec/changes/archive/`.

After a sync that merged, `archive` SHALL read the change again with
rust-storage `read_change` and pass "Archive gates" again before it merges.
A `SyncStop` SHALL leave the change unarchived, write in the change folder
the record "Worktree archive" writes for a failed commit, with the
regression reason named like the stop's reason in place of
`commit_failed` and the stop's message, cut the same way, as the detail,
and fail with the stop's message. A change in the project root SHALL not
sync.

#### Scenario: Archive after the default branch moved
- **WHEN** a test builds a scratch repository whose `main` holds the fixture's living specs, `osq.toml` turning git on, and `verify.cjs` holding `process.exit(0)`, adds the worktree `<scratch>/trees/007-sample` on `osq/007-sample` holding the fixture's change with `.run/base` holding `main`'s commit, committed, then commits the row's change on the row's branch, and runs `archive` with the argument `007` on `<scratch>/repo`
- **THEN** the result and the tree are the row's:

| Commit | Result | Tree |
|---|---|---|
| `other.txt` on `main` | `Output` `openspec/changes/archive/007-sample on osq/007-sample` | the branch's subjects after the approval commit are `osq: 007 sync main` and `osq: 007 archived`, and the worktree holds `other.txt` |
| `notes.txt` holding `branch\n` on `osq/007-sample` and `notes.txt` holding `main\n` on `main` | `Failed` error whose display starts with `archive failed: 007-sample: notes.txt conflict with main` | `openspec/changes/007-sample/.run/regressed/change.md` starts with `---\nreason: sync_conflict\n---\n` and holds `notes.txt` |
| `openspec/specs/alpha/spec.md` with "Alpha one" rewritten on `main` | `Failed` error whose display starts with `archive failed: 007-sample: main changed requirements this change rewrites` | `openspec/changes/007-sample/.run/regressed/change.md` starts with `---\nreason: requirement_changed\n---\n` |

In each `Failed` row, the last line of the change's `.run/events/change.jsonl` is a `regressed` event whose `task` is `change` and whose `reason` is the marker's, no `openspec/changes/archive/007-sample` exists in the worktree, the living specs are the branch's, and the tip of `osq/007-sample` is the commit before `archive` ran.

#### Scenario: Stacked change archives without a sync
- **WHEN** a test builds the repository "Archive after the default branch moved" builds, with the change's `.run/stacked-on` holding `000-base sha256:0\n` committed on `osq/007-sample`, commits `other.txt` on `main`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample on osq/007-sample`, the branch has no `osq: 007 sync main` commit, and the worktree holds no `other.txt`
