## MODIFIED Requirements

### Requirement: Trial merge
The `Vcs` trait SHALL offer `commit_of(rev) -> Result<Option<String>,
VcsError>` and `trial_merge(ours, theirs) -> Result<Vec<String>, VcsError>`,
and `GitVcs` SHALL implement both, writing to no branch, ref, index or
worktree. `commit_of` SHALL run `git rev-parse --verify --quiet
<rev>^{commit}` and give the trimmed commit, or `None` on a non-zero exit or
an empty answer. `trial_merge` SHALL give the paths that merging `theirs`
into `ours` would leave conflicted, sorted and each listed once, and an empty
list when it merges cleanly or the two share no commit.

`trial_merge_form(version_text) -> TrialMergeForm` SHALL give `WriteTree`
when the trimmed text starts `git version <major>.<minor>` with a version of
2.38 or later, and `Older` for any other text. A `GitVcs` SHALL read
`git --version` at most once, on its first `trial_merge`, and use that form
for every later call:

- `WriteTree`: `git merge-tree --write-tree --name-only --no-messages -z
  <ours> <theirs>`. Exit 0 means no conflict; exit 1 means the conflicted
  paths, the NUL-separated entries after the first, the tree id.
- `Older`: every base `git merge-base --all <ours> <theirs>` prints, one a
  line, or an empty list when there is none, then `git merge-tree <base>
  <ours> <theirs>` for each base in that order. A path counts as conflicted
  for a base when its section holds a line starting `+<<<<<<< .our`. In a
  section whose header starts `removed in`, one side removed the file, and
  the path counts only when the other side changed it: when the mode or the
  object id on the section's `base` line differs from the one on its `our` or
  `their` line. The answer is the paths that count for every base, because
  two sides that share more than one base, such as two landed changes,
  conflict for one base on lines another base explains.

Any other exit code SHALL give an error holding git's output, as the other
reads do.

#### Scenario: Trial merges leave the repository alone
- **WHEN** a test runs `trial_merge("main", "side")` with the system git on a scratch repository built for the row, then reads HEAD, the bytes of `.git/index`, `status()` and the tips of `main` and `side`
- **THEN** it gives the row's paths, and HEAD, the index bytes, the status and both tips equal what they were before the call:

| Repository | Paths |
|---|---|
| `side` changes the last line of `a.txt`, `main` changes its first line | none |
| `main` and `side` both change the second line of `a.txt` and both add `added.txt` with different contents | `a.txt`, `added.txt` |
| `side` removes `keep.txt`, `main` changes it | `keep.txt` |
| `side` removes `keep.txt`, `main` changes only `a.txt` | none |
| `main` removes `keep.txt`, `side` changes only `a.txt` | none |
| `side` is an orphan branch with its own `b.txt` | none |

#### Scenario: Removed files in the older form
- **WHEN** a `GitVcs` whose program is the committed fake `tests/fixtures/trial-git.sh`, answering `git version 2.34.1`, one base and an older `merge-tree` output of one section with the row's header, the line `  base   100644 de98 a.txt` and the row's second line, runs `trial_merge("osq/001-a", "main")`
- **THEN** it gives the row's paths:

| Header | Second line | Paths |
|---|---|---|
| `removed in remote` | `  our    100644 de98 a.txt` | none |
| `removed in local` | `  their  100644 de98 a.txt` | none |
| `removed in remote` | `  our    100644 a1b0 a.txt` | `a.txt` |
| `removed in local` | `  their  100644 2983 a.txt` | `a.txt` |
| `removed in remote` | `  our    100755 de98 a.txt` | `a.txt` |

#### Scenario: Form by git version
- **WHEN** `trial_merge_form` reads each row's version text
- **THEN** it gives the row's form:

| Version text | Form |
|---|---|
| `git version 2.34.1` | `Older` |
| `git version 2.37.9` | `Older` |
| `git version 2.38.0` | `WriteTree` |
| `git version 2.43.0.windows.1` | `WriteTree` |
| `git version 3.0.0` | `WriteTree` |
| `not git` | `Older` |

#### Scenario: Both forms through a fake git
- **WHEN** a `GitVcs` whose program is the committed fake `tests/fixtures/trial-git.sh` runs `trial_merge("osq/001-a", "main")` twice, the fake recording each argument list to a file, printing the version from a file for `--version`, answering `merge-tree --write-tree` with exit 1 and `<tree>\0src/a.txt\0src/b.txt\0`, `merge-base` with `base`, and the older `merge-tree` with a section `changed in both` whose lines hold `  our 100644 1111 src/a.txt` and `+<<<<<<< .our`
- **THEN** with the version `git version 2.40.0` both calls give `src/a.txt` and `src/b.txt`, the recorded `merge-tree` arguments are `--write-tree --name-only --no-messages -z osq/001-a main`, and `--version` was recorded once; with `git version 2.34.1` both calls give `src/a.txt`, after `merge-base --all osq/001-a main` and `merge-tree base osq/001-a main`

#### Scenario: Commit of a rev
- **WHEN** a scratch repository has the branch `side`
- **THEN** `commit_of("side")` gives `side`'s tip and `commit_of("missing")` gives `None`

#### Scenario: Trial merge with two bases
- **WHEN** a test runs `trial_merge("main", "side")` with the system git on a scratch repository whose first commit holds `a.txt` and `b.txt`, each `base\n`, whose branch `one` adds a commit writing `one\n` to `a.txt` and whose branch `two` adds a commit writing `two\n` to `b.txt`, both cut from the first commit, whose `main` and `side` each merge `one` and `two` with a merge commit of their own, and where each then commits the row's files
- **THEN** it gives the row's paths:

| `main` commits | `side` commits | Paths |
|---|---|---|
| nothing | `a.txt` holding `side\n`, `b.txt` holding `side\n` | none |
| `a.txt` holding `main\n` | `a.txt` holding `side\n`, `b.txt` holding `side\n` | `a.txt` |
