## MODIFIED Requirements

### Requirement: Pass conflicts
`find_conflicts(root: &Path, config: &Config, changes: &[PassChange], now_ms:
i64) -> Result<Vec<Conflict>, PassError>` in `osq-kernel-loop` SHALL trial-merge
each running change, as ADR 031 section 4 says, writing no branch, index or
worktree; the one object it can write is the unreferenced bridge commit
rust-sync "Trial merge with landed bases" describes. With git off it
SHALL give none. With git on, for each running
change in listing order, which is land order, whose branch `osq/<folder>`
names a commit by rust-vcs `commit_of`, it SHALL call rust-sync
`TrialMerge::conflicts`, on one `TrialMerge` for the root with the config's
`timeouts`, with the change's folder, that branch as `ours` and, as
`theirs`, first the
default branch, as rust-run "Run sync" names it, then the branch of each
running change before it in listing order that names a commit. Each
non-empty result SHALL be a `Conflict` holding the later change's
`folder`, `against`, the other branch's name, and `paths`, the conflicted
paths, since the later change yields.

For each `Conflict`, it SHALL append one line, an `Event::ConflictFound`
with `against` and `paths`, timestamped `now_ms` in the fixed form
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, to the change's
`.run/events/change.jsonl`, unless the last `conflict_found` line of that
file has the same `against` and `paths`, so a conflict that stays is
recorded once. A git error SHALL give `PassError::Vcs`, and a failing
append `PassError::Io` with the file and the error's text.

#### Scenario: Conflicts found by trial merge
- **WHEN** a test builds a git repository whose `main` holds `src/a.txt`, with osq worktrees for running `001-a` and `002-b`, each committing the row's change, and runs `find_conflicts` twice
- **THEN** the conflicts are the row's, each `change.jsonl` gains the row's `conflict_found` lines only on the first run, and HEAD, the index, `git status` and every branch tip are as before:

| `main` after branching | `001-a` commits | `002-b` commits | Conflicts |
|---|---|---|---|
| nothing | `src/b.txt` | `src/c.txt` | none |
| `src/a.txt` holding `main` | `src/a.txt` holding `one` | `src/c.txt` | `001-a` against `main`: `src/a.txt` |
| nothing | `src/a.txt` holding `one` | `src/a.txt` holding `two` | `002-b` against `osq/001-a`: `src/a.txt` |

#### Scenario: Conflicts with git off
- **WHEN** a test runs `find_conflicts` on a root that is no git repository, with one running change
- **THEN** it gives no conflict and writes nothing

#### Scenario: Landed base is no conflict
- **WHEN** a test builds a git repository whose `main` holds `src/a.txt` with `base\n`, with the branch `osq/001-a` committing `src/a.txt` with `one\n`, and an osq worktree for running `002-b` cut from `osq/001-a`'s tip that commits `src/a.txt` with `two\n`, then commits on `main` `src/a.txt` with `one\n` under a message ending `Osq-Head: <osq/001-a's tip>`, then makes the row's addition, and runs `find_conflicts`
- **THEN** the conflicts are the row's, the changes with no conflict have no `change.jsonl`, and HEAD, the index, `git status` and every branch tip are as before:

| Addition | Conflicts |
|---|---|
| nothing | none |
| `main` commits `src/a.txt` with `main\n` | `002-b` against `main`: `src/a.txt` |
| an osq worktree for running `003-c`, cut from `main`, that commits `src/c.txt` | none |
