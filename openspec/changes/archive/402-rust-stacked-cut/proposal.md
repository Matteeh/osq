---
title: "Stacked approvals become worktrees in the Rust loop"
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [watcher-and-harness, spec-lint-and-approve, rust-run, rust-config, rust-storage]
---
## Goal

A change approved on top of an unlanded one sits as a stacked approval.
TypeScript's watcher cuts it into its own worktree once its dependencies
allow ("Stacked cut"). The Rust loop and run feature leave stacked
approvals alone, so they never run.

Decided with the human on 2026-11-22: the cut is a scheduled start, as ADR
031 wants, not loop housekeeping.

- Core gains the pure rule: wait, halt with `dependency_changed` or
  `dependency_diverged`, or cut at the default branch or at the first
  archived dependency's branch.
- The vcs kernel reads a dependency's state, moved out of the approve
  feature, and a stacked approval's next step.
- The approve feature, which writes stacked approvals and worktree
  approvals, gains `approve <id> --cut`. It cuts the branch and worktree,
  seals the copy as `osq: <id> approved`, or halts the stacked copy. A
  failed cut halts with `stack_cut_failed` and keeps what it made.
- Each loop pass starts one cut lane per stacked approval it may cut or
  must halt. The cut change's tasks then start in later passes like any
  worktree change's.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove the rule in core, the reads in scratch git repositories, the
cut through `approve` on stacked approvals that `approve` made, and the
lane starts through a loop pass with a recording `approve` feature. Task 5's
own verify runs `tests/rust-adrs.test.ts`.

## Non-goals

- Syncing, messaging or landing stacked changes. That is `rust-stacked-land`.
- `osq retry <id> change` on a halted stacked approval. Approving the change again replaces the stacked approval and its halt, as in TypeScript.
- Showing stacked approvals in `osq show`, `osq status` or the inbox.

## Surface

- Added: `approve <id> --cut` (internal flag), which the loop starts. It stays out of `approve`'s usage.
- Added: the texts `<folder> waits for its dependencies`, `stacked <folder> on <base>: worktree <path>`, `stacked approvals need vcs.enabled`, `no stacked approval matches "<id>"` and `<folder> is halted; approve <id> again`.
- Added: the Rust loop's cut lanes, `osq-cut-<folder>`.

## Decisions

- ADR 022: the loop kernel runs `approve --cut` through `run_command` and calls no feature. The approve and loop code share the rule through core and the reads through the vcs kernel.
- ADR 023: the rule is pure, in core. `cut.rs` orchestrates the IO.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: the halt marker, the `regressed` event, `.run/base` and the `osq: <id> approved` commit keep TypeScript's formats.
- ADR 026: unchanged.
- ADR 027: a stacked approval starts once its dependencies let it; ADR 027's rule then schedules its tasks.
- ADR 028: `--cut` is a flag of the existing `approve` command.
- ADR 029: the stacked root, `prepare`, `author` and the default branch come from `osq.toml`'s `[vcs]`.
- ADR 030: the halt appends a `regressed` event; nothing is delivered to a stacked copy.
- ADR 031: the cut is a scheduled start, as `land` is (section 5). Task 5 amends section 2 to name it, as change 386 amended it for land.
- ADR 032: one OS thread per cut lane, as for land lanes.
- ADR 033: unchanged.

## Assumptions

- The approve feature, not the run feature, cuts. It owns stacked approvals and worktree approval, so the cut reuses its branch, worktree, prepare and commit code.
- A pass cuts every stacked approval that may be cut, as TypeScript does, without counting cut lanes against `maxConcurrency`. Its tasks then start under the normal schedule.
- A cut lane with a recording fake starts again each pass while its stacked copy stays. With the real `approve`, the copy is gone or halted after one lane, so this does not repeat.
- This change runs after 399 and 400, which also write the approve and storage crates.

## Contract

The deltas below hold the contract:

- rust-core: the rule.
- rust-vcs: the dependency state and the stack cut read.
- rust-approve: `--cut` and the cut.
- rust-loop: the cut starts.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Stack cut rule".
- `specs/rust-vcs/spec.md`: ADDED "Dependency state" and "Stack cut read".
- `specs/rust-approve/spec.md`: MODIFIED "Approve arguments" (the `--cut` flag; its scenario is kept and "Cut argument errors" is added); ADDED "Stacked cut".
- `specs/rust-loop/spec.md`: ADDED "Cut starts".

No file is shared between tasks.
