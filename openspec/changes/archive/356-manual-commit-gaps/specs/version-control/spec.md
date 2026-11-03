## ADDED Requirements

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
