---
title: Rust osq merges and commits on a machine without a git identity
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-sync, rust-retry, rust-land]
---
## Goal

On a machine where git has no name and email, such as a fresh server or
GitHub's runners, Rust osq cannot sync, commit or land a change, although its
own config names an author.

Git names two people on a commit: the author and the committer. osq passes only
the author. Git then looks for a committer in its own config and refuses the
command when there is none. This stops three commands: `commit`,
`commit-tree`, which `osq land` uses, and `merge --no-ff --no-commit`, which
the sync uses and which asks for a committer although it makes no commit.

After this change osq fills in the committer when git has none. The Rust verify
script also hides the machine's own git settings, so a test that leans on them
fails here and not only on GitHub, where the Rust workflow has been red since
2026-10-20.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. After task 2 it runs
them all without a git identity, as GitHub does.

## Non-goals

- The `parity` job's weekly failure on OpenSpec 2.x, which `rust-openspec-2` covers.
- The TypeScript osq, which the switch replaces.
- Changing the retry tests. They pass because osq names a committer.

## Surface

None

## Decisions

- ADR 022: the fix stays in the vcs kernel, the only place that runs git, so no feature changes.
- ADR 023: choosing the committer is one small private function in `git/write.rs`.
- ADR 024: each new test names its `Covers:`.
- ADR 025: no stored format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added; the author still comes from `vcs.author`.
- ADR 030: no reaction is added.
- ADR 031: unchanged. The loop does not commit differently.
- ADR 032: no thread is added. Each commit runs one more short git read.
- ADR 033: unchanged.
- ADR 034: no server work, but a server without a git identity can now sync and land.
- ADR 035: no state is stored.

## Assumptions

- When git has an identity, the committer stays that person, as today. The history keeps showing who ran osq, and git finds their signing key by it. Only a machine without an identity gets osq's author as committer.
- With only a name or only an email configured, git refuses too, so osq uses its own author for both.
- `merge` always uses the fixed name `osq`, since no commit records it. This keeps its callers and the `Vcs` trait unchanged.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

- Push main and check that the `cargo` job of the Rust workflow on GitHub is green.

## Delta

- `specs/rust-vcs/spec.md`: MODIFIED "Commit writes" (the committer when git has none) and "Merge writes" (the fixed committer). Every scenario is kept, and one is added to each.
- `specs/rust-core/spec.md`: ADDED "Verify script git identity".

The tasks share no file. Task 2 follows task 1 because the script would fail on
the retry tests without the fix.
