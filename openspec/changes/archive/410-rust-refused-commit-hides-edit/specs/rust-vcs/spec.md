## MODIFIED Requirements

### Requirement: Commit writes
The `Vcs` trait SHALL also hold the index and commit writes below, and
`GitVcs` SHALL implement them with the git arguments and author handling
of TypeScript's `GitVcs`, through "Git command", with the words of
"Branch and worktree writes". Each takes `&self`; `paths` is `&[&str]`.

- `stage(paths)` gives `()`: nothing runs when `paths` is empty; otherwise
  `add -A -- <paths>`, which stages exactly those paths, deletions
  included. `VcsError::Failed` when it fails.
- `commit(paths, message, author)` gives `String`, the new commit. When
  `paths` is not empty it first reads the index's path with `rev-parse
  --git-path index`, resolved against the root, and keeps a copy of that
  file's bytes and its modification time, none when it is missing; then runs `add -- <paths>` for
  the paths whose `symlink_metadata` under the root succeeds, when there
  are any, so a path git knows only from HEAD or the index, such as a
  staged rename's source or a deleted file, is left to `--only`. It then
  runs `commit --author=<author> -F -`, followed by `--only -- <paths>`
  with every path when `paths` is not empty, with `message` as standard
  input, never as an argument, so it commits only those paths and leaves
  anything else staged as it was, or with no paths commits the index as it
  stands. When the `add` or the `commit` fails, it writes the kept bytes
  back to the index's path and then sets the file's modification time to
  the kept one, or removes that file when there were none, before it
  fails, so the index is as it was before `commit` ran. The time matters
  because git reads a file's content only when the index is not newer than
  the time it recorded for that file, so a newer index can hide an edit. The
  answer is the trimmed output of `rev-parse --verify HEAD`.
  `VcsError::Failed` when any command fails.
- `commit_tree(source, parent, message, author, extra_parents)` gives
  `String`, the new commit, with `extra_parents` a `&[&str]`. It reads
  `config --type=bool --get commit.gpgSign`, then runs `commit-tree
  <source>^{tree} -p <parent>`, then `-p <extra>` for each entry of
  `extra_parents` in order, then `-F -`, then `-S` when that config read
  succeeded with the trimmed output `true`, because `commit-tree` ignores
  that setting. `message` is its standard input, and it sets
  `GIT_AUTHOR_NAME` and `GIT_AUTHOR_EMAIL` to the name and email of
  `author`. The answer is its trimmed output. It changes no ref, the index
  or the working tree. `VcsError::Failed` when `commit-tree` fails.
- `author` splits as TypeScript's `parseAuthor` does: when it ends with `>`
  and holds a `<`, the name is what comes before its first `<` without
  trailing whitespace and the email is what lies between that `<` and the
  final `>`; otherwise the name is the whole of `author` and the email is
  empty.

The tests' `GitVcs` also gets `GIT_AUTHOR_DATE`, `GIT_COMMITTER_NAME`,
`GIT_COMMITTER_EMAIL` and `GIT_COMMITTER_DATE` through `with_env`. "The
author" of a commit is the name and email `git log -1 --format=%an%n%ae`
prints for it, "its parents" are the commits `git rev-list --parents -n 1`
names after it, in order, and "the author `Osq Bot`" is `Osq Bot <bot@example.com>`.

#### Scenario: Stage and commit on a repository
- **WHEN** the steps below run in order on a repository made with `git init -b main`, holding a commit `base` with `a.txt` (`one\n`), `gone.txt` (`g\n`) and `other.txt` (`o\n`), and then, not committed, `two\n` appended to `a.txt` and to `other.txt` and `gone.txt` deleted from the folder
- **THEN** each step returns the row's answer, and the repository is then as the row says:

| Step | Answer | Then |
|---|---|---|
| `stage(&["a.txt", "gone.txt"])` | `Ok(())` | `status()` gives (`M `, `a.txt`, `None`), (`D `, `gone.txt`, `None`), (` M`, `other.txt`, `None`) |
| `stage(&[])` | `Ok(())` | `status()` gives the same three entries |
| `stage(&["missing.txt"])` | refused with `did not match any files` | `status()` gives the same three entries |
| `commit(&["other.txt"], "first\n\nOsq-Change: 245\n", "Osq Bot <bot@example.com>")` | the commit `HEAD` names | `status()` gives (`M `, `a.txt`, `None`), (`D `, `gone.txt`, `None`); the commit's subject is `first`, `trailer_values("HEAD~1", "HEAD", "Osq-Change")` gives `245`, and its author is `Osq Bot`, `bot@example.com` |
| `commit(&[], "second\n", "Osq Bot <bot@example.com>")` | the commit `HEAD` names | `status()` gives none, and `diff_stat("HEAD~1", "HEAD", &[])` gives `files` 2, `added` 1, `removed` 1 |
| `commit(&[], "empty\n", "Osq Bot <bot@example.com>")` | refused with `nothing to commit`, with `command` `git -c core.quotepath=false commit --author=Osq Bot <bot@example.com> -F -` | `HEAD` names the commit of the step before |
| `commit(&["a.txt"], "same\n", "Osq Bot <bot@example.com>")` | refused with `nothing`, with `command` `git -c core.quotepath=false commit --author=Osq Bot <bot@example.com> -F - --only -- a.txt` | `HEAD` names the same commit |

#### Scenario: Commit from a tree
- **WHEN** each write below runs on a repository made with `git init -b main`, holding a commit `base` with `a.txt` (`one\n`), a branch `feature` from `base` with a commit adding `f.txt` (`f\n`), and a branch `other` from `base` with a commit adding `o.txt` (`o\n`), with `main` checked out and nothing uncommitted
- **THEN** each write returns the row's answer, and `main`, `feature`, `other` and `HEAD` name the commits they named before and `status()` gives none:

| Write | Answer |
|---|---|
| `commit_tree("feature", "main", "bridge\n", "Osq Bot <bot@example.com>", &[])` | a commit whose tree is `feature`'s tree, whose parents are the commit `base`, whose subject is `bridge` and whose author is `Osq Bot`, `bot@example.com` |
| `commit_tree("feature", "main", "bridge\n", "Osq Bot <bot@example.com>", &["feature", "other"])` | a commit whose parents are the commit `base`, then `feature`'s commit, then `other`'s commit |
| `commit_tree("feature", "main", "bridge\n", "Osq Bot<bot@example.com>", &[])` | a commit whose author is `Osq Bot`, `bot@example.com` |
| `commit_tree("feature", "main", "bridge\n", "Osq Bot", &[])` | a commit whose author is `Osq Bot` with an empty email |
| `commit_tree("feature", "main", "bridge\n", "<x@example.com>", &[])` | refused with `empty ident name` |

#### Scenario: Commit from a tree that git is set to sign
- **WHEN** `commit_tree("feature", "main", "signed\n", "Osq Bot <bot@example.com>", &["other"])` runs on the repository of "Commit from a tree" after `git config commit.gpgSign true` and `git config gpg.program osq-missing-gpg` set its own config
- **THEN** it is refused with `gpg failed to sign the data`, with `command` `git -c core.quotepath=false commit-tree feature^{tree} -p main -p other -F - -S`, and `main` names the commit it named before

#### Scenario: Commit writes with a program that cannot start
- **WHEN** a `GitVcs` whose program is `/nonexistent/osq-missing-git` runs each write below
- **THEN** it gives the row's answer, a `VcsError::Spawn` whose source's kind is `NotFound` wherever the row names a command:

| Write | Answer |
|---|---|
| `stage(&[])` | `Ok(())` |
| `stage(&["a.txt"])` | `/nonexistent/osq-missing-git -c core.quotepath=false add -A -- a.txt` |
| `commit(&["a.txt"], "m\n", "Osq Bot <bot@example.com>")` | `/nonexistent/osq-missing-git -c core.quotepath=false rev-parse --git-path index` |
| `commit(&[], "m\n", "Osq Bot <bot@example.com>")` | `/nonexistent/osq-missing-git -c core.quotepath=false commit --author=Osq Bot <bot@example.com> -F -` |
| `commit_tree("feature", "main", "m\n", "Osq Bot <bot@example.com>", &[])` | `/nonexistent/osq-missing-git -c core.quotepath=false config --type=bool --get commit.gpgSign` |

#### Scenario: Commit keeps a staged rename
- **WHEN** `commit(&["gone.txt", "new.txt", "old.txt", "record.md"], "keep\n", "Osq Bot <bot@example.com>")` runs on a repository made with `git init -b main`, holding a commit `base` with `old.txt` (`a\n`) and `gone.txt` (`g\n`), after `git mv old.txt new.txt`, `gone.txt` deleted from the folder and an untracked `record.md` (`r\n`) written
- **THEN** it returns the commit `HEAD` names, whose parent is `base` and whose tree holds `new.txt` (`a\n`) and `record.md` and neither `old.txt` nor `gone.txt`, and `status()` gives none

#### Scenario: Refused commit restores the index
- **WHEN** `commit(&["a.txt", "c.txt"], "keep\n", "Osq Bot <bot@example.com>")` runs on a repository made with `git init -b main`, holding a commit `base` with `a.txt` (`one\n`) and `b.txt` (`b\n`), after `two\n` appended to `a.txt` unstaged, `b2\n` written to `b.txt` and staged, an untracked `c.txt` (`c\n`) written and a `pre-commit` hook `#!/bin/sh\nexit 1\n` installed with mode 755
- **THEN** it is refused, `HEAD` names `base`, the index file's bytes are the bytes it held before the call, and `status()` gives (` M`, `a.txt`, `None`), (`M `, `b.txt`, `None`), (`??`, `c.txt`, `None`)

#### Scenario: Refused commit keeps the index's time
- **WHEN** `commit(&["a.txt"], "keep\n", "Osq Bot <bot@example.com>")` runs on a repository made with `git init -b main`, holding a commit `base` with `a.txt` (`one\n`), after `core.trustctime` was set to `false` in its own config, the modification time of `a.txt` was set to 1700000000.25 seconds after the epoch and `a.txt` was added again, the index file's modification time was set to that same time, `a.txt` was overwritten with `two\n` and given that same time again, and a `pre-commit` hook `#!/bin/sh\nexit 1\n` was installed with mode 755
- **THEN** it is refused, `status()` gives (` M`, `a.txt`, `None`), and the index file's modification time is 1700000000.25 seconds after the epoch
