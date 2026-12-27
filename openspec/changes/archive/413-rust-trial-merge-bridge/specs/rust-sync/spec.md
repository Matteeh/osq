## ADDED Requirements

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
