## ADDED Requirements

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
