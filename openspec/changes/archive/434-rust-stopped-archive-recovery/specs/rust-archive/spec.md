## MODIFIED Requirements

### Requirement: Archive record
Before the living spec writes, `archive` SHALL write the change's
`.run/archive-specs.json` as `applyArchiveSpecs` does: a JSON object mapping
`openspec/specs/<folder>/spec.md` and `.../osq.yml`, for each folder under
the change's `specs/`, to the file's text, or `null` when it cannot be read.
It SHALL remove the record before the move. A record that is already there
is a stopped archive's, which "Archive recovery" puts back first.

#### Scenario: Record left by a stopped archive
- **WHEN** a test writes `{}` to `.run/archive-specs.json` in the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, and the archived folder holds no `.run/archive-specs.json`

### Requirement: Archive sync
For a change in an osq worktree, `archive` SHALL, after "Archive gates" and
"Archive recovery" and before "Archive merge", take the default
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

## ADDED Requirements

### Requirement: Archive lock
The `archive` command SHALL hold the change's lock from before "Archive
gates" until it ends, as ADR 031 section 3 says: rust-loop
`take_change_lock` on the change folder with `LockHolder::now` of
`HolderKind::Command` and `WhenBusy::for_command` of the config's `timeouts`.
A `ChangeLockError` SHALL fail with its display and write nothing. When the
change folder is no longer a directory once the lock is held, `archive` SHALL
fail with `<folder> was moved while archive waited for its lock; run osq show
<folder> to see where it is` and write nothing.

`react` SHALL not take the lock, since delivery already holds it for the
change (rust-loop "Delivery lock").

Where a scenario of this capability compares files byte for byte, the
change's `.run/delivery.lock` and `.run/.gitignore`, which the lock writes and
git never holds, are left out.

#### Scenario: Archive of a busy change
- **WHEN** a test holds the lock of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, which a stopped archive left as "Stopped archive runs again" says, with the holder `task`, pid 4242, since 1000, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: 007-sample is busy: a task (pid 4242) has held its lock for `, and every file of the copy is as it was, byte for byte

#### Scenario: Change moved while archive waited
- **WHEN** a test holds the lock of `007-sample` in a fresh scratch copy of `tests/fixtures/project` with a `command` holder, runs `archive` with the argument `007`, and from another thread moves the folder to `openspec/changes/archive/007-sample` after 300 milliseconds and then drops the lock
- **THEN** it gives a `Failed` error displayed `archive failed: 007-sample was moved while archive waited for its lock; run osq show 007-sample to see where it is` after 300 milliseconds or more, and `openspec/changes/007-sample` does not exist

### Requirement: Archive recovery
When `.run/archive-specs.json` is a file once "Archive gates" pass, an earlier
archive of the change was stopped halfway, since whoever archives holds the
change's lock. `archive`, from the command and from `react` alike, SHALL then
undo it before "Archive sync" and go on as for any other change: write each
recorded text to its path, creating its folder, remove each path recorded as
`null` and then its folder when empty, and remove the record.

When the record cannot be read as "Archive record" writes it, or a recorded
text cannot be written, `archive` SHALL keep the record and fail with
`<folder> holds .run/archive-specs.json from a stopped archive, and it could
not be put back: <error>`.

An archive that succeeds SHALL leave no `.run/archive-tried` in the archived
folder, from the command as from `react`.

#### Scenario: Stopped archive runs again
- **WHEN** a test leaves `007-sample` in a fresh scratch copy of `tests/fixtures/project` as an archive killed during its verifies leaves it, with `.run/archive-specs.json` holding the living files' texts and `null` for each missing one, and `openspec/specs` as a whole archive writes it, so with no `beta` folder, and archives it as the row says
- **THEN** it succeeds, and the copy holds the same paths as a second fresh copy on which `archive` ran once with the argument `007`, with the same bytes in every file outside `.run/logs/` and `.run/events/`:

| Archived by |
|---|
| `archive` with the argument `007` |
| `react` for a `done` event whose `task` is `2` |

#### Scenario: Stopped archive fails its verify
- **WHEN** a test leaves `007-sample` stopped as "Stopped archive runs again" says, writes `process.exit(1);` and a newline to `verify.cjs`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: 007-sample: verify of task 1 failed`, every file and folder under `openspec/specs` is the fixture's, byte for byte, and the change folder holds no `.run/archive-specs.json`

#### Scenario: Record that cannot be put back
- **WHEN** a test writes the row's text to `.run/archive-specs.json` in the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: 007-sample holds .run/archive-specs.json from a stopped archive, and it could not be put back: `, the record still holds the row's text, and every other file of the copy is the fixture's, byte for byte:

| Record |
|---|
| `not json` |
| `{"openspec/specs/alpha":"x"}`, whose path is a folder |

#### Scenario: Stopped archive in a worktree
- **WHEN** a test builds the repository of "Archive after the default branch moved", commits on `main` a new line in `openspec/specs/epsilon/spec.md`, writes `half written` to the same file in the worktree and the file's text before that to the change's `.run/archive-specs.json`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample on osq/007-sample`, the worktree's `openspec/specs/epsilon/spec.md` is `main`'s, and `git status --porcelain` in the worktree prints nothing

#### Scenario: Command archive forgets a failed try
- **WHEN** `archive` runs with the argument `007` on a fresh scratch copy of `tests/fixtures/project` whose `007-sample/.run/archive-tried` holds `earlier` and a newline
- **THEN** `openspec/changes/archive/007-sample` exists and holds no `.run/archive-tried`
