# rust-sync Specification

## Purpose
The sync kernel takes the default branch into a change's branch for every Rust caller: land and sync now, approve and the loop's run and archive gates later. It returns a typed outcome, with the conflicted paths when a merge stops, so each caller decides in its own command what a stop means.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/sync/** -->
The rust-sync capability SHALL own the `osq-kernel-sync` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Sync crate ownership
- **WHEN** file ownership is resolved for the sync kernel
- **THEN** system maps `crates/kernel/sync/**` to rust-sync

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

### Requirement: Sync options
`SyncOptions` SHALL hold `records: bool`, `verify: bool` and
`tasks: Option<Vec<String>>`, chosen by the caller:

- `records`: when true, a stop rust-land "Land stop record" names SHALL
  be recorded on the change's branch as that requirement says, and a
  failure to record SHALL add its lines to `message` as it says. When
  false, no stop is recorded.
- `verify`: when false, the sync SHALL run neither rust-land "Land sync
  verify" for an archived change nor "Active sync verify" and "Active
  sync recertification" for an active one, and so writes no verify log,
  `verify_ran` event or recertification. Every other step runs.
- `tasks`: for an active change, `None` SHALL verify the tasks rust-land
  "Active sync" picks. `Some(ids)` SHALL keep only the picked tasks
  whose id is in `ids`, in the picked order. An archived change ignores
  it.

`osq land` SHALL call `sync_change` with `records: true`, `verify: true`
and `tasks: None`, and `osq sync` with `records: false`, `verify: true`
and `tasks: None`, so both behave as before.

#### Scenario: Options chosen by the caller
- **WHEN** a test runs `sync_change` on each row's sync repository of "Sync outcomes", after `main` gained the row's commit, with the row's kind and options
- **THEN** the result and the files are the row's:

| Kind and folder | `main` after the branch | Options | Result | Files |
|---|---|---|---|---|
| `Archived`, proposal `verify` is `false` | a commit adding `other.txt` | `records: false, verify: true, tasks: None` | `Err` with reason `SyncStopReason::SyncVerifyRed` | the worktree's HEAD is the branch's commit |
| `Archived`, proposal `verify` is `false` | a commit adding `other.txt` | `records: false, verify: false, tasks: None` | `Ok(SyncOutcome::Synced { commit })` | the archived folder has no `.run/logs` folder and its `.run/events/change.jsonl` has no `verify_ran` event |
| `Archived` | a commit writing `src/one.txt` with `main\n` | `records: true, verify: true, tasks: None` | `Err` with reason `SyncStopReason::SyncConflict` and `conflicts: ["src/one.txt"]` | the worktree's HEAD is a new commit with the message `osq: 001 land stopped` holding `.run/regressed/change.md` |
| `Active`, done tasks 1 with verify `false` and 2 with verify `true` | a commit adding `other.txt` | `records: false, verify: true, tasks: None` | `Err` with reason `SyncStopReason::SyncVerifyRed` | the worktree's HEAD is the branch's commit |
| `Active`, done tasks 1 with verify `false` and 2 with verify `true` | a commit adding `other.txt` | `records: false, verify: true, tasks: Some(["2"])` | `Ok(SyncOutcome::Synced { commit })` | task 1 has no new `verify_ran` event |

### Requirement: Sync stopped event
`append_sync_stopped(change: &Path, stop: &SyncStop, default_branch: &str)`
in `osq-kernel-sync` SHALL append to `<change>/.run/events/change.jsonl`
the `sync_stopped` event rust-land "Active sync" gives, with `reason` and
`message` from `stop` and `defaultBranch` from `default_branch`, creating
its folder, and SHALL neither stage nor commit it. `osq sync` SHALL call
it for every failed active sync.

#### Scenario: Stopped event appended
- **WHEN** a test calls `append_sync_stopped` with a scratch folder holding no `.run` folder, a `SyncStop` with reason `SyncStopReason::SyncConflict`, message `m` and conflicts `["a"]`, and the default branch `main`
- **THEN** `<folder>/.run/events/change.jsonl` holds one line, an event of type `sync_stopped` whose `data` is `{"reason":"sync_conflict","message":"m","defaultBranch":"main"}` and whose `timestamp` is UTC in the form `YYYY-MM-DDTHH:MM:SS.mmmZ`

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

### Requirement: Sync progress line
`sync_change_reporting(request, paths, report)` SHALL sync exactly as
`sync_change_taking_default(request, paths)` does, and SHALL call
`report(&str)` once with TypeScript's progress line when a sync goes past
its checks, before it merges: after the default branch is found not to be
an ancestor of the worktree's HEAD, after the requirements check, and after
the tasks to re-verify are picked. A sync that is already up to date, or
that stops at its checks, SHALL not report. `sync_change` and
`sync_change_taking_default` SHALL report nothing.

The line SHALL be `<default branch> has <n> new <commit|commits>; merging
into osq/<folder><suffix>`, with `commit` when `<n>` is 1, where `<n>` is
the number of commits the default branch has that the worktree's HEAD
lacks. `<suffix>` SHALL be empty when the request's `options.verify` is
false; else, for an archived change, ` and running verify: <verify>` when
its proposal's verify is not empty, else empty; else, for an active change,
` and re-running verify for tasks <ids>` with the picked task ids joined by
`, ` when there are any, else empty.

#### Scenario: Progress lines
- **WHEN** a test runs `sync_change_reporting` with a recording `report` on a scratch repository whose change has one task with a `done` marker and the verify `node verify.cjs`, and whose default branch `main` gained the row's commits
- **THEN** `report` was called with exactly the row's lines:

| Change | Commits on `main` | Verify | Lines |
|---|---|---|---|
| archived `001-orders` | 1 | on | `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs` |
| archived `001-orders` | 2 | on | `main has 2 new commits; merging into osq/001-orders and running verify: node verify.cjs` |
| archived `001-orders` | 1 | off | `main has 1 new commit; merging into osq/001-orders` |
| active `001-orders` | 1 | on | `main has 1 new commit; merging into osq/001-orders and re-running verify for tasks 1` |
| archived `001-orders` | 0, already merged | on | none |

#### Scenario: Reported before a stop
- **WHEN** a test runs `sync_change_reporting` with a recording `report` on a scratch repository whose archived change `001-orders` and default branch `main` both changed `src/one.txt`, which the change's one task owns
- **THEN** it returns a `sync_conflict` stop, and `report` was called once, with `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs`

### Requirement: Sync bridge
Wherever `sync_change` merges the default branch, in the steps of rust-land
"Land sync" and "Active sync", it SHALL merge the commit
`sync_bridge(vcs: &GitVcs, default_branch: &str, head: &str, folder: &str, author: &str) -> Result<String, VcsError>`
gives in its place, as version-control "Sync takes landed branch tips" says
and TypeScript's `syncBridge` does. `head` is the worktree's HEAD and
`author` the settings' `author`. The sync commit's message and every other
step stay as they are.

`sync_bridge` SHALL read rust-vcs `trailer_values(head, default_branch, "Osq-Head")`
and keep each tip, once, in that order, whose `merge_base` with `head`
exists and is not an ancestor of `default_branch`, as `is_ancestor` reads
it. With no tip kept it SHALL give `default_branch` itself. Otherwise it
SHALL give the commit `commit_tree(default_branch, default_branch, message,
author, <kept tips>)` writes, whose message is `osq: <id> bridge <default
branch>`, a blank line and `Osq-Change: <folder>`, `<id>` being the
folder's text before its first `-`, or the whole name without one. No ref
SHALL name the bridge: it is reached only as a parent of the sync commit,
and a sync that stops leaves it unreferenced.

#### Scenario: Stacked sync merges a bridge
- **WHEN** a test runs `sync_change` with `SyncKind::Archived` on a sync repository whose `osq/001-a` was cut from `main` and changed `src/one.txt`, whose `osq/002-b` was cut from `osq/001-a`'s tip and changed the same line again, after `main` gained a single-parent squash commit of `001-a`'s change whose message ends with `Osq-Head: <001-a's tip>`, in `osq/002-b`'s worktree
- **THEN** it gives `Ok(SyncOutcome::Synced { commit })`, `commit`'s second parent is a commit whose subject is `osq: 002 bridge main`, whose tree equals `main`'s tip tree and whose parents are `main`'s tip and `001-a`'s tip, the merge did not conflict, and no ref other than `osq/002-b` reaches the bridge

#### Scenario: Unrelated change merges the default branch
- **WHEN** a test runs `sync_change` as in "Stacked sync merges a bridge", except that `osq/002-b` was cut from `main` before `001-a` landed and changed another file
- **THEN** `commit`'s second parent is `main`'s tip

#### Scenario: Landed tip missing from the repository
- **WHEN** `sync_bridge` runs for `002-b` on a repository whose `main` tip's message ends with `Osq-Head: ` and forty `0`s, a commit the repository does not have
- **THEN** it gives `main`

### Requirement: Trial merge with landed bases
`TrialMerge::new(root: &Path, timeouts: &Timeouts) -> TrialMerge` in
`osq-kernel-sync` SHALL hold a `GitVcs` at `root` with those timeouts, and
`TrialMerge::conflicts(&self, ours: &str, theirs: &str, folder: &str) ->
Result<Vec<String>, VcsError>` SHALL give the paths a merge of `theirs` into
`ours` would leave conflicted, as the sync would meet them. A land is one new
commit, so git does not know that the default branch holds a landed change's
commits, and a plain merge sees that change's lines on both sides.

`conflicts` SHALL give rust-vcs `trial_merge(<into>, <from>)`, where `<into>`
is `sync_bridge(vcs, ours, theirs, folder, author)` and `<from>` is
`sync_bridge(vcs, theirs, ours, folder, author)`. So with the default branch
as `theirs`, `<from>` holds what "Sync bridge" merges, and between two
changes either side that holds a landed change is joined to the landed tip
the other was built on.

It SHALL move no ref and write no index or worktree. A bridge is an
unreferenced commit, and the loop asks for it on every pass, so the
`GitVcs` SHALL carry, through `with_env`:

- `GIT_COMMITTER_NAME` `osq` and `GIT_COMMITTER_EMAIL`
  `osq@noreply.invalid`, with `author` the same, so it needs no identity;
- `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` `2000-01-01T00:00:00Z`, so the
  same tips always give the same commit and passes add no object;
- `GIT_CONFIG_COUNT` `1`, `GIT_CONFIG_KEY_0` `commit.gpgSign` and
  `GIT_CONFIG_VALUE_0` `false`, so a trial never signs or asks for a
  passphrase.

"Sync bridge" itself does not change.

#### Scenario: Trial merge after a land
- **WHEN** a test builds a sync repository whose `main` holds `src/one.txt` and `src/two.txt`, each `base\n`, whose `osq/001-a`, cut from `main`, commits `src/one.txt` with `a\n`, and whose `osq/002-b`, cut from `osq/001-a`'s tip, commits `src/one.txt` with `b\n`, then commits on `main` `src/one.txt` with `a\n` under a message ending `Osq-Head: <osq/001-a's tip>`, makes the row's addition, and runs `conflicts` with the row's branches and the folder `002-b`
- **THEN** it gives the row's paths, HEAD, the index bytes, `git status` and every branch tip are as before, and a second call gives the same paths and leaves the object count of `git count-objects` as the first call left it:

| Addition | `ours` | `theirs` | Paths |
|---|---|---|---|
| nothing | `osq/002-b` | `main` | none |
| `main` commits `src/one.txt` with `main\n` | `osq/002-b` | `main` | `src/one.txt` |
| `osq/003-c`, cut from `main`, commits `src/three.txt` | `osq/003-c` | `osq/002-b` | none |
| `osq/003-c`, cut from `main`, commits `src/three.txt` | `osq/002-b` | `osq/003-c` | none |
| `osq/003-c`, cut from `main`, commits `src/one.txt` with `c\n` | `osq/003-c` | `osq/002-b` | `src/one.txt` |

#### Scenario: Trial merge after two lands
- **WHEN** a test builds the repository of "Trial merge after a land" with its first row, where before the land `osq/000-z`, cut from `main`'s first commit, commits `src/two.txt` with `z\n`, `osq/002-b` merges it with a merge commit and then commits `src/two.txt` with `b\n`, and `main` commits `src/two.txt` with `z\n` under a message ending `Osq-Head: <osq/000-z's tip>`, and runs `conflicts("osq/002-b", "main", "002-b")`
- **THEN** it gives no path

#### Scenario: Trial bridge needs no identity and no signature
- **WHEN** a test sets, in the own config of the repository of "Trial merge after a land" with its first row, `user.name` to empty text, `commit.gpgSign` to `true` and `gpg.program` to `osq-missing-gpg`, and runs `conflicts("osq/002-b", "main", "002-b")`
- **THEN** it gives no path, and the one commit in `git cat-file --batch-all-objects --batch-check` whose subject is `osq: 002 bridge main` has the author and committer `osq <osq@noreply.invalid>`, both with the date `2000-01-01T00:00:00Z`, and no signature
