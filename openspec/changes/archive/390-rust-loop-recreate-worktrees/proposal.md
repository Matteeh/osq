---
title: The Rust loop rebuilds a running change's missing worktree
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-vcs, rust-approve, rust-config, rust-core, rust-harnesses, version-control]
---
## Goal

A change's worktree can go missing: a cleaned `~/.osq`, a restored backup,
a new machine with the same clone. TypeScript rebuilds it from the change's
branch when the watcher starts. The Rust loop does not, and a pass cannot
work on a change whose folder is gone. With this change the loop's
housekeeping rebuilds the worktree of each `osq/` branch whose folder is
missing and whose tip holds an approved change, before it reads the
changes, and `osq watch` logs each one.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The loop kernel's new
`worktree_rebuild.rs` removes worktree folders under real git repositories
and runs the rebuild, and `pass_worktrees.rs` runs a pass over one. The
watch feature's `watch_rules.rs` proves the log line.

## Non-goals

- Rebuilding a branch that was deleted.
- Worktrees of archived changes; a branch whose tip holds no approved active change is reported and left alone.
- Removing a worktree whose branch is gone.
- Rolling back a rebuild whose `vcs.prepare` fails; the worktree stays, as in TypeScript.

## Surface

- Changed: under the Rust loop, `osq watch` rebuilds a missing worktree and logs `recreated worktree <path> for <folder>`.
- Added: the `osq watch` log lines `worktree of <folder> not recreated: osq/<folder> holds no approved change` and `failed to recreate worktree <path> for <folder>: <message>`, each once per loop run while the branch stays as it is.

## Decisions

- ADR 003: osq alone writes git here: it adds a worktree for a branch that exists and prunes records of folders that are gone. It moves no branch and writes no commit.
- ADR 006: which worktree is rebuilt is a deterministic rule over branches, worktree records and the approval seal.
- ADR 022: the loop kernel calls the vcs, config and harnesses kernels and no feature; it does not call approve, and takes the worktree path from the same vcs kernel function approve uses.
- ADR 023: the rebuild is small named functions in its own module of the loop kernel.
- ADR 024: new code is tagged `Implements: rust-loop/worktree-rebuild`, `rust-loop/loop-pass` or `rust-watch/pass-lines`, and each test names its `Covers:` scenario.
- ADR 025: the worktree path and the tree records are the ones approve writes.
- ADR 026: no spec parsing changes.
- ADR 027: no scheduling changes; a rebuilt change is scheduled by the same rule in the same pass.
- ADR 028: no feature gains a command.
- ADR 029: no config key is added; `vcs.worktreeRoot` and `vcs.prepare` are read as approve reads them.
- ADR 030: no event is added.
- ADR 031: rebuilding a missing worktree is housekeeping, step 1 of a pass, as section 2 lists.
- ADR 032: the rebuild is synchronous, on the loop's thread, before any lane starts.

## Assumptions

- Each pass runs two more git commands, `git for-each-ref` for the `osq/` branches and `git worktree list`, where the brief asks for none beyond the listing the pass already makes. A branch with no worktree record at all, as on a new machine, shows only in the branch list, and reusing the listing `pass_changes` makes would mean changing that function. Both commands are local and take milliseconds; a pass already runs a trial merge per running change.
- The loop remembers in memory what it last reported for a branch, so a branch that cannot be rebuilt gives one log line per loop run, not one per pass. A restart of `osq watch` logs it once more. The rebuild itself is tried on every pass.
- "A valid seal" means the branch's tip holds `openspec/changes/<folder>/.run/approved` with text core reads as a seal. The seal is not recomputed against the folder's files; approve and run check that.
- A leftover `osq/` branch with no approved change, such as one of an archived change whose worktree is gone, gives the `not recreated` line once per loop run.
- 387 also writes rust-loop, in another requirement and other files, so the two can run side by side.

## Contract

The deltas below hold the contract: rust-loop "Worktree rebuild" (added)
and "Loop pass" (modified: housekeeping rebuilds missing worktrees first,
`PassReport` gains `worktrees`, and the scenario "Pass rebuilds a missing
worktree"), and rust-watch "Pass lines" (modified: one line per reported
rebuild).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-loop/spec.md`: ADDED "Worktree rebuild"; MODIFIED "Loop pass".
- `specs/rust-watch/spec.md`: MODIFIED "Pass lines".

Two tasks, and no file is shared between them. Task 2 changes
`crates/features/watch/tests/watch_rules.rs`, which builds a `PassReport`
field by field and so must name the new field.
