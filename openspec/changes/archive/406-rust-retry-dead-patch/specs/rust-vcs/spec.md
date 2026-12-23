## ADDED Requirements

### Requirement: Patch apply
The `Vcs` trait SHALL also hold `apply(patch: &str, exclude: &[&str])`,
giving `()`, and `GitVcs` SHALL implement it through "Git command" by
running `apply --whitespace=nowarn`, then `--exclude=<pattern>` for each
of `exclude` in order, then `-`, with `patch` as the standard input. It
writes the patch's changes to the working tree only: the index is left as
it was, and a file the patch adds is left untracked. Git applies the whole
patch or nothing, so a patch that does not fit the tree SHALL be
`VcsError::Failed` with the tree as it was. A pattern is git's: `*`
matches across `/`, so `dir/*` leaves out every path under `dir`. It is
the reverse of `patch`: a tree that `patch(None)` described and that was
then returned to HEAD regains the same changes, except the excluded paths.

#### Scenario: Patch applied with a path left out
- **WHEN** a test runs `apply` with the row's exclude on a repository whose commit holds `a.txt` (`one\n`), with the patch that `patch(None)` gave after `a.txt` was changed to `two\n` and `new/b.txt` (`b\n`) and `skip/deep/c.txt` (`c\n`) were left untracked, and after those changes were undone so the tree was clean
- **THEN** it returns `Ok(())`, `git diff --cached` prints nothing, and `git status --porcelain --untracked-files=all` prints the row's lines:

| Exclude | Status |
|---|---|
| none | ` M a.txt`, `?? new/b.txt`, `?? skip/deep/c.txt` |
| `skip/*` | ` M a.txt`, `?? new/b.txt` |
| `skip/*`, `a.txt` | `?? new/b.txt` |

#### Scenario: Patch that does not fit
- **WHEN** a test runs `apply` with no exclude and the patch of "Patch applied with a path left out", after `a.txt` was changed to `three\n`
- **THEN** it returns `VcsError::Failed`, `a.txt` holds `three\n`, and `new/b.txt` does not exist
