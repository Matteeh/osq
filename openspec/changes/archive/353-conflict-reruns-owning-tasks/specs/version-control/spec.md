## ADDED Requirements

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
