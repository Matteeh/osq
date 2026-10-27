## ADDED Requirements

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
