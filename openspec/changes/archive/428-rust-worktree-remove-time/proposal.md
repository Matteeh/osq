---
title: Rust osq has time to remove a worktree with a big build folder
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-approve, version-control]
---
## Goal

`osq reject` removes the change's worktree with `git worktree remove`. Rust stops
every git command after `timeouts.gitSeconds`, 10 seconds, so removing a worktree
with a Rust build folder of 15 GB is cut off halfway and the rest stays on disk. It
happened in the switch trial of 2026-12-28. TypeScript had the same problem and gave
the command its own limit. Rust now has it too.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built in a throwaway clone on 2026-12-29 and this script passed, with 4
mutants tested and none missed. One earlier run failed on a test race that 429 fixes.

## Non-goals

- `osq land`. It deletes the folder itself, with no limit on the time.
- Deleting worktrees that older runs left behind.

## Surface

- Added: `timeouts.gitWorktreeRemoveSeconds` in `osq.toml` (config key)

## Decisions

- ADR 022: the limit stays in the config and vcs kernels.
- ADR 023: no file is added.
- ADR 024: the changed requirements keep their tags and scenarios.
- ADR 025: the key has the name and default `osq.config.ts` gives it.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: no command changes.
- ADR 029: the key is read in the config kernel, strictly like its neighbours.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: git stays synchronous and bounded.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: no state name is added.

## Assumptions

- Half an hour is enough to delete any worktree here; it is TypeScript's default.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: MODIFIED Timeouts and concurrency.
- `specs/rust-vcs/spec.md`: MODIFIED Git command.
