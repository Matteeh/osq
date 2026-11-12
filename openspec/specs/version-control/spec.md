# version-control Specification

## Purpose
Reads the project's git state through one port, so the watcher and doctor can
see what moved during a task without ever writing to git.

## Requirements

### Requirement: Code ownership
<!-- source: src/core/vcs/**, tests/vcs*.test.ts -->
The Version Control capability SHALL own the `Vcs` port, its git and no-git
implementations, their selection, the git state snapshot and its comparison,
the doctor git check's code, and their tests.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for the Vcs port, selection, snapshot, or doctor git check code
- **THEN** system maps `src/core/vcs/**` and `tests/vcs*.test.ts` to version-control

### Requirement: Vcs port
The `Vcs` port SHALL offer these reads: the repository root, HEAD's commit and
the branch it points to, a digest of the index, the stash list with the branch
each entry was made on, status, a git config value, the names of the active
commit hooks, the default branch, `show`, one file's contents at a ref, or
null when that ref has no such file, and `pathExists`, whether a file or
directory exists at a ref. Its writes are those of "Vcs write
operations". Status SHALL list untracked files one by one and leave ignored
files out, with paths relative to the project root. The default branch SHALL
be the branch `refs/remotes/origin/HEAD` names without its `origin/` prefix,
read locally without contacting the remote, else `vcs.defaultBranch`, else
`main`. `GitVcs` SHALL run the git binary with the project root as its working
directory, SHALL remove `GIT_DIR`, `GIT_INDEX_FILE` and `GIT_WORK_TREE` from
the child environment, SHALL set `GIT_OPTIONAL_LOCKS=0` in it, so that a read
such as status never writes the index or holds `index.lock` while another
osq process commits in the same tree, and SHALL bound every read by
`timeouts.gitSeconds`, 10 when unset. `pathExists` SHALL return false, not
fail, for a ref that does not exist. `NoVcs` SHALL return a null root, a null
commit and branch, an empty digest, null config values, a null file from
`show`, false from `pathExists`, empty lists, and `main` as the default
branch, and SHALL carry the reason git is off.

#### Scenario: Stash on a branch
- **WHEN** a file is stashed on branch `main` of a temporary repository
- **THEN** the stash list holds one entry whose branch is `main`

#### Scenario: Detached HEAD
- **WHEN** a temporary repository checks out a commit directly
- **THEN** head reports that commit and a null branch

#### Scenario: Untracked file in a new folder
- **WHEN** a temporary repository has an untracked file `a/b.txt` and an ignored file
- **THEN** status lists `a/b.txt` and not the ignored file

#### Scenario: GIT_DIR in the environment
- **WHEN** `GIT_DIR` names another repository while `GitVcs` reads a temporary repository
- **THEN** every read reports the temporary repository

#### Scenario: Active hooks
- **WHEN** a repository has an executable `pre-commit` hook and a `commit-msg.sample`
- **THEN** the hook names are `pre-commit` only

#### Scenario: Default branch from origin
- **WHEN** a temporary repository's `refs/remotes/origin/HEAD` points to `refs/remotes/origin/trunk` and `vcs.defaultBranch` is `develop`
- **THEN** the default branch is `trunk`

#### Scenario: Default branch without a remote
- **WHEN** a temporary repository has no remote
- **THEN** the default branch is `vcs.defaultBranch` when set, and `main` otherwise

#### Scenario: File at a branch
- **WHEN** branch `osq/001-a` holds `notes.txt` with `hello` and the checkout does not
- **THEN** `show('osq/001-a', 'notes.txt')` returns `hello`, and `show('osq/001-a', 'missing.txt')` returns null

#### Scenario: Path at a branch
- **WHEN** branch `osq/001-a` holds `dir/notes.txt` and the checkout does not
- **THEN** `pathExists('osq/001-a', 'dir')` and `pathExists('osq/001-a', 'dir/notes.txt')` are true, `pathExists('osq/001-a', 'other')` and `pathExists('main', 'dir')` are false, `pathExists('osq/none', 'dir')` is false, and `NoVcs` returns false

#### Scenario: Status leaves the index alone
- **WHEN** a temporary repository commits `a.txt`, then `a.txt`'s modification time moves one minute ahead with its content unchanged, and `GitVcs` reads status
- **THEN** status lists nothing and the bytes of the repository's index file are the same as before the read

### Requirement: Vcs selection
The system SHALL select `GitVcs` only when the git binary runs and the project
root, with symbolic links resolved, is the top level of a git repository.
Otherwise it SHALL select `NoVcs` with one of the reasons `git not found`,
`not a git repository`, or `not the repository root`, except that when
`vcs.enabled` is true and the project root is inside a repository but not its
top level, selection SHALL instead throw a `NestedRootError` with the message
`<root> is inside the git repository at <top> but is not its top level; run osq from <top> or set vcs.enabled to false`,
where `<root>` is the project root and `<top>` the repository's top level,
both with symbolic links resolved. The watcher and doctor SHALL select through
this one function, so every command that reads or writes git with
`vcs.enabled` on fails with that message before it writes anything.

#### Scenario: Folder below the root
- **WHEN** the project root is a folder inside a repository but not its top level
- **THEN** selection returns `NoVcs` with reason `not the repository root`

#### Scenario: Plain folder
- **WHEN** the project root is a temporary folder outside any repository
- **THEN** selection returns `NoVcs` with reason `not a git repository`

#### Scenario: Folder below the root with git on
- **WHEN** selection runs with a config whose `vcs` sets `enabled` true and `author` `osq <osq@example.com>`, on the folder `<outer>/sub` of a temporary repository `<outer>`
- **THEN** it rejects with a `NestedRootError` whose message is `<outer>/sub is inside the git repository at <outer> but is not its top level; run osq from <outer> or set vcs.enabled to false`, with `<outer>` written as its real path

#### Scenario: Commands below the root with git on
- **WHEN** the row's command runs through `runCli` with the folder `<outer>/sub` as its working directory, where `<outer>` is a temporary repository on the branch `main` whose one commit holds `sub/osq.config.ts` holding `export default { harness: 'mock', vcs: { enabled: true, author: 'osq <osq@example.com>' } };`, `sub/openspec/specs/`, `sub/openspec/changes/001-alpha/proposal.md` holding `---\ntitle: Alpha\nverify: node verify.cjs\n---\n## Goal\n\nAlpha.\n` and `sub/openspec/changes/001-alpha/tasks/1.md` holding `---\ntitle: T\nverify: node verify.cjs\nscope:\n  - a.txt\n---\n- [ ] a\n`
- **THEN** the exit code is 1, stderr holds the message of "Folder below the root with git on", and `<outer>`'s `git status --porcelain=v1 --untracked-files=all`, `git branch --list`, `git worktree list --porcelain` and its list of files outside `.git` are what they were before the command

| Command |
|---|
| `approve 1` |
| `reject 1 --reason x` |
| `land 1` |
| `retry 1 1` |
| `show 1` |
| `status` |
| `report` |
| `inbox` |
| `lint 1` |
| `doctor` |
| `plan --next` |

### Requirement: Vcs write operations
The `Vcs` port SHALL offer these writes. `createBranch` SHALL create a branch
at a base commit and fail when the branch exists. `renameBranch` SHALL rename
a branch, keeping every commit it holds, and fail, changing nothing, when the
new name exists. `worktreeAdd` SHALL add a
worktree for an existing branch. `worktreeRemove` SHALL remove a worktree and
fail, removing nothing, when it has changes outside ignored files.
`worktreePrune` SHALL drop git's records of worktrees whose directory no
longer exists, and never touch a directory.
`worktreeList` SHALL list every worktree with its path, branch, and HEAD.
`commit` SHALL stage exactly the given paths, commit only those paths with the
given message and author, leaving anything else staged as it was, or commit
the index as it stands when given no paths, run the
repository's hooks, and return the new commit. A commit that fails or exceeds
`timeouts.gitCommitSeconds` SHALL fail with git's combined output. `patch`
SHALL return a binary diff of every change, untracked files included, against
HEAD, or against the commit `base` when one is given, built through a
temporary index so the real index is unchanged.
`discard` SHALL restore the given paths to HEAD in the index and the working
tree, remove files under them that HEAD lacks, staged or untracked, and never
remove ignored ones. Under `GitVcs`, given no paths, it SHALL return without
running git. It
SHALL first assert that the tree is a linked worktree and that HEAD is on a
branch starting `osq/`, and fail without touching anything when either does
not hold. Under `NoVcs`, every write SHALL fail naming the reason git is off.

#### Scenario: Branch exists
- **WHEN** `createBranch` names a branch that already exists
- **THEN** it fails and the branch still points where it did

#### Scenario: Rename a branch
- **WHEN** `renameBranch('osq/001-a', 'osq/001-a-rejected-1')` runs in a temporary repository where only `osq/001-a` exists
- **THEN** `osq/001-a-rejected-1` points at the commit `osq/001-a` pointed at, and `listBranches('osq/001-a')` no longer lists `osq/001-a`

#### Scenario: Rename onto a taken name
- **WHEN** `renameBranch('osq/001-a', 'osq/001-b')` runs and `osq/001-b` exists
- **THEN** it fails, and both branches still point where they did

#### Scenario: Dirty worktree kept
- **WHEN** `worktreeRemove` targets a worktree with a modified tracked file
- **THEN** it fails and the worktree and the file remain

#### Scenario: Hook rejects a commit
- **WHEN** a `pre-commit` hook exits 1 with `blocked by hook`
- **THEN** `commit` fails with output containing `blocked by hook`, and HEAD is unchanged

#### Scenario: Patch with a new file
- **WHEN** a worktree has a modified tracked file and a new untracked file
- **THEN** `patch` returns a diff containing both, applying it to a clean copy reproduces them, and `indexDigest` is unchanged

#### Scenario: Patch against a base
- **WHEN** a repository has a commit after commit `B` changing `a.txt`, plus an uncommitted change to `b.txt` and an untracked `c.txt`
- **THEN** `patch(B)` returns a diff holding all three files, `patch()` returns one holding `b.txt` and `c.txt` but not `a.txt`, and `indexDigest` is unchanged

#### Scenario: Discard outside an osq worktree
- **WHEN** `discard` runs in a checkout, or in a linked worktree on branch `feature/x`
- **THEN** it fails and every file is unchanged

#### Scenario: Discard keeps ignored files
- **WHEN** `discard` runs in an osq worktree over a folder holding a modified file, an untracked file, and an ignored file
- **THEN** the modified file is restored, the untracked file is gone, and the ignored file remains

#### Scenario: Discard with no paths
- **WHEN** `discard` is given an empty list in an osq worktree holding an untracked file
- **THEN** it runs no git command and the untracked file remains

#### Scenario: Discard a staged new file
- **WHEN** `discard` runs over a new file that was staged with `git add` and a tracked file modified and staged
- **THEN** the new file is gone from the index and the tree, the tracked file matches HEAD in both, and `status` is empty

#### Scenario: Commit leaves other staged paths
- **WHEN** `a.txt` is staged and `commit` is given only `b.txt`
- **THEN** the new commit changes only `b.txt`, and `a.txt` is still staged

#### Scenario: Prune a deleted worktree
- **WHEN** a linked worktree's directory is deleted by hand and `worktreePrune` runs
- **THEN** `worktreeList` no longer lists it, and every other worktree remains

### Requirement: Operations osq never runs
The `Vcs` port SHALL have no operation that force-pushes, rebases, amends,
resets, rewrites history, deletes a branch or tag, stashes, cleans ignored
files, or removes a worktree by force. Its only push SHALL be `pushBranch`,
which "Vcs remote operations" defines. No git argument list in
`src/core/vcs/` SHALL contain `--force`, `--force-with-lease`, `--amend`,
`--hard`, `-D`, `-x`, `rebase`, `reset`, `filter-branch`, `--mirror`,
`--delete`, or `--no-verify`, and only `src/core/vcs/git-vcs-remote.ts` SHALL
hold a git argument list containing `push`.

#### Scenario: Forbidden argument
- **WHEN** a git argument list in `src/core/vcs/` contains `--force`
- **THEN** the structural test fails and names the file

#### Scenario: Push outside the remote module
- **WHEN** a git argument list in any file of `src/core/vcs/` other than `git-vcs-remote.ts` contains `push`
- **THEN** the structural test fails and names the file

### Requirement: Worktree location
A change's worktree SHALL live at `<vcs.worktreeRoot>/<repo>/<folder>`, where
`vcs.worktreeRoot` defaults to `~/.osq/worktrees`, a leading `~` expands to
the home directory, `<repo>` is the folder name of the repository root, and
`<folder>` is the change folder's name. Its branch SHALL be `osq/<folder>`.
A change's stacked approval SHALL live at
`<vcs.worktreeRoot>/<repo>/.stacked/<folder>`, with the same root, `<repo>`,
and `<folder>`.

#### Scenario: Default root
- **WHEN** the repository root is `/src/osq`, the home directory is `/home/u`, and `vcs.worktreeRoot` is unset
- **THEN** the worktree of `089-approve-into-worktree` is `/home/u/.osq/worktrees/osq/089-approve-into-worktree`

#### Scenario: Configured root
- **WHEN** `vcs.worktreeRoot` is `/tmp/wt` and the repository root is `/src/osq`
- **THEN** the worktree of `089-approve-into-worktree` is `/tmp/wt/osq/089-approve-into-worktree`

#### Scenario: Stacked approval path
- **WHEN** `vcs.worktreeRoot` is `/tmp/wt` and the repository root is `/src/osq`
- **THEN** the stacked approval of `094-stacking` is `/tmp/wt/osq/.stacked/094-stacking`

### Requirement: Worktree recreation
With `vcs.enabled` and `GitVcs` selected for the project root, `osq watch`
SHALL, before its first cycle, find every branch starting with `osq/` whose
worktree is missing: no worktree has it checked out, or the worktree that has
it lists a directory that no longer exists. For each one whose tip holds
`<changes directory>/<folder>/.run/approved`, where `<folder>` is the branch
name without `osq/`, it SHALL recreate the worktree: run `worktreePrune` once
when any listed worktree directory is gone, add the worktree at the path
"Worktree location" gives, run `vcs.prepare` there as approval does, and log
`recreated worktree <path> for <folder>`. A branch whose tip lacks that file,
because its change archived or was never approved, SHALL get no worktree. A
recreation that fails SHALL log its error and leave the other branches to be
recreated. With `vcs.enabled` off, or under `NoVcs`, it SHALL do nothing.

#### Scenario: Deleted worktree directory
- **WHEN** a change was approved into a worktree and the worktree's directory is deleted by hand
- **THEN** `osq watch --once` recreates it at the same path on `osq/<folder>`, logs the recreated line, and runs the change's next task there

#### Scenario: Removed worktree
- **WHEN** the worktree was removed with `git worktree remove`
- **THEN** `osq watch --once` recreates it

#### Scenario: Archived change
- **WHEN** an `osq/` branch's tip holds the change only under the archive directory and it has no worktree
- **THEN** no worktree is created

#### Scenario: Flag off
- **WHEN** `vcs.enabled` is off and an `osq/` branch has no worktree
- **THEN** no worktree is created and no git write runs

### Requirement: Vcs merge operations
The `Vcs` port SHALL also offer `merge`, `mergeAbort`, `stage`, and
`isAncestor`. `merge(ref, squash)` SHALL run `git merge --no-ff --no-commit
<ref>` when `squash` is false, leaving the merge uncommitted, and
`git merge --squash <ref>` when it is true. It SHALL return `clean` with an
empty path list, or `conflict` with the unmerged paths, relative to the
project root and sorted. When git refuses to start the merge, as over local
changes or an untracked file the merge would overwrite, `merge` SHALL fail
with git's output and leave the tree and the index as they were.
`mergeAbort()` SHALL run `git merge --abort`. `stage(paths)` SHALL stage
exactly the given paths, including deletions. `isAncestor(ancestor,
descendant)` SHALL be true when `ancestor` is `descendant` or one of its
ancestors, and false otherwise, including for a ref that does not exist.
Under `NoVcs`, `isAncestor` SHALL return false, and `merge`, `mergeAbort`, and
`stage` SHALL fail naming the reason git is off.

#### Scenario: Clean merge left uncommitted
- **WHEN** branch `side` changes `b.txt`, `main` changes `a.txt`, and `merge('side', false)` runs on `main`
- **THEN** it returns `clean`, both changes are in the tree and staged, and HEAD is unchanged until `commit` with no paths makes a commit whose parents are the old HEAD and `side`

#### Scenario: Conflict and abort
- **WHEN** `main` and `side` both change the same line of `a.txt` and `merge('side', false)` runs on `main`
- **THEN** it returns `conflict` with `['a.txt']`, and after `mergeAbort` HEAD is unchanged and `status` is empty

#### Scenario: Squash of a branch that contains HEAD
- **WHEN** branch `side` was cut from `main`'s tip and has two more commits, and `merge('side', true)` runs on `main`
- **THEN** it returns `clean`, HEAD is unchanged, and `commit` with no paths makes one commit whose only parent is the old HEAD and whose tree equals `side`'s tip

#### Scenario: Untracked file in the way
- **WHEN** `side` adds `c.txt` and the checkout has an untracked `c.txt`
- **THEN** `merge('side', true)` fails, and the untracked `c.txt` and the index are unchanged

#### Scenario: Ancestry
- **WHEN** `side` was cut from `main` and has one more commit
- **THEN** `isAncestor('main', 'side')` is true, `isAncestor('side', 'main')` is false, `isAncestor('main', 'main')` is true, and `isAncestor('missing', 'main')` is false

### Requirement: Default branch sync
`syncWithDefaultBranch` in `src/core/vcs/sync-main.ts` SHALL take the default
branch into a change's branch, in the change's worktree, for a change that is
active or archived there, and report whether it merged. It SHALL take an
optional progress callback and an optional `skipVerify` flag. When the default
branch's tip is already an ancestor of the worktree's HEAD, it SHALL write
nothing, call no callback, and report no merge. Otherwise it SHALL work in this
order. Every stop SHALL throw a `SyncStop`, an `Error` from
`src/core/vcs/sync-stop.ts` whose `reason` is `requirement_changed` for the
stop of step 1, `sync_conflict` for the conflict stop of step 2,
`sync_verify_red` for a red verify or check in step 5, and `sync_failed` for
every other stop. Every stop SHALL leave the worktree's HEAD where it was, and every
tracked file outside the change folder's `.run/` as it was. Before it first
writes the change folder's `.run/events/change.jsonl`, it SHALL keep that
file's contents, or note that it is absent. After any abort, it SHALL write
those contents back, or remove the file when it was absent. Lines that were
not committed before the sync then survive a stop:

1. Before writing anything, for every capability with a delta in the change
   folder, it SHALL compare every requirement the delta names under
   `## MODIFIED Requirements` or `## REMOVED Requirements`, or as a
   `## RENAMED Requirements` source, between the living spec at the
   requirements base and the living spec at the default branch's tip. The
   requirements base is the commit in `.run/requirements-base`, which approval
   after a default-branch trigger writes, or the commit in `.run/base` when
   that marker is absent or blank. It compares the requirement's full text as
   `parseCapabilitySpec` returns it. When any of them differs or is missing on
   the default branch, it SHALL stop with `<folder>: <default branch> changed
   requirements this change rewrites since it was approved: <capability>:
   <requirement>, ...; run osq plan <id> to revise the plan against <default
   branch>`.
2. It SHALL call the progress callback once with `<default branch> has <n> new
   commits; merging into osq/<folder>` and a verify suffix, where `<n>` is
   `countCommits` from the worktree's HEAD to the default branch, and
   `commits` reads `commit` when `<n>` is 1. For an archived change the suffix
   is ` and running verify: <command>`, left out when the proposal has no
   `verify`. For an active change it is ` and re-running verify for tasks
   <n>, ...`, naming the tasks step 5 runs, left out when there are none. With
   `skipVerify` set the suffix is left out. It SHALL then merge, without
   committing, the commit "Sync takes landed branch tips" names: the default
   branch itself, or a bridge commit holding its tree. A conflict at a
   path under the living specs directory or under the archive directory, or
   at a lock file `lockRebuildCommand` gives a command for, is resolved in
   step 3. A conflict at any other path SHALL abort the merge and
   stop with `<folder>: <paths, comma-separated> conflict with <default
   branch>; run osq plan <id>, and approving the revised plan reopens the tasks that own those files and every task after them`, for an active or an archived change.
3. For every conflicting path under the archive directory, it SHALL put the
   default branch's copy in place, or remove the file when the default branch
   has none. For every capability folder under the living specs directory of
   the merged worktree, it SHALL put the default branch's copy of its
   `spec.md` in place, or remove the file when the default branch has none.
   For an archived change it SHALL then apply the archived folder's deltas
   with `applyOpenSpecDeltas`, the function archive uses. An active change
   keeps the default branch's copies, because archive has not applied its
   deltas yet. It SHALL stage every file this step wrote or removed. A delta
   that no longer applies SHALL abort the merge and stop with the merge
   error's message. For every conflicting lock file, in path order, it SHALL
   then put the default branch's copy in place, run the command
   `lockRebuildCommand` gives for it in the lock file's folder through
   `runVerificationCommand` with the prepare role, bounded by
   `timeouts.verifyTimeoutSeconds`, and stage the lock file. The command adds
   back the change's own entries, so the change's manifests decide the
   result. A failed command SHALL abort the merge and stop with `<folder>:
   rebuilding <lock file> failed on osq/<folder> merged with <default
   branch>:` and the last `limits.cardOutputLines` lines of its output.
4. It SHALL run `vcs.prepare` in the worktree when it is set, as approval
   does. A failure SHALL abort the merge and stop with its output.
5. For an archived change, it SHALL run the proposal's `verify` in the
   worktree through `runVerificationCommand`, with no `OSQ_CHANGE`, bounded by
   `timeouts.verifyTimeoutSeconds`. A failure SHALL abort the merge and stop
   with `<folder>: verify failed on osq/<folder> merged with <default branch>:`
   and the last `limits.cardOutputLines` lines of its output. It SHALL then run
   the proposal's `check` command, when `readCheckCommand` finds one, the same
   way, and a failure SHALL abort the merge and stop with `<folder>: check
   failed on osq/<folder> merged with <default branch>:` and the same tail.
   The check SHALL run after the verify and before the `synced` event. For an active
   change, it SHALL instead run, in task order, the `verify` of every task
   whose `.run/done/<n>` marker exists and does not carry `manual: true`,
   through `runVerificationCommand` with `OSQ_CHANGE` set to the change folder
   and the same bound. A failure SHALL abort the merge and stop with
   `<folder>: verify of task <n> failed on osq/<folder> merged with <default
   branch>:` and the same tail. With `skipVerify` set it SHALL run no command.
   A command whose run fails SHALL run once more at once on the same tree;
   only when that second run also fails does the command fail as above, and
   the stop's tail is the second run's output. For each run that passes, and
   for a failed run followed by a passing one, it SHALL write the run's log
   and append to
   the change folder's `.run/events/change.jsonl` a `verify_ran` event whose
   data holds `command`, `exitCode`, `duration` in milliseconds, `log`, the
   output's tail as `output` when that tail is not blank, and `task` for a
   task's `verify`, as watcher-and-harness's "Verify output logs" says. It
   SHALL then append a `synced` event
   whose data holds `defaultBranch`, `commits` (the `<n>` of step 2), and
   `duration`, the milliseconds from the merge's start to this step's end, and
   stage that file. With no command to run, only the `synced` event is
   appended. The log files are ignored by git, and no commit holds them.
6. It SHALL commit the merge with no paths, so the commit holds the staged
   events, authored by `vcs.author`, with the message `osq: <id> sync <default
   branch>`, a blank line, and `Osq-Change: <folder>`. A failed commit SHALL
   abort the merge and stop with git's output.

#### Scenario: Already current
- **WHEN** the default branch has not moved since the branch was cut
- **THEN** the sync reports no merge and the branch tip is unchanged

#### Scenario: Both add to one capability
- **WHEN** changes `001` and `002` were cut from the same default branch, both add a requirement to capability `orders`, `001` has landed, and `002`'s branch holds `002`'s archive
- **THEN** the sync commits `osq: 002 sync main`, and `orders`'s living spec on the branch equals `applyOpenSpecDeltas` of `002`'s delta over the default branch's copy, holding both requirements with no conflict marker

#### Scenario: Requirement changed on the default branch
- **WHEN** `002` modifies requirement `Order totals`, and a change that landed after `002` was approved also modified it
- **THEN** the sync throws a `SyncStop` with reason `requirement_changed` naming `orders: Order totals` and ending `run osq plan 002 to revise the plan against main`, and the worktree's HEAD and status are unchanged

#### Scenario: Requirements base after a revised approval
- **WHEN** `002` modifies requirement `Order totals`, the default branch changed it at commit `C`, `002`'s `.run/requirements-base` holds `C`, and the default branch then gains an unrelated commit
- **THEN** the sync commits `osq: 002 sync main` without stopping

#### Scenario: Code conflict
- **WHEN** the default branch and `002` both changed the same line of `src/app.txt`
- **THEN** the sync stops naming `src/app.txt`, and the worktree's HEAD and status are unchanged

#### Scenario: Red verify after the merge
- **WHEN** the merged tree makes the proposal's `verify` exit 1 after printing `broken`
- **THEN** the sync throws a `SyncStop` with reason `sync_verify_red`, with the verify line and output holding `broken`, and the worktree's HEAD and status are unchanged

#### Scenario: Sync announces itself
- **WHEN** the default branch has one commit the branch lacks and `osq land <id>` runs
- **THEN** stderr holds `main has 1 new commit; merging into osq/<folder> and running verify: node verify.cjs` before the land's output

#### Scenario: Sync records its verify
- **WHEN** the sync merges and its `verify` passes
- **THEN** the sync commit's `.run/events/change.jsonl` in the archived folder ends with a `verify_ran` event holding the command, exit code 0, a duration and a `log`, then a `synced` event holding `main`, the commit count, and a duration

#### Scenario: Active change before its first task
- **WHEN** `002` is active in its worktree with a delta for `orders` and no done task, and the default branch has one commit that changes `orders`'s living spec and adds `src/other.txt`
- **THEN** the sync commits `osq: 002 sync main`, `orders`'s living spec on the branch equals the default branch's copy without `002`'s delta, `src/other.txt` is in the worktree, the progress line has no verify suffix, and `.run/events/change.jsonl` ends with a `synced` event and holds no `verify_ran`

#### Scenario: Active change re-runs done tasks
- **WHEN** `002` is active with task 1 done, task 2 pending, and task 3 done by hand with `manual: true`, and the default branch has moved
- **THEN** the progress line ends ` and re-running verify for tasks 1`, and the sync commit's `.run/events/change.jsonl` ends with a `verify_ran` event holding `task` `1` and exit code 0, then a `synced` event

#### Scenario: Red task verify after the merge
- **WHEN** `002` is active with task 1 done, and the merged tree makes task 1's `verify` exit 1
- **THEN** the sync throws a `SyncStop` with reason `sync_verify_red` whose message starts `002-<words>: verify of task 1 failed`, and the worktree's HEAD is unchanged

#### Scenario: Verify skipped on request
- **WHEN** `002` is active with task 1 done, the merged tree makes task 1's `verify` exit 1, and the sync runs with `skipVerify`
- **THEN** the sync commits `osq: 002 sync main`, the progress line has no verify suffix, and `.run/events/change.jsonl` ends with a `synced` event and holds no new `verify_ran`

#### Scenario: Code conflict in an active change
- **WHEN** `002` is active and the default branch and `002` both changed the same line of `src/app.txt`
- **THEN** the sync throws a `SyncStop` with reason `sync_conflict` whose message names `src/app.txt` and ends `run osq plan 002, and approving the revised plan reopens the tasks that own those files and every task after them`, and the worktree's HEAD is unchanged

#### Scenario: Failed commit keeps uncommitted events
- **WHEN** `002` is active, its `.run/events/change.jsonl` has a line that is not committed, the default branch has moved, and a `pre-commit` hook exits 1
- **THEN** the sync throws a `SyncStop` with reason `sync_failed`, the worktree's HEAD is unchanged, and `.run/events/change.jsonl` holds exactly what it held before the sync, that line included

#### Scenario: Stacked dependent after its dependency landed
- **WHEN** `002` was cut from `001`'s archive commit and is active, the default branch then moved, and `001` landed through `osq land`, whose sync appended to `001`'s archived `.run/events/change.jsonl`
- **THEN** the sync of `002` commits `osq: 002 sync main`, `001`'s archive folder on `002`'s branch equals the default branch's copy, and no file on the branch holds a conflict marker

#### Scenario: Red check after the merge
- **WHEN** an archived change's proposal has `check: node check.cjs`, its `verify` passes on the merged tree, and `node check.cjs` exits 1 after printing `smoke failed`
- **THEN** the sync throws a `SyncStop` with reason `sync_verify_red` whose message holds `check failed on osq/<folder>` and `smoke failed`, and the worktree's HEAD and status are unchanged

#### Scenario: Sync records its check
- **WHEN** an archived change's proposal has `check: node check.cjs`, the sync merges, and both its `verify` and its check pass
- **THEN** the sync commit's `.run/events/change.jsonl` ends with a `verify_ran` event for the verify, a `verify_ran` event whose command is `node check.cjs`, then a `synced` event

#### Scenario: Both add a crate to one Cargo workspace
- **WHEN** `002` is active in its worktree, and `002` and the default branch each added a different crate under `crates/` of a Cargo workspace whose members are `crates/*`, each with only a path dependency, so the merge conflicts only in `Cargo.lock`
- **THEN** the sync commits `osq: 002 sync main`, `Cargo.lock` on the branch lists both new crates and holds no conflict marker, and `cargo metadata --offline --locked --format-version 1` exits 0 in the worktree

#### Scenario: Lock file and code conflict
- **WHEN** `002` is active, the merge conflicts in `Cargo.lock` as above, and the default branch and `002` also changed the same line of `src/app.txt`
- **THEN** the sync throws a `SyncStop` with reason `sync_conflict` whose message names `src/app.txt` and not `Cargo.lock`, and the worktree's HEAD and status are unchanged

#### Scenario: Lock file that cannot be rebuilt
- **WHEN** `002` is active, the merge conflicts only in `Cargo.lock`, and `002`'s new crate depends on `osq-no-such-crate = "1"`, which no offline registry holds
- **THEN** the sync throws a `SyncStop` with reason `sync_failed` whose message starts `002-<words>: rebuilding Cargo.lock failed on osq/002-<words> merged with main:`, and the worktree's HEAD and status are unchanged

#### Scenario: Verify passes on its second run
- **WHEN** the merged tree makes an archived change's proposal `verify` fail on its first run after printing `first`, and pass on its second after printing `second`, through a marker file outside the worktree
- **THEN** the sync commits `osq: <id> sync main`, and its `.run/events/change.jsonl` ends with a `verify_ran` event with a non-zero `exitCode` whose `output` holds `first`, a `verify_ran` event with `exitCode` 0 whose `output` holds `second`, each with its own `log`, then a `synced` event

#### Scenario: Verify red on both runs
- **WHEN** the merged tree makes an archived change's proposal `verify` print `run 1` on its first run and `run 2` on its second, failing both times
- **THEN** the sync throws a `SyncStop` with reason `sync_verify_red` whose message holds `run 2` and not `run 1`, the verify ran exactly twice, and the worktree's HEAD and status are unchanged

### Requirement: Land refusals
`landChange` in `src/core/vcs/land.ts` SHALL refuse, writing nothing, in this
order:

- With `vcs.enabled` off or `NoVcs` selected: `osq land needs vcs.enabled and
  git`.
- Every refusal of "Squash commit message" for the id, with its message,
  unless the change has already landed, as "Land cleanup" says.
- When the checkout's HEAD is not on the default branch: `osq land runs on
  <default branch>; the checkout is on <branch>`, or `on a detached HEAD`.
- When the worktree's `status` lists any entry: `<worktree> has uncommitted
  changes: <paths>; commit or discard them first`.
- When the change has not landed and its derived state has `steering`, as the
  status-inspection requirement "Steering triggers" defines it: `<folder>
  needs steering: <describeTrigger of its first trigger>; run osq plan <id>`.
  When that first trigger targets `change` with trigger `regression` and
  reason `sync_verify_red`, the text after `; ` SHALL instead be `run osq
  retry <id> change when the red verify came from outside the change, or osq
  plan <id> when the change itself must change`.
- When another change that archived in an osq worktree and has not landed has
  an earlier `archived` event than this change, as `readLandedAt` reads it,
  and writes a delta for a capability this change also writes: `<other folder>
  archived before <folder> and also writes <capabilities>; land it first`. A
  change with no `archived` event SHALL not be compared. A change stacked on
  this change SHALL not be compared either: one whose `.run/stacked-on` names
  this change, or names a change that is itself stacked on this change, as
  read from the archived folders of the changes archived in osq worktrees.

Uncommitted changes in the checkout SHALL NOT refuse a land. "Land from the
verified tree" stops only for those in files the land writes.

#### Scenario: Modified tracked file
- **WHEN** the checkout has a modified tracked file `README.md` that the change does not touch, and an untracked draft folder
- **THEN** `osq land` lands the change, and `README.md` keeps its edit

#### Scenario: Untracked draft only
- **WHEN** the checkout's only change is an untracked draft folder of another change
- **THEN** `osq land` lands the change

#### Scenario: Off the default branch
- **WHEN** the checkout is on branch `feature`
- **THEN** `osq land` refuses with `osq land runs on main; the checkout is on feature`

#### Scenario: Edited worktree
- **WHEN** the change's worktree has an untracked file `notes.txt`
- **THEN** `osq land` refuses naming `notes.txt`, and writes nothing

#### Scenario: Recorded stop refuses the next land
- **WHEN** an earlier `osq land <id>` recorded a `sync_conflict` stop on the change's branch, and `osq land <id>` runs again
- **THEN** it refuses with `<folder> needs steering: change conflict (sync_conflict); run osq plan <id>`, and the branch tip is unchanged

#### Scenario: Recorded red verify refuses the next land
- **WHEN** change 001, in folder `001-order-flow`, archived in its worktree, the default branch then added a file that makes its verify exit 1, `osq land 001` stopped with `sync_verify_red`, and `osq land 001` runs again
- **THEN** it exits 1 with stderr `001-order-flow needs steering: change regression (sync_verify_red); run osq retry 001 change when the red verify came from outside the change, or osq plan 001 when the change itself must change`, and the branch tip is unchanged

#### Scenario: Earlier change shares a capability
- **WHEN** `001` and `002` both archived and neither has landed, `001` archived first, both write `orders`, and `osq land 002` runs
- **THEN** it refuses with `001-<words> archived before 002-<words> and also writes orders; land it first`

#### Scenario: Earlier change on other capabilities
- **WHEN** `001` archived first and writes only `billing`, and `002` writes only `orders`
- **THEN** `osq land 002` lands `002`

#### Scenario: Earlier change stacked on this one
- **WHEN** `002`'s archived `.run/stacked-on` names `001`, both write `orders`, neither has landed, `002`'s `archived` event is earlier than `001`'s, as after `001` was steered and archived again, and `osq land 001` runs
- **THEN** it lands `001`, and `osq land 002` then lands `002`

#### Scenario: Earlier change stacked through another
- **WHEN** `003`'s archived `.run/stacked-on` names `002`, `002`'s names `001`, `001` and `003` both write `orders`, none has landed, `003`'s `archived` event is earlier than `001`'s, and `osq land 001` runs
- **THEN** it lands `001`

### Requirement: Land cleanup
After a land commit, and for a change the default branch already holds,
`landChange` SHALL clean up the change's worktree at the path "Worktree
location" gives when a folder is there or `worktreeList` lists it, in this
order:

1. Copy the change folder's `.run/logs` from the worktree's archive into the
   same change folder in the checkout's archive, keeping any file already
   there.
2. Delete the worktree folder with every file in it, ignored files
   included, with no time limit.
3. Run `worktreePrune`.

When every step passes, it SHALL print `Removed worktree <path>`. When a step
fails, it SHALL run no later step, print `Could not remove worktree <path>:
<cause>`, where `<cause>` is the failing step's error message, keep the land
commit, and exit 1 after printing its other lines. It SHALL neither read nor
remove a folder of the change's name in the checkout. When `osq land <id>`
names a change the default branch already holds, as `readDependencyState`
reads it, it SHALL print `<folder> has already landed`, clean up, and exit
zero, or exit 1 when the cleanup fails. When nothing is left to remove, it
SHALL print `<folder> has already landed; nothing to clean up`.

#### Scenario: Landed by hand, worktree kept
- **WHEN** a change was landed with `git merge --squash` and `osq message <id> | git commit -F -`, and its worktree remains
- **THEN** `osq land <id>` prints `<folder> has already landed`, removes the worktree, and makes no commit

#### Scenario: Nothing to clean up
- **WHEN** `osq land <id>` runs again for the same change
- **THEN** it prints `<folder> has already landed; nothing to clean up` and exits zero

#### Scenario: Edited leftover copy is kept
- **WHEN** the checkout holds an untracked folder named like the change, as an approval before change 123 left behind, and the change lands
- **THEN** `osq land` lands the change, leaves that folder in place, and prints no line about it

#### Scenario: Ignored build output removed
- **WHEN** the change's worktree holds the ignored file `node_modules/pkg/index.js` and `osq land <id>` lands the change
- **THEN** it prints `Removed worktree <path>` and exits zero, no folder is left at `<path>`, and `git worktree list` no longer lists `<path>`

#### Scenario: Logs kept in the checkout
- **WHEN** the worktree's archived change folder holds `.run/logs/probe.log` holding `probe` and `osq land <id>` lands the change
- **THEN** the checkout's archived change folder holds `.run/logs/probe.log` holding `probe`, and `git status --porcelain` in the checkout prints nothing

#### Scenario: Removal fails after the land commit
- **WHEN** the worktree holds a folder `node_modules/locked` whose files the user cannot delete and `osq land <id>` lands the change
- **THEN** it prints `Landed <folder> as <commit>`, then `Could not remove worktree <path>: ` followed by an error naming `EACCES`, then `Kept branch osq/<folder>`, exits 1, and the default branch's HEAD is `<commit>`

#### Scenario: Leftover folder removed on the next land
- **WHEN** a change has landed and a folder that git no longer lists as a worktree is left at its worktree path, holding `target/big`
- **THEN** `osq land <id>` prints `<folder> has already landed` and `Removed worktree <path>`, exits zero, and no folder is left at `<path>`

### Requirement: Vcs land operations
The `Vcs` port SHALL also offer `commitTree`, `fastForward`, and
`countCommits`. `commitTree(source, parent, message, author, extraParents)`
SHALL write a commit whose tree is the tree of commit `source`, whose first
parent is `parent`, followed by each commit of the optional `extraParents` in
order, so that `parent` is its only parent when `extraParents` is absent or
empty, whose message is `message`, passed to git in a file and never as an
argument, and whose author is `author`, with git's configured identity as
committer, and return the new commit. It SHALL change no working tree, no
index, and no ref, and run no hook. When `git config --type=bool --get
commit.gpgSign` prints `true`, it SHALL pass `-S`, because `git commit-tree`
ignores that setting. `fastForward(commit)` SHALL first collect every `status`
entry whose path, or whose old path for a rename or copy, `commit` changes
relative to HEAD. When there is any, it SHALL return `blocked` with those
paths, relative to the project root and sorted, and run no write. Otherwise it
SHALL run `git merge --ff-only <commit>` and return `done` with an empty
`blocked` list and `changed` holding every path `commit` changes relative to
the old HEAD, relative to the project root and sorted. A `blocked` result
SHALL carry no `changed` field. When git refuses it SHALL fail with git's
output, leaving HEAD, the index, and the tree as they were. `commitTree` and
`fastForward` SHALL be bounded by `timeouts.gitCommitSeconds`.
`countCommits(from, to)` SHALL return how many commits `to` has that `from`
lacks, and 0 when either ref does not exist. Under `NoVcs`, `countCommits`
SHALL return 0, and `commitTree` and `fastForward` SHALL fail naming the
reason git is off.

#### Scenario: Commit from a branch's tree
- **WHEN** branch `side` was cut from `main` and has two more commits, the checkout on `main` has a modified tracked file and a staged file, and `commitTree('side', 'main', message, 'osq <osq@example.invalid>')` runs
- **THEN** the new commit's tree equals `side`'s tip tree, its only parent is `main`'s tip, its author is `osq <osq@example.invalid>`, its message is `message`, and HEAD, `main`, `indexDigest`, and `status` are unchanged

#### Scenario: Commit tree runs no hook
- **WHEN** the repository's `pre-commit` hook exits 1 and `commitTree` runs
- **THEN** it returns a commit

#### Scenario: Commit tree signs when git is set to
- **WHEN** `commit.gpgSign` is true and `gpg.program` names a script that records its call and prints a signature
- **THEN** `commitTree`'s commit carries a `gpgsig` header and the script ran

#### Scenario: Fast-forward past unrelated work
- **WHEN** the checkout on `main` has a modified tracked `a.txt`, a staged `s.txt`, and an untracked `drafts/x`, and `fastForward` names a commit whose parent is HEAD and which changes only `b.txt`
- **THEN** it returns `done`, HEAD is that commit, `b.txt` matches it, `a.txt` is still modified, `s.txt` is still staged, and `drafts/x` remains

#### Scenario: Uncommitted file the commit changes
- **WHEN** the checkout has a modified tracked `b.txt` and `fastForward` names a commit that changes `b.txt`
- **THEN** it returns `blocked` with `['b.txt']`, and HEAD and `b.txt` are unchanged

#### Scenario: Not a fast-forward
- **WHEN** `main` has a commit that the named commit does not contain
- **THEN** `fastForward` fails with git's output and HEAD is unchanged

#### Scenario: Counting commits
- **WHEN** `side` has two commits `main` lacks
- **THEN** `countCommits('main', 'side')` is 2, `countCommits('side', 'main')` is 0, and `countCommits('missing', 'main')` is 0

#### Scenario: Fast-forward reports changed paths
- **WHEN** `fastForward` names a commit whose parent is HEAD and which changes only `b.txt`
- **THEN** it returns `{ status: 'done', blocked: [], changed: ['b.txt'] }`

#### Scenario: Commit with extra parents
- **WHEN** branches `side` and `other` were each cut from `main` with one more commit, and `commitTree('main', 'main', message, 'osq <osq@example.invalid>', ['side', 'other'])` runs
- **THEN** the new commit's tree equals `main`'s tip tree, its parents are `main`'s tip, `side`'s tip and `other`'s tip in that order, and HEAD, `main`, `indexDigest`, and `status` are unchanged

### Requirement: Land from the verified tree
After the refusals, `landChange` SHALL run `syncWithDefaultBranch` for the
change, passing on its progress callback, and stop with the sync's message
when it stops, after recording the stop as "Land records a steering stop"
says. It SHALL run no other `verify`: when the sync reports no merge,
the branch tip is the tree archive verified. It SHALL then take the worktree's
HEAD as the tip and the checkout's HEAD as the base, and stop with `<default
branch> moved while landing; run osq land <id> again` when the base is not an
ancestor of the tip. It SHALL build the land commit with `commitTree(tip,
base, message, vcs.author)`, where the message is what "Squash commit
message" builds at that moment, and move the checkout to it only through
`fastForward`. When `fastForward` returns `blocked`, it SHALL stop with `The
checkout has uncommitted changes in files this land writes: <paths>; keep them
with osq manual "<why>", or commit or stash them, then run osq land <id>
again`, or, when `vcs.manualEdits` is `block`, with `The checkout has
uncommitted changes in files this land writes: <paths>; commit or stash them,
then run osq land <id> again`. When `fastForward` fails and the
checkout's HEAD is no longer the base, it SHALL stop with the moved message,
and on any other failure with git's output. Every refusal and stop SHALL leave
the default branch, the checkout's index, and its tree as they were. On
success it SHALL print `Landed <folder> as <commit>`, clean up as "Land
cleanup" says, print `Kept branch osq/<folder>`, and exit zero. It SHALL never
push.

#### Scenario: Land after archive
- **WHEN** a change approved into a worktree has archived and the default branch has not moved
- **THEN** `osq land <id>` makes one commit on the default branch whose only parent is the old tip, whose tree equals the branch tip, whose message equals what `osq message <id>` printed before, whose `Osq-Head` is the branch tip, and whose author is `vcs.author`; the worktree is gone, the checkout holds the change only under the archive directory, and `osq/<folder>` still exists

#### Scenario: Two changes land in order
- **WHEN** `001` and `002` were cut from the same default branch and both add a requirement to `orders`, and `osq land 001` then `osq land 002` run
- **THEN** both succeed, `orders`'s living spec equals applying `001`'s delta and then `002`'s to the original spec, `osq/002-<words>` holds `osq: 002 sync main`, and the second commit's `Osq-Head` is that sync commit

#### Scenario: Stop leaves the checkout alone
- **WHEN** the sync stops on a code conflict
- **THEN** `osq land` exits one with the sync's message, and the checkout's HEAD and status are what they were

#### Scenario: Unrelated uncommitted work stays
- **WHEN** the checkout has a modified tracked `README.md`, a staged `notes.txt`, and an untracked draft folder of another change, none of which the change touches
- **THEN** `osq land` lands the change, `README.md` is still modified, `notes.txt` is still staged, and the draft folder remains

#### Scenario: Uncommitted file the change writes
- **WHEN** the checkout has a modified tracked file that the change also changes
- **THEN** `osq land` exits one with the uncommitted-files stop naming that file, the default branch has not moved, and the file keeps its edit

#### Scenario: Default branch moves during the land
- **WHEN** a commit lands on the default branch while the sync runs
- **THEN** `osq land` exits one with `main moved while landing; run osq land <id> again`, and the default branch is at that commit with no land commit on it

#### Scenario: Land commit runs no hook
- **WHEN** the repository's `pre-commit` hook exits 1 with `blocked by hook`
- **THEN** `osq land` lands the change, and its output does not hold `blocked by hook`

#### Scenario: No verify without a merge
- **WHEN** the default branch has not moved since archive and the proposal's `verify` would now exit 1
- **THEN** `osq land` lands the change without running it

#### Scenario: Uncommitted file under each mode
- **WHEN** the checkout has a modified tracked `src/one.txt` that change `001` also changes, and `osq land 001` runs with `vcs.manualEdits` as the row says
- **THEN** it exits one with the row's message

| vcs.manualEdits | message |
| --- | --- |
| unset | `The checkout has uncommitted changes in files this land writes: src/one.txt; keep them with osq manual "<why>", or commit or stash them, then run osq land 001 again` |
| `block` | `The checkout has uncommitted changes in files this land writes: src/one.txt; commit or stash them, then run osq land 001 again` |

### Requirement: Land reports changed paths
`landChange` SHALL return, beside its lines and code, `changed`: the absolute
path of every file the land commit changes, built by joining each path in
`fastForward`'s `changed` list to the repository root that `vcs.root()`
returns, or to the project root when that is null. A land that makes no
commit, such as a change that has already landed, SHALL return an empty
`changed` list.

#### Scenario: Changed paths after a land
- **WHEN** `osq land 001` lands a change whose task wrote `src/one.txt`
- **THEN** `landChange`'s `changed` holds `<repository root>/src/one.txt`

#### Scenario: Nothing changed on cleanup
- **WHEN** `landChange` runs for a change that has already landed
- **THEN** its `changed` is empty

### Requirement: Land records a steering stop
When the sync that `landChange` runs stops with reason `sync_conflict`,
`requirement_changed`, or `sync_verify_red`, `landChange` SHALL record the
stop on the change's branch through `recordLandStop` in
`src/core/vcs/land-stop.ts`, then stop with the sync's message. Recording
SHALL write, in the archived folder in the change's worktree,
`.run/regressed/change.md` with frontmatter `reason: <stop reason>` and the
stop's message as its body, append to its `.run/events/change.jsonl` a
`regressed` event whose data holds `task` `change`, `reason`, and `output`
(the message), as "Worktree halt" writes them, and commit both files on
`osq/<folder>` with the message `osq: <id> land stopped`, authored by
`vcs.author`. When that commit fails, it SHALL put both files back as they
were and stop with the sync's message, a newline, and `osq could not record
the stop: <git output>`. A stop with reason `sync_failed`, and every refusal,
SHALL record nothing. Recording SHALL write nothing to the checkout or the
default branch, and SHALL leave the worktree's status empty.

#### Scenario: Conflict at land is recorded
- **WHEN** an archived change and the default branch both changed the same line of `src/one.txt`, and `osq land <id>` runs
- **THEN** `osq land` exits one with the sync's message, the branch tip is `osq: <id> land stopped`, the archived folder's `.run/regressed/change.md` has reason `sync_conflict` and names `src/one.txt`, the worktree's status is empty, and the checkout's HEAD and status are what they were

#### Scenario: Red verify at land is recorded
- **WHEN** the default branch moved and the merged tree makes the archived change's `verify` exit 1
- **THEN** the archived folder's `.run/regressed/change.md` has reason `sync_verify_red`, and the change's derived state has a `regression` trigger with target `change`

#### Scenario: Other stops record nothing
- **WHEN** the sync at land stops with reason `sync_failed` because `vcs.prepare` exits 1
- **THEN** `osq land` exits one with the sync's message and the branch tip is unchanged

### Requirement: Sync recertifies done tasks
When "Default branch sync" merges into an active change without `skipVerify`,
it SHALL recertify each done task whose files only the merge changed, through
`src/core/vcs/sync-recertify.ts`:

1. Before the merge, for each task step 5 will verify whose done marker
   `readDoneMarker` reads, it SHALL hash the task's scope with
   `computeTaskScopeHash`. A task whose hash then differs from the marker's
   `scope_hash` is left out.
2. After every verify of step 5 passed and before the `synced` event, for
   each task kept in step 1 whose scope hash on the merged tree differs from
   its marker's `scope_hash`, it SHALL refresh the done marker with
   `refreshRecertifiedDoneMarker` and append to `.run/events/<n>.jsonl` a
   `recertification` event with `outcome: passed`, `automatic: true`,
   `differingPaths`, an `attribution` of `sync` for each differing path, the
   task's verify `command`, `exitCode` 0, `timedOut` false, `recordedHash`,
   and `currentHash`.
3. It SHALL stage each refreshed done marker and task stream, so step 6's
   commit holds them.

Before it writes a done marker or task stream, it SHALL keep its contents, and
after any later stop it SHALL write them back, as it does for
`.run/events/change.jsonl`.

#### Scenario: Main changes a done task's file
- **WHEN** task 1 of active `002` is done with a recorded scope hash, the default branch changes `src/a.txt` in task 1's scope, and the sync's verify of task 1 passes
- **THEN** the sync commit `osq: 002 sync main` holds `.run/done/1` with the merged tree's scope hash and `recertification_count: 1`, and `.run/events/1.jsonl` ends with a `recertification` event with `automatic: true` and attribution `sync` for `src/a.txt`

#### Scenario: Change archives after the sync
- **WHEN** the watcher syncs that change before archive with every task done
- **THEN** the change archives with no `.run/regressed/` marker

#### Scenario: Task changed before the merge
- **WHEN** task 1's scope already differs from its done record before the merge
- **THEN** the sync leaves `.run/done/1` and `.run/events/1.jsonl` unchanged

#### Scenario: Merge leaves the task alone
- **WHEN** the default branch changes no file in task 1's scope
- **THEN** the sync leaves `.run/done/1` and `.run/events/1.jsonl` unchanged

#### Scenario: Commit fails after a recertification
- **WHEN** the sync recertified task 1 and its commit fails on a hook
- **THEN** `.run/done/1` and `.run/events/1.jsonl` hold what they held before the sync

### Requirement: Git output has no size limit
`runGit` in `src/core/vcs/git-vcs.ts` SHALL read git's whole output, however
large, so a diff or patch of any size reaches its caller.

#### Scenario: Large patch
- **WHEN** the worktree holds a 3 MB change and `patch()` runs
- **THEN** it returns the whole diff without an error

### Requirement: Vcs diff count
The `Vcs` port SHALL also offer `diffStat(from, to, exclude)`, a read that
returns the number of files changed and the lines added and removed between
the merge base of `from` and `to` and `to`. `GitVcs` SHALL run
`git diff --numstat --no-renames <from>...<to> -- . :(exclude)<path>`, with one
`:(exclude)<path>` pathspec per entry of `exclude`, bounded by
`timeouts.gitSeconds` like every read. Each output line SHALL count as one
file; a binary file, which git prints with `-` for both counts, SHALL count as
one file with no lines. `diffStat` SHALL return null, not fail, when either
ref does not exist. `NoVcs` SHALL return null.

#### Scenario: Branch work counted from its merge base
- **WHEN** branch `side` was cut from `main`, adds a three-line `a.txt` and removes one line of `b.txt`, and `main` then gains a commit changing `c.txt`
- **THEN** `diffStat('main', 'side', [])` returns 2 files, 3 added and 1 removed

#### Scenario: Excluded folder and binary file
- **WHEN** `side` also adds `openspec/x.md` and a binary `logo.png`
- **THEN** `diffStat('main', 'side', ['openspec'])` counts `logo.png` as one file with no lines and leaves out `openspec/x.md`

#### Scenario: Unknown ref
- **WHEN** `diffStat('main', 'osq/none', [])` runs, or `NoVcs` is asked
- **THEN** it returns null

### Requirement: Vcs remote operations
The `Vcs` port SHALL also offer `fetchBranch` and `pushBranch`, implemented
for git in `src/core/vcs/git-vcs-remote.ts`.

`fetchBranch(remote, branch)` SHALL run `git fetch --no-tags <remote>
refs/heads/<branch>` and return the commit `FETCH_HEAD` then names. It SHALL
change no local branch, no working tree and no index, and fail with git's
output when the fetch fails.

`pushBranch(remote, commit, branch)` SHALL run `git push --porcelain <remote>
<commit>:refs/heads/<branch>`. Its refspec SHALL never start with `+`, and it
SHALL pass no force option. It SHALL return `{ status: 'done' }` when git
exits 0, and `{ status: 'rejected' }` when git exits nonzero and a porcelain
line starting with `!` reports `[rejected]`, which is how git refuses an update
that is not a fast-forward. Every result SHALL carry git's combined output.
Any other failure SHALL fail with git's output.

Both SHALL run through osq's own git process, with the redirecting variables
removed as every git call is, `GIT_TERMINAL_PROMPT=0` added so a missing
credential fails instead of waiting for a terminal, and a bound of
`timeouts.gitRemoteSeconds`, default 120 from `DEFAULT_GIT_REMOTE_SECONDS` in
`src/core/foundation/config-vcs.ts`. The credentials they use SHALL come only
from the user's git and SSH setup; no role environment gains a variable for
them. Under `NoVcs`, both SHALL fail naming the reason git is off.

#### Scenario: Fetch a branch
- **WHEN** a bare repository is the remote `origin`, its `main` is at commit `C`, and the clone's `main` is behind it
- **THEN** `fetchBranch('origin', 'main')` returns `C`, and the clone's `main`, `status` and `indexDigest` are unchanged

#### Scenario: Push a fast-forward
- **WHEN** `origin`'s `main` is an ancestor of commit `X`
- **THEN** `pushBranch('origin', X, 'main')` returns `done` and `origin`'s `main` is `X`

#### Scenario: Push refused when the remote moved
- **WHEN** `origin`'s `main` has a commit that `X` lacks
- **THEN** `pushBranch('origin', X, 'main')` returns `rejected` and `origin`'s `main` is unchanged

#### Scenario: No such remote
- **WHEN** the repository has no remote named `origin`
- **THEN** `fetchBranch('origin', 'main')` fails with git's output

### Requirement: Land publishes to origin
`landChange` SHALL take an optional `beforeMove(commit)`. When given, it SHALL
call it with the land commit after the commit is built and before the
checkout's default branch moves; when it throws, the land SHALL stop with
that error and leave the default branch where it was.

`landAndPublish(projectRoot, config, idOrPrefix, progress, hooks)` in
`src/core/vcs/land-publish.ts` SHALL land as `landChange` does and keep
`origin`'s default branch equal to the checkout's:

1. It SHALL run `fetchBranch('origin', <default branch>)`. When that fails, it SHALL stop with `Could not fetch origin/<branch>; nothing was landed` followed by git's output, before any write.
2. When `origin`'s commit is the default branch or one of its ancestors, it SHALL go on. When the default branch is an ancestor of `origin`'s commit, it SHALL fast-forward the checkout to that commit with `fastForward` and print `Updated <branch> to origin/<branch>`. Otherwise it SHALL stop with `<branch> and origin/<branch> have diverged; nothing was landed. Merge origin/<branch> into <branch> on the server, then run osq land <id> again`.
3. It SHALL call `hooks.afterFetch` when given, then run `landChange` with a `beforeMove` that runs `pushBranch('origin', commit, <branch>)`. On `done` it SHALL print `Pushed <commit> to origin/<branch>`. On `rejected` it SHALL stop with `origin/<branch> moved while landing; run osq land <id> again`, so the checkout's default branch stays where it was.
4. When the change had already landed and `origin`'s commit is a strict ancestor of the default branch, it SHALL push the default branch's HEAD the same way and print the same line.

A stop SHALL be an `Error` with the message above, which `landCommand` turns
into a `CommandError` as it does every land refusal. `landChange` itself
SHALL never fetch or push.

#### Scenario: Land pushes the land commit
- **WHEN** `origin`'s `main` equals the checkout's and archived change `001` is landed with `landAndPublish`
- **THEN** the checkout's `main` and `origin`'s `main` are the same land commit, and the lines hold `Pushed <commit> to origin/main` and `Landed 001-<slug> as <commit>`

#### Scenario: Origin ahead before the land
- **WHEN** `origin`'s `main` has one commit the checkout's `main` lacks and the checkout's `main` is its parent
- **THEN** the land prints `Updated main to origin/main`, then lands, and `origin`'s `main` is the land commit with that commit among its ancestors

#### Scenario: Origin moved while landing
- **WHEN** `hooks.afterFetch` pushes a new commit to `origin`'s `main` from another clone
- **THEN** the land stops with `origin/main moved while landing; run osq land 001 again`, the checkout's `main` is unchanged, `origin`'s `main` is that new commit, and a second `landAndPublish` lands and pushes

#### Scenario: Diverged branches
- **WHEN** the checkout's `main` and `origin`'s `main` each have a commit the other lacks
- **THEN** the land stops with `main and origin/main have diverged; nothing was landed. Merge origin/main into main on the server, then run osq land 001 again`, and neither branch moves

#### Scenario: No origin
- **WHEN** the repository has no remote named `origin`
- **THEN** the land stops with a message starting `Could not fetch origin/main; nothing was landed` and the change is not landed

#### Scenario: Terminal land goes out with the next server land
- **WHEN** change `001` was landed with `landChange`, so `origin`'s `main` is behind, and `landAndPublish` runs for `001`
- **THEN** it prints `Pushed <commit> to origin/main` and `origin`'s `main` equals the checkout's

### Requirement: Vcs history reads
The `Vcs` port SHALL also offer `mergeBase` and `trailerValues`, reads bounded
by `timeouts.gitSeconds` like every read. `mergeBase(a, b)` SHALL return the
commit `git merge-base <a> <b>` prints, and null, not fail, when the two share
no commit or either ref does not exist. `trailerValues(from, to, key)` SHALL
return the value of every `key` trailer, as `git log` parses trailers, on every
commit that `to` has and `from` lacks, newest commit first, trimmed, leaving
out commits without that trailer, and an empty list when either ref does not
exist. Under `NoVcs`, `mergeBase` SHALL return null and `trailerValues` an
empty list.

#### Scenario: Merge base of two branches
- **WHEN** `side` was cut from `main` at commit `B` and both have one more commit
- **THEN** `mergeBase('main', 'side')` is `B`, and `mergeBase('main', 'missing')` is null

#### Scenario: Trailer values in a range
- **WHEN** `main` gains commit `X` with trailer `Osq-Head: h1`, then commit `Y` with no trailer, then commit `Z` with trailer `Osq-Head: h2`, after commit `B`
- **THEN** `trailerValues('B', 'main', 'Osq-Head')` is `['h2', 'h1']`, `trailerValues('main', 'main', 'Osq-Head')` is empty, and `trailerValues('missing', 'main', 'Osq-Head')` is empty

#### Scenario: History reads without git
- **WHEN** `NoVcs` is asked for `mergeBase('main', 'side')` and `trailerValues('main', 'side', 'Osq-Head')`
- **THEN** it returns null and an empty list

### Requirement: Sync takes landed branch tips
Step 2 of "Default branch sync" SHALL merge the default branch itself unless a
land commit on the default branch carries a branch tip that shares history
with the change's branch. It SHALL read `trailerValues(<worktree HEAD>,
<default branch>, 'Osq-Head')` and keep each tip, once, whose `mergeBase` with
the worktree's HEAD exists and is not an ancestor of the default branch. With
no tip kept, it SHALL merge the default branch. Otherwise it SHALL build a
bridge commit with `commitTree(<default branch>, <default branch>, message,
vcs.author, <kept tips>)`, whose message is `osq: <id> bridge <default
branch>`, a blank line, and `Osq-Change: <folder>`, and merge that commit in
place of the default branch. Because the bridge holds the default branch's
tree and descends from the landed tip, git takes that tip, not the old default
branch, as the merge base, so lines only the landed change and this change
changed do not conflict. The bridge SHALL be written only as a parent of the sync
commit on the change's branch: no ref names it, the default branch never holds
it, and a sync that stops leaves it unreferenced. A tip that is not in the
repository has no merge base and is not kept.

#### Scenario: Three-change stack lands in order
- **WHEN** `001` changes line 1 of `src/one.txt`, `002` is stacked on `001` and changes the same line again, `003` is stacked on `002` and changes it once more, all three archived, and `osq land 001`, `osq land 002` and `osq land 003` run in that order
- **THEN** each land exits zero, `src/one.txt` on the default branch holds `003`'s line, and the default branch gained exactly three commits, each with one parent

#### Scenario: Stacked sync merges a bridge
- **WHEN** `002` is stacked on `001`, `001` has landed, and the sync of `002` runs
- **THEN** the sync commit's second parent is a commit whose subject is `osq: 002 bridge main`, whose tree equals the default branch's tip tree, and whose parents are the default branch's tip and `001`'s landed tip, and no ref other than `osq/002-<words>` reaches it

#### Scenario: Unrelated change merges the default branch
- **WHEN** `002` was cut from the default branch, not stacked, and `001`, cut from the same commit, has landed
- **THEN** the sync of `002` commits `osq: 002 sync main` whose second parent is the default branch's tip

#### Scenario: Landed tip missing from the repository
- **WHEN** the default branch's last commit carries `Osq-Head` naming a commit this repository does not have
- **THEN** the sync merges the default branch itself

### Requirement: Land runs the after-land command
When `vcs.afterLand` is set, `landChange` in `src/core/vcs/land.ts` SHALL run
it in the checkout after a land that moved the default branch, after the
worktree cleanup, and so after the push when `landAndPublish` lands. It SHALL
run through `runVerificationCommand` with no `OSQ_CHANGE`, in ADR 007's
`prepare` role environment, bounded by `timeouts.verifyTimeoutSeconds`, after
calling the progress callback with `Running after-land command: <command>`.
It SHALL NOT run when the land refuses or stops, and SHALL NOT run when
`vcs.afterLand` is unset; such a land prints and returns exactly what it does
today.

When the command exits 0, the land SHALL append `After-land command passed:
<command>` to its lines and exit zero. When it fails or times out, the land
SHALL stay on the default branch, append `After-land command failed:
<command>`, the last `limits.cardOutputLines` lines of its output, and `run
osq land <id> again to retry it`, and exit one. `LandResult` SHALL say whether
the command ran and passed.

A failure SHALL be recorded in `after-land.json` in the project's watch state
directory, `watchStateDir` from `src/core/run/watch-state.ts`, as `{ change,
command, exitCode, failedAt }` with `change` the folder name. A passing run
SHALL remove that file. When `osq land <id>` finds the change already landed
and the file names that change, it SHALL run the command again the same way
before its cleanup lines; otherwise an already landed change SHALL run nothing.
`landChange` SHALL take an injectable `home` for the watch state directory.

#### Scenario: Passing after-land command
- **WHEN** `vcs.afterLand` is `node build.cjs`, which writes `built.txt` and exits 0, and `osq land 001` lands an archived change
- **THEN** the land exits zero, `built.txt` exists in the checkout, stderr holds `Running after-land command: node build.cjs`, the lines end with `After-land command passed: node build.cjs`, and no `after-land.json` exists

#### Scenario: Failing after-land command
- **WHEN** `vcs.afterLand` is `node build.cjs`, which prints `boom` and exits 1, and `osq land 001` lands an archived change
- **THEN** the default branch holds the land commit, the land exits one, its lines hold `After-land command failed: node build.cjs`, `boom` and `run osq land 001 again to retry it`, and `after-land.json` names `001-<words>`, `node build.cjs` and exit code 1

#### Scenario: Retry after a failure
- **WHEN** the failing land above is followed by `osq land 001` with `node build.cjs` now exiting 0
- **THEN** the command runs again, the land exits zero with `After-land command passed: node build.cjs`, and `after-land.json` is gone

#### Scenario: Already landed without a failure
- **WHEN** `001` has landed, no `after-land.json` exists, and `osq land 001` runs again
- **THEN** the command does not run and the land prints what it printed before this change

#### Scenario: Refused land runs nothing
- **WHEN** `vcs.afterLand` is set and `osq land 001` refuses because the checkout is on branch `feature`
- **THEN** the command does not run

#### Scenario: No command configured
- **WHEN** `vcs.afterLand` is unset and `osq land 001` lands
- **THEN** its lines and exit code are what they were before this change

### Requirement: Land stops recover to a landed change
An archived change whose `osq land` stopped with `sync_conflict` or
`sync_verify_red` SHALL land once a planner revises its plan in the worktree's
archive folder, a human runs `osq approve <id>`, and the watcher runs it
again, with no git command run by hand. The scenarios below are proven end
to end in a temporary git repository with a fake executor, through
`approveCommand`, `landCommand` and `runWatcherOnce`, each starting from the
stopped land and ending with `osq land <id>` exiting 0.

#### Scenario: Conflict at land steered
- **WHEN** an archived one-task change and the default branch both changed the same line of `src/one.txt`, `osq land <id>` runs twice, a planner edits `tasks/1.md` in the worktree's archive folder, a human runs `osq approve <id>`, `osq watch --once` runs, and the human runs `osq land <id>`
- **THEN** the first land exits 1, the second exits non-zero without landing, `osq approve` prints `Restarted from main`, task 1 spawns again, and the last land exits 0 with the restarted attempt's `src/one.txt` on the default branch

#### Scenario: Red verify at land steered
- **WHEN** the default branch adds `src/two.txt` holding `bad`, which makes an archived one-task change's `verify` exit 1 on the merged tree, `osq land <id>` runs, a planner adds task 2 with scope `src/two.txt` in the worktree's archive folder, a human runs `osq approve <id>`, `osq watch --once` runs, and the human runs `osq land <id>`
- **THEN** the first land exits 1, `osq approve` prints `Merged main into osq/<folder>` and `Continues from task 2`, task 1 does not spawn again, task 2 spawns, and the last land exits 0 with task 2's `src/two.txt` on the default branch

### Requirement: Vcs line endings read
The `Vcs` port SHALL also offer `lineEndings()`, a read bounded by
`timeouts.gitSeconds` like every read, that returns one entry per tracked
file, in `git ls-files` order, with the file's `path` relative to the project
root and its `index` line ending: the value `git ls-files --eol` prints after
`i/`, which is `lf`, `crlf`, `mixed`, `none`, `-text`, or empty. `GitVcs`
SHALL read it with `git ls-files --eol -z`, and SHALL return an empty list,
not fail, when git cannot list the files. `NoVcs` SHALL return an empty list.

#### Scenario: Index line endings of a temporary repository
- **WHEN** a temporary repository with `core.autocrlf` false stages only the files below
- **THEN** `lineEndings()` returns exactly these entries, in this order:

| File | Content | Index |
|---|---|---|
| `bin.dat` | bytes `00 01 0d 0a` | `-text` |
| `lf.txt` | `ok\n` | `lf` |
| `mix.txt` | `a\nb\r\n` | `mixed` |
| `win.txt` | `a\r\nb\r\n` | `crlf` |

#### Scenario: Line endings without git
- **WHEN** `NoVcs` is asked for `lineEndings()`
- **THEN** it returns an empty list

### Requirement: Tree record
The `GitVcs` that `selectVcs` returns SHALL append one line to the tree
record after each of these writes succeeds: `worktreeAdd` as `worktree-add`,
`worktreeRemove` as `worktree-remove`, `worktreePrune` as `worktree-prune`,
`commit` as `commit`, and a `fastForward` that returns `done` as
`fast-forward`. A write that fails, or a `fastForward` that returns
`blocked`, SHALL append nothing. The line SHALL be
`{"at":"<ISO time>","op":"<op>","root":"<tree root>"}` and a newline, where
the root is the project root the `GitVcs` was selected for.

The tree record SHALL be `osq-trees.jsonl` in the directory that
`git rev-parse --git-common-dir` prints, resolved against that root, so a
write from a linked worktree and one from the checkout append to the same
file. The record path SHALL be resolved at most once per `GitVcs`, at its
first recorded write. A failure to resolve or append SHALL be ignored, and
the write SHALL return what it returned before. Nothing in osq SHALL read the
record's contents; watchers only watch it, and deleting it changes nothing
but how soon they notice.

`treeRecordPath(projectRoot, config)` in `src/core/vcs/tree-record.ts`
SHALL return the tree record's absolute path when `vcs.enabled` is true and
git prints the common directory, and null otherwise, without running git
when `vcs.enabled` is not true.

#### Scenario: Worktree add from the checkout
- **WHEN** `worktreeAdd` runs through `selectVcs` on a temporary repository's checkout
- **THEN** `.git/osq-trees.jsonl` holds one line whose `op` is `worktree-add` and whose `root` is the checkout

#### Scenario: Commit in a linked worktree
- **WHEN** `commit` runs through `selectVcs` on a linked worktree of that repository
- **THEN** the checkout's `.git/osq-trees.jsonl` gains one line whose `op` is `commit` and whose `root` is the worktree, and the worktree holds no `osq-trees.jsonl`

#### Scenario: Failed commit records nothing
- **WHEN** a `pre-commit` hook exits 1 and `commit` fails
- **THEN** `.git/osq-trees.jsonl` gains no line

#### Scenario: Unwritable record
- **WHEN** `.git/osq-trees.jsonl` is a directory and `commit` runs
- **THEN** `commit` returns the new commit and HEAD is that commit

#### Scenario: Record path
- **WHEN** `treeRecordPath` runs on each project below
- **THEN** it returns the path in the table

| project | `vcs.enabled` | result |
| --- | --- | --- |
| a temporary repository's checkout | true | `<checkout>/.git/osq-trees.jsonl` |
| a linked worktree of that repository | true | `<checkout>/.git/osq-trees.jsonl` |
| that checkout | false | null |
| a temporary folder outside any repository | true | null |

### Requirement: Manual edit keeping
`keepManualEdits` in `src/core/vcs/manual-edits.ts` SHALL keep the checkout's
uncommitted edits as one manual change with the human's comment. Without named
paths it keeps every uncommitted status entry that is not untracked; with
named paths, the entries each names exactly or as a folder prefix, untracked
ones included. It never keeps an entry under `<openspecRoot>/changes/`. It
SHALL refuse, writing nothing, with the first message that applies:

| when | message |
| --- | --- |
| `vcs.manualEdits` is `block` | `vcs.manualEdits is "block" in osq.config.ts; plan a change for these edits instead` |
| `vcs.enabled` is off or git is unavailable | `osq manual needs vcs.enabled and a git checkout` |
| the trimmed comment is empty | `osq manual needs a comment: osq manual "<why>"` |
| a named path is under the changes folder | `<path> belongs to a change; osq manual keeps edits outside openspec/changes` |
| a named path names no uncommitted entry | `<path> has no uncommitted edits` |
| nothing is left to keep | `nothing to keep: the checkout has no uncommitted edits outside openspec/changes` |

#### Scenario: Named untracked file
- **WHEN** the checkout has an edited tracked `osq.config.ts` and an untracked `notes.txt`, and `keepManualEdits` runs with the comment `add notes` and the path `notes.txt`
- **THEN** the new commit holds `notes.txt` and the record, and `osq.config.ts` is still modified and uncommitted

#### Scenario: Change folders are never kept
- **WHEN** the only uncommitted entry is the untracked folder `openspec/changes/005-draft/`, and `keepManualEdits` runs with the comment `tidy`
- **THEN** it fails with `nothing to keep: the checkout has no uncommitted edits outside openspec/changes` and HEAD is unchanged

#### Scenario: Manual edit refusals
- **WHEN** the checkout has an edited tracked `osq.config.ts` and `keepManualEdits` runs as the row says
- **THEN** it fails with the row's message, HEAD is unchanged, and no record exists

| run | message |
| --- | --- |
| config sets `vcs.manualEdits: 'block'`, comment `x` | `vcs.manualEdits is "block" in osq.config.ts; plan a change for these edits instead` |
| comment `   ` | `osq manual needs a comment: osq manual "<why>"` |
| comment `x`, path `openspec/changes/005-draft/proposal.md` | `openspec/changes/005-draft/proposal.md belongs to a change; osq manual keeps edits outside openspec/changes` |
| comment `x`, path `src/none.ts` | `src/none.ts has no uncommitted edits` |

### Requirement: Manual edit commit
Once nothing refuses, `keepManualEdits` SHALL write the record "Manual edit
record" describes and commit the kept paths, each kept rename's source, and
the record together through `vcs.commit` on the checkout's current branch. The
subject SHALL be `osq: manual <first comment line>`, with the other comment
lines as the body, authored as `<user.name> <<user.email>>` from git config,
or `vcs.author` when either is unset. A failed commit SHALL remove the record.
It SHALL return `Kept <paths> as <short commit>` and, when untracked entries
were left out, `Left out untracked: <paths>; name them to keep them`, paths
sorted and joined with `, `.

#### Scenario: Keep tracked edits
- **WHEN** the checkout has an edited tracked `osq.config.ts` and an untracked `notes.txt`, and `keepManualEdits` runs with the comment `raise the verify timeout`
- **THEN** HEAD is one new commit with subject `osq: manual raise the verify timeout` holding `osq.config.ts` and the record, `notes.txt` is still untracked, and the lines are `Kept osq.config.ts as <short commit>` and `Left out untracked: notes.txt; name them to keep them`

### Requirement: Manual edit record
Each kept edit SHALL leave one file `<openspecRoot>/manual/<stamp>.md`, where
`<stamp>` is the keep time in ISO-8601 UTC with every `:` and `.` replaced by
`-`. Its YAML frontmatter SHALL hold `kept_at`, that time in ISO-8601 UTC;
`paths`, the kept paths and rename sources, sorted; and `capabilities`, the
sorted living capabilities whose Code ownership covers a kept path, by
`readCapabilityOwnership` and `ownerCapabilities`. The trimmed comment SHALL
follow as the body. `readManualEditRecords(projectRoot, config)` in
`src/core/vcs/manual-records.ts` SHALL return every record, in `kept_at`
order, leaving out a file without a string `kept_at` or a `paths` list.

#### Scenario: Record of a kept edit
- **WHEN** `keepManualEdits` keeps `osq.config.ts` at `2026-10-15T20:01:02.123Z` with the comment `raise the verify timeout`, and the living `cli-foundation` spec's Code ownership covers `osq.config.ts`
- **THEN** `openspec/manual/2026-10-15T20-01-02-123Z.md` holds `kept_at: 2026-10-15T20:01:02.123Z`, `paths: [osq.config.ts]`, `capabilities: [cli-foundation]` and the body `raise the verify timeout`, and `readManualEditRecords` returns it

#### Scenario: Edit no capability owns
- **WHEN** `keepManualEdits` keeps only `notes/todo.txt`, which no Code ownership covers
- **THEN** the record's `capabilities` is empty

### Requirement: Patch names raw paths
The diff `patch` returns SHALL name every path as raw UTF-8, never quoted with
octal escapes, whatever the repository's `core.quotepath` setting is.

#### Scenario: Patch with a non-ASCII path
- **WHEN** a repository with `core.quotepath` set to true has an untracked file `a-😀.md` and `patch()` runs
- **THEN** the diff holds the line `diff --git a/a-😀.md b/a-😀.md`, holds no `\360`, and applying it to a clean copy creates `a-😀.md` with the same content

### Requirement: Land refuses a failed archive commit
Before it checks that the change's worktree is clean, `osq land <id>`
SHALL refuse an archived change whose `.run/regressed/change.md`, in its
own worktree, has reason `commit_failed`, with the error
`<folder>'s archive commit failed; fix the cause, then run osq retry <id> change`,
and change nothing.

#### Scenario: Land on a failed archive commit
- **WHEN** change 002, folder `002-orders`, archived in its worktree with the move uncommitted and `.run/regressed/change.md` with reason `commit_failed`, and a human runs `osq land 002`
- **THEN** it exits 1 and prints `002-orders's archive commit failed; fix the cause, then run osq retry 002 change`, not the list of uncommitted paths, and the default branch and the worktree are unchanged

### Requirement: Git timeout message
When `GitVcs` ends a git command at its time limit, the command's error
output SHALL end with `git <args> timed out after <n>s`, where `<args>` are
the command's arguments joined by spaces and `<n>` is the limit in seconds
as configured, so a write that fails on its time limit names it.

#### Scenario: Prune past its time limit
- **WHEN** `worktreePrune` runs with `timeouts.gitSeconds` set to `0.1` and a git binary that sleeps 5 seconds on `worktree prune`
- **THEN** it fails with an error whose message holds `git worktree prune timed out after 0.1s`

### Requirement: Worktree removal time limit
`GitVcs.worktreeRemove` SHALL run `git worktree remove <path>` bounded by
`timeouts.gitWorktreeRemoveSeconds`, or by
`DEFAULT_GIT_WORKTREE_REMOVE_SECONDS` when that key is unset, and never by
`timeouts.gitSeconds`, so removing a worktree that holds a large build folder
is not cut off halfway. At that limit it SHALL fail as "Git timeout message"
says. Every other git command keeps its own bound.

#### Scenario: Worktree removal under its own limit
- **WHEN** `worktreeRemove` runs on a linked worktree with a git binary that sleeps 1 second on `worktree remove` and then runs it, and the timeouts below
- **THEN** it does what the row says:

| `gitSeconds` | `gitWorktreeRemoveSeconds` | Outcome |
|---|---|---|
| `0.1` | unset | the worktree is removed |
| `0.1` | `5` | the worktree is removed |
| unset | `0.1` | it fails with an error whose message holds `git worktree remove <path> timed out after 0.1s` |

### Requirement: Sync taking the default branch's version
`syncWithDefaultBranch` SHALL take an optional `takeDefault` list of paths,
as Rust's `sync_change_taking_default` does. After the merge of step 2 of
"Default branch sync" and before it decides whether the conflicts stop the
sync, it SHALL resolve each conflicted path that `takeDefault` lists to the
default branch's version: write the file in the worktree with the text
`vcs.show` gives for the default branch and that path, or remove it when the
default branch has none, and stage it. A resolved path SHALL no longer count
as conflicted: the conflict stop, its message, and every later step see only
the other conflicted paths, in the merge's order. A listed path that does not
conflict SHALL be left as the merge left it. A stop SHALL undo the resolution
with the rest of the merge. The `SyncStop` of a conflict SHALL carry the
paths its message names, in that order, as `conflicts`; every other stop
carries none.

#### Scenario: Conflicts resolved to the default branch
- **WHEN** `syncWithDefaultBranch` runs with `skipVerify` and the row's `takeDefault` on an archived change in a worktree whose branch wrote `src/one.txt` and `src/two.txt` with `two\n`, after the default branch gained a commit as the row says, where both files held `one\n` when the branch was cut
- **THEN** the result is the row's, with no merge in progress:

| Default branch's commit | `takeDefault` | Result |
|---|---|---|
| writes `src/one.txt` with `main\n` | `src/one.txt` | merged; the sync commit holds `src/one.txt` with `main\n` and `src/two.txt` with `two\n` |
| removes `src/one.txt` | `src/one.txt` | merged; the sync commit holds no `src/one.txt` |
| writes `src/one.txt` with `main\n` | `src/other.txt` | a `sync_conflict` stop whose `conflicts` are `src/one.txt`, and the worktree's HEAD unchanged |
| writes `src/one.txt` and `src/two.txt` with `main\n` | `src/one.txt` | a `sync_conflict` stop whose message names only `src/two.txt` and whose `conflicts` are `src/two.txt` |
| writes `src/one.txt` and `src/two.txt` with `main\n` | `src/one.txt`, `src/two.txt` | merged; the sync commit holds both files with `main\n` |

### Requirement: Vcs trial merge
The `Vcs` port SHALL also offer `commitOf(ref)` and `trialMerge(ours,
theirs)`, and neither SHALL write to any branch, ref, index or worktree.
`commitOf(ref)` SHALL return the commit `ref` names, or null when no commit
has that name. `trialMerge(ours, theirs)` SHALL return the paths, relative to
the project root, sorted and each listed once, that `git merge` of `theirs`
into `ours` would leave conflicted, and an empty list when it would merge
cleanly or the two share no commit. `GitVcs` SHALL choose the form from git's
version, read once from `git --version` per `GitVcs` and passed to
`trialMergeForm(versionText)` in `src/core/vcs/git-vcs-trial.ts`, which SHALL
return `write-tree` for git 2.38 or later and `older` for any other text:

- `write-tree`: it SHALL run `git merge-tree --write-tree --name-only
  --no-messages -z <ours> <theirs>`. Exit 0 SHALL mean no conflict. Exit 1
  SHALL mean the conflicted paths, which are the NUL-separated entries after
  the first, the tree id.
- `older`: it SHALL take the base from `git merge-base <ours> <theirs>`, and
  an empty list when there is none, then run `git merge-tree <base> <ours>
  <theirs>`. A path SHALL count as conflicted when its section holds a line
  starting `+<<<<<<< .our`, or when the section's header starts `removed in`,
  which git prints only when the other side changed the file.

Any other exit code SHALL fail with git's output. Under `NoVcs`, `commitOf`
SHALL return null and `trialMerge` SHALL fail naming the reason git is off.

#### Scenario: Clean trial merge
- **WHEN** branch `side` changes the last line of `a.txt`, `main` changes its first line, and `trialMerge('main', 'side')` runs
- **THEN** it returns an empty list, and HEAD, the index digest, `status` and the branch tips are as they were

#### Scenario: Conflicted trial merge
- **WHEN** `main` and `side` both change the second line of `a.txt` and both add `added.txt` with different contents, and `trialMerge('main', 'side')` runs
- **THEN** it returns `['a.txt', 'added.txt']`, and HEAD, the index digest, `status` and the branch tips are as they were

#### Scenario: Removed on one side and changed on the other
- **WHEN** `side` removes `keep.txt`, `main` changes it, and `trialMerge('main', 'side')` runs
- **THEN** it returns `['keep.txt']`

#### Scenario: Form by git version
- **WHEN** `trialMergeForm` reads each row's version text
- **THEN** it returns the row's form

| Version text | Form |
|---|---|
| `git version 2.34.1` | `older` |
| `git version 2.37.9` | `older` |
| `git version 2.38.0` | `write-tree` |
| `git version 2.43.0.windows.1` | `write-tree` |
| `git version 3.0.0` | `write-tree` |
| `not git` | `older` |

#### Scenario: Newer git runs the write-tree form
- **WHEN** a `GitVcs` whose binary prints `git version 2.40.0` for `--version`, records its other arguments, and answers `git merge-tree` with exit 1 and `<tree>\0src/a.txt\0src/b.txt\0` runs `trialMerge('osq/001-a', 'main')`
- **THEN** it returns `['src/a.txt', 'src/b.txt']`, and the recorded `merge-tree` arguments are `--write-tree --name-only --no-messages -z osq/001-a main`

#### Scenario: Commit of a ref
- **WHEN** a temporary repository has branch `side`
- **THEN** `commitOf('side')` returns `side`'s tip, `commitOf('missing')` returns null, and `NoVcs` returns null

### Requirement: Trial conflict of a running change
`findTrialConflict(projectRoot, config, change, vcs)` in
`src/core/vcs/trial-merge.ts` SHALL report the first conflict a running
change's branch `osq/<folder>` would meet, writing nothing. It SHALL return
null when `commitOf` finds no tip for that branch. It SHALL then compare the
branch, in this order, with:

1. The default branch, unless `awaitedDependencies` lists any entry for the
   change, because a stacked dependent's branch holds its dependency's
   archive until the dependency lands.
2. Each change `findLandCandidates` returns that archived in an osq worktree,
   in the order of their `archived` events as `readLandedAt` reads them, that
   writes a delta for a capability this change also writes, and that this
   change's `.run/stacked-on` does not name.

A side whose tip `commitOf` cannot read, or whose tip is an ancestor of the
change's tip, SHALL be skipped. For every other side it SHALL call
`trialMerge` with the change's branch and the side's branch, and count only
the paths `blockedConflicts` keeps: a conflict under the living specs
directory, under the archive directory, or at a lock file that
`lockRebuildCommand` gives a command for does not count, because the sync and
land rebuild those. The first side with a counted path SHALL be returned as
`{ side, kind, paths }`, where `side` is the default branch's name or the
other change's folder, `kind` is `default-branch` or `change`, and `paths`
are the counted paths; null when no side has one.

It SHALL keep, for the life of the process, the last pair of tips it merged
for each change and side and the counted paths that pair gave, and SHALL not
call `trialMerge` again for that change and side while both tips are
unchanged. Losing that memory costs only one more trial merge.

#### Scenario: Conflict with the default branch
- **WHEN** change `002`'s branch and the default branch both changed the same line of `src/app.txt` after `002` was cut
- **THEN** `findTrialConflict` returns `{ side: 'main', kind: 'default-branch', paths: ['src/app.txt'] }`, and the worktree's HEAD and status and every branch tip are as they were

#### Scenario: Conflict with an earlier archived change
- **WHEN** `001` archived in its worktree and has not landed, `001` and the running `002` both write capability `orders` and both changed the same line of `src/app.txt`, and the default branch has not moved
- **THEN** `findTrialConflict` for `002` returns `{ side: '001-<words>', kind: 'change', paths: ['src/app.txt'] }`

#### Scenario: Conflicts osq rebuilds do not count
- **WHEN** `002`'s branch conflicts with the side only at the row's path
- **THEN** `findTrialConflict` for `002` returns null

| Side | Path |
|---|---|
| the default branch | `openspec/specs/orders/spec.md` |
| the default branch | `Cargo.lock` |
| an earlier archived change `001` | `openspec/specs/orders/spec.md` |
| an earlier archived change `001` | `openspec/changes/archive/001-<words>/.run/events/change.jsonl` |

#### Scenario: Sides left out
- **WHEN** `002` changed the same line of `src/app.txt` as the row's side, and the row holds
- **THEN** `findTrialConflict` for `002` returns null

| Row |
|---|
| the side is `001`, archived and not landed, which writes only capability `billing` while `002` writes only `orders` |
| the side is `001`, archived and not landed, and `002`'s `.run/stacked-on` names `001` |
| the side is the default branch, and `awaitedDependencies` lists an entry for `002` |

#### Scenario: Unchanged tips do not merge again
- **WHEN** `findTrialConflict` runs twice for `002` with a `Vcs` that counts `trialMerge` calls, the default branch has moved without a conflict, and no branch moves between the runs, then the default branch gains one more commit and it runs a third time
- **THEN** the first run calls `trialMerge` once, the second calls it no time, and the third calls it once

### Requirement: Trial merge form in doctor
With `GitVcs` selected, the `git` line of `osq doctor` SHALL pass with git's
version followed by `; trial merges use git merge-tree --write-tree` when
`trialMergeForm` of that version is `write-tree`, and by `; trial merges use
the older git merge-tree form` otherwise.

#### Scenario: Doctor names the form
- **WHEN** doctor runs at the top level of a git repository
- **THEN** its git line starts `[ok] git: git version `, and ends `; trial merges use git merge-tree --write-tree` when `trialMergeForm` of git's version is `write-tree`, and `; trial merges use the older git merge-tree form` otherwise

### Requirement: Commit of missing paths and refused commits
`GitVcs`'s `commit` SHALL run `git add` only for the given paths that exist
in the working tree, so a path git knows only from HEAD or the index, such
as a staged rename's source or a deleted file, is committed by `commit
--only` alone. Before that `add` it SHALL keep a copy of the index file,
which `rev-parse --git-path index` names, and when the `add` or the commit
fails it SHALL put that file back byte for byte, or remove it when there was
none, before failing with git's output, so a refused commit leaves the index
as it was. With no paths it commits the index as before. rust-vcs "Commit
writes" behaves the same.

#### Scenario: Commit keeps a staged rename
- **WHEN** `commit(['gone.txt', 'new.txt', 'old.txt', 'record.md'], 'keep', author)` runs in a temporary repository whose commit `base` holds `old.txt` and `gone.txt`, after `git mv old.txt new.txt`, `gone.txt` deleted from the folder and an untracked `record.md` written
- **THEN** HEAD is one new commit on `base` whose tree holds `new.txt` with `old.txt`'s content and `record.md`, and neither `old.txt` nor `gone.txt`, and `status` is empty

#### Scenario: Refused commit restores the index
- **WHEN** a temporary repository's commit `base` holds `a.txt` and `b.txt`, `a.txt` is edited and not staged, `b.txt` is edited and staged, `c.txt` is untracked, a `pre-commit` hook exits 1, and `commit(['a.txt', 'c.txt'], 'keep', author)` runs
- **THEN** it fails, HEAD is `base`, `indexDigest` equals its value before the call, and `status` gives ` M a.txt`, `M  b.txt` and `?? c.txt`

### Requirement: Sync on request with steering stops
`syncChange(projectRoot, config, id, progress, home)` in
`src/core/vcs/sync-change.ts` SHALL find the change the id matches, as
`matchesFolder` does, among the active and archived changes of the osq
worktree trees `listChanges` reports. `home` is optional and defaults to the
user's home folder, as `readWatchState` takes it. It SHALL refuse, writing
nothing, in this order:

- With `vcs.enabled` off or `NoVcs` selected: `osq sync needs vcs.enabled and
  git`.
- When no such change exists: `No change "<id>" runs in an osq worktree`.
- When `readWatchState(projectRoot, home)` reports a live service or watcher
  record: `a watcher runs for this project (pid <pid>); it syncs <folder>
  before the change's next attempt, or stop it and run osq sync <id> again`,
  where `<pid>` is the service's pid when a service record is live and the
  watcher's pid otherwise, as the status watcher line names it.
- When `deriveSpecState` reports a task of the change as running: `<folder>
  has a task running; run osq sync <id> after it ends`.
- When `awaitedDependencies` lists any entry for the change: `<folder> is
  stacked on <folders, comma-separated>, which has not landed; land it first`.
- When the worktree's `status` lists a path outside the change folder's
  `.run/` other than its `tasks.md`: `<worktree> has uncommitted changes:
  <paths>; commit or discard them first`.

It SHALL then run `syncWithDefaultBranch` for the change, passing on its
progress callback, and return `Synced osq/<folder> with <default branch>` when
the sync merged and `osq/<folder> already has <default branch>` when it did
not. When the sync stops for an active change, `syncChange` SHALL append to
the change folder's `.run/events/change.jsonl` a `sync_stopped` event whose
data holds `reason`, the stop's `reason` or `sync_failed` for any other error,
`message`, and `defaultBranch`. When the stop's reason is `sync_conflict`,
`requirement_changed` or `sync_verify_red`, it SHALL then commit the stop on
the change's branch with `recordLandStop`, as `osq land` records one, so the
change carries the steering trigger its message points to and `osq plan <id>`
revises it. For any other stop it SHALL leave that file uncommitted. It SHALL
then throw the stop's message. For an archived change it SHALL append and
commit nothing, because `osq land` records its stops.

#### Scenario: Sync an active change
- **WHEN** a change approved into a worktree has one verified task and the default branch has moved
- **THEN** `syncChange` returns `Synced osq/<folder> with main`, and the branch tip is `osq: <id> sync main`

#### Scenario: Nothing to take in
- **WHEN** the default branch has not moved since approval
- **THEN** `syncChange` returns `osq/<folder> already has main` and the branch tip is unchanged

#### Scenario: Task running
- **WHEN** a task of the change holds a live lock in `.run/running/`
- **THEN** `syncChange` refuses with `<folder> has a task running; run osq sync <id> after it ends`, and the branch tip is unchanged

#### Scenario: Stacked on an unlanded change
- **WHEN** the change was cut from `001`'s archive commit and `001` has not landed
- **THEN** `syncChange` refuses with `<folder> is stacked on 001-<words>, which has not landed; land it first`

#### Scenario: Steering stop halts the change
- **WHEN** the sync of an active change stops on a code conflict in `src/app.txt`
- **THEN** `syncChange` throws the stop's message, the branch's new tip commits `.run/regressed/change.md` with reason `sync_conflict`, the change's `.run/events/change.jsonl` holds a `sync_stopped` event with reason `sync_conflict` whose message names `src/app.txt` followed by a `regressed` event, the worktree's `status` is empty, and `deriveSteering` gives the change one trigger with target `change` and trigger `conflict`

#### Scenario: Archived change stop leaves the worktree clean
- **WHEN** the sync of an archived change stops on a code conflict
- **THEN** `syncChange` throws the stop's message, and the worktree's `status` is empty

#### Scenario: Watcher running
- **WHEN** the default branch has moved, the change `001-order-flow` has one verified task, and `syncChange(project, config, '001', undefined, home)` runs with the row's records written for the project under a scratch `home`
- **THEN** the row's outcome holds:

| Records under `home` | Outcome |
|---|---|
| a watcher record whose pid is the test's own process | refuses with `a watcher runs for this project (pid <the test's pid>); it syncs 001-order-flow before the change's next attempt, or stop it and run osq sync 001 again`; the branch tip is unchanged and the worktree's `status` is empty |
| a service record whose pid is the test's own process, and a watcher record whose pid is the test's parent process | refuses with the same message naming the test's pid, not its parent's; the branch tip is unchanged and the worktree's `status` is empty |
| a watcher record whose pid is 999999999 | returns `Synced osq/001-order-flow with main` |
| none | returns `Synced osq/001-order-flow with main` |
