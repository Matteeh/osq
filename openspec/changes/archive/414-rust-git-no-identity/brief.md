---
queue_item: rust-git-no-identity
queue_hash: sha256:9376d9e34f0198b2c16ba2fff0cdcd373af12b4745753dfce539d1c4f8b5c986
planner: null
date: 2026-12-27
---

### Goal

osq fails to sync a change on a machine where git has no name and email, such as a fresh server or GitHub's runners, although osq's own config names an author.

### Context

- The GitHub Rust workflow has failed on every run since 2026-10-20. The `cargo` job's current failure was reproduced on 2026-12-27 in a clean clone with an empty home and no git identity: 6 of 1,675 tests failed, all in `osq-feature-retry` (`retry_conflict::owned_conflicts_are_left_for_the_sync` and five in `retry_conflict_reopen`), with `merge --no-ff --no-commit main failed: Committer identity unknown`. With an identity set, all 60 retry tests passed. The `mutants` job runs the same tests as its baseline.
- `merge` in `crates/kernel/vcs/src/git/merge.rs` passes no identity. `commit` in `crates/kernel/vcs/src/git/write.rs` passes `--author`, which sets the author and leaves the committer to git's config. `commit_tree` already takes its name and email from the author it is given.
- The sync calls `merge` from `crates/kernel/sync/src/sync.rs`.
- Tests pass on a developer's machine because git reads that person's own config. 319 fixed the same mistake in the run tests, and it came back with 388.

### Requirements

- With `vcs.author` set, every merge and commit osq makes works when git has no identity of its own.
- The plan decides whose name a commit carries as committer when git does have an identity, and says why.
- A test for merge and one for commit run with no git identity from any config or environment.
- The six retry tests pass without an identity because osq supplies one, not because the test sets one.
- `scripts/verify-rust.sh` runs the tests without the machine's own git config, so a test that needs an identity fails locally as it does on GitHub.

### Non-goals

- The `parity` job's weekly failure on OpenSpec 2.x, which `rust-openspec-2` covers.
- The TypeScript osq, which merges the same way and goes away with the switch.
