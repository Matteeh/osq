## MODIFIED Requirements

### Requirement: Default-branch resolution
`sync_change_taking_default(request: &SyncRequest<'_>, paths: &[String]) -> Result<SyncOutcome, SyncStop>`
in `osq-kernel-sync` SHALL sync as "Sync change" says `sync_change` does,
except where the merge conflicts: before the sync decides whether the
conflicts stop it, it SHALL resolve each conflicted path that `paths`
lists to the default branch's version, writing the file in the worktree
with the text rust-vcs `show` gives for `request.default_branch` and that
path, or removing it when the default branch has none, and staging it with
`stage`. A resolved path SHALL no longer count as conflicted: the conflict
stop, its message and its `conflicts`, and every step after the merge see
only the other conflicted paths, in the merge's order. A listed path that
does not conflict SHALL be left as the merge left it. `sync_change` SHALL
behave as `sync_change_taking_default` with no paths. A stop SHALL undo
the resolution with the rest of the merge.

#### Scenario: Conflicts resolved to the default branch
- **WHEN** a test runs `sync_change_taking_default` with `SyncKind::Archived`, `SyncOptions { records: false, verify: true, tasks: None }` and the row's paths on the sync repository of "Sync outcomes", where `main`, after the branch, gains one commit as the row says, and where, before the branch is cut, `main` gains a commit adding `src/two.txt` with `one\n`, and the branch's commit also writes `src/two.txt` with `two\n` beside `src/one.txt` with `two\n`
- **THEN** the result is the row's and the worktree's HEAD is the row's, with no merge in progress:

| `main`'s commit | Paths | Result | Worktree HEAD |
|---|---|---|---|
| writes `src/one.txt` with `main\n` | `src/one.txt` | `Ok(SyncOutcome::Synced { commit })` | `commit`, a merge whose parents are the branch's commit and `main`'s tip, whose message is the sync message, and whose tree holds `src/one.txt` with `main\n` and `src/two.txt` with `two\n` |
| removes `src/one.txt` | `src/one.txt` | `Ok(SyncOutcome::Synced { commit })` | `commit`, a merge whose tree holds no `src/one.txt` |
| writes `src/one.txt` with `main\n` | `src/other.txt` | `Err(SyncStop { reason: SyncStopReason::SyncConflict, message: "001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them", conflicts: ["src/one.txt"] })` | the branch's commit |
| writes `src/one.txt` and `src/two.txt` with `main\n` | `src/one.txt` | `Err(SyncStop { reason: SyncStopReason::SyncConflict, message: "001-alpha-orders: src/two.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them", conflicts: ["src/two.txt"] })` | the branch's commit |
| writes `src/one.txt` and `src/two.txt` with `main\n` | `src/one.txt`, `src/two.txt` | `Ok(SyncOutcome::Synced { commit })` | `commit`, a merge whose tree holds `src/one.txt` and `src/two.txt`, each with `main\n` |

### Requirement: Sync change
`sync_change(request: &SyncRequest<'_>) -> Result<SyncOutcome, SyncStop>`
in `osq-kernel-sync` SHALL take the default branch into the branch checked
out in `request.worktree`, for the change folder `request.folder`.
`SyncRequest` holds `worktree: &Path`, `folder: &str`, `kind: SyncKind`,
`default_branch: &str`, `settings: &VcsConfig`, `timeouts: &Timeouts`,
`limits: &Limits` and `options: SyncOptions`. `SyncKind` is `Archived`,
for a folder under `openspec/changes/archive/`, or `Active`, for one
under `openspec/changes/`.

With `SyncKind::Archived` it SHALL run the steps rust-land "Land sync"
and "Land sync verify" give, and with `SyncKind::Active` the steps
rust-land "Active sync", "Active sync verify" and "Active sync
recertification" give, as `osq land` and `osq sync` ran them before
this kernel existed: the same git calls, files, events, commit and
messages, with the differences "Sync options" gives.

- When the default branch is an ancestor of the worktree's HEAD, it
  SHALL write nothing and return `Ok(SyncOutcome::AlreadySynced)`.
- When the sync commits, it SHALL return
  `Ok(SyncOutcome::Synced { commit })` with the sync commit's sha.
- Every stop and every other error SHALL undo the sync's own writes as
  those requirements say and return `Err(SyncStop { reason, message,
  conflicts })`. `reason` is the stop's `SyncStopReason`, or
  `sync_failed` for any other error, and `message` is the text the
  command fails with. For a `sync_conflict` stop, `conflicts` holds the
  paths the message names, in the merge's order; it is empty for every
  other stop.

The kernel SHALL depend only on `osq-core` and other kernel crates.

#### Scenario: Sync outcomes
- **WHEN** a test runs `sync_change` with `SyncKind::Archived` and `SyncOptions { records: false, verify: true, tasks: None }` on each row's sync repository: a `main` branch whose first commit holds `src/one.txt` with `one\n`, and the branch `osq/001-alpha-orders` checked out in a worktree, whose commit holds `src/one.txt` with `two\n` and the archived folder `openspec/changes/archive/001-alpha-orders` with a `proposal.md` whose frontmatter `verify` is `true`
- **THEN** the result is the row's, and the worktree's HEAD is the row's:

| `main` after the branch | Result | Worktree HEAD |
|---|---|---|
| no new commit | `Ok(SyncOutcome::AlreadySynced)` | the branch's commit |
| a commit adding `other.txt` with `other\n` | `Ok(SyncOutcome::Synced { commit })` | `commit`, a merge whose message is the sync message rust-land "Land sync" gives and whose tree holds `other.txt` |
| a commit writing `src/one.txt` with `main\n` | `Err(SyncStop { reason: SyncStopReason::SyncConflict, message: "001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them", conflicts: ["src/one.txt"] })` | the branch's commit, with no merge in progress |
