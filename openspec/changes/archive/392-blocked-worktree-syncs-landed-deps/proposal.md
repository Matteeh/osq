---
title: A change whose worktree misses a landed dependency is synced by the watcher instead of waiting forever
depends_on: []
verify: pnpm verify
features:
  reads: [cli-foundation, metrics-and-reporting]
---
## Goal

388 sat `blocked (waiting for 387)` after 387 landed, and no osq command
could move it. Three faults chained:

1. 388's branch was cut from `main` two minutes after 387 was approved,
   before 387 had run. Approval writes a stacked copy's `.run/approved`
   before its `.run/stacked-on`, and every directory under `.stacked` is a
   tree the cut visits. A cycle that runs between the two writes reads no
   stacked-on line, and "no line left" cuts from the default branch.
2. The dependency gate reads `archive/<dep>` only inside the change's own
   tree. A worktree cut before its dependency landed never holds that
   folder, and the watcher syncs a worktree only before it spawns a task,
   which a blocked change never reaches. `osq status` then names the landed
   387 as what 388 waits for.
3. `osq sync 388` stopped with `requirement_changed` and said to run
   `osq plan 388`, but a manual sync writes no halt marker, so `osq plan`
   found nothing to steer and refused.

This change fixes all three. The cut waits while a stacked copy has no
`.run/stacked-on` file, and approval writes that file last and whole by
renaming a finished temporary file. `readNextStep` names only dependencies the default
branch does not hold. The watcher syncs a blocked worktree change once every
unmet dependency has landed, and halts it on a stop as its other syncs do,
so `osq plan` can steer it. A manual `osq sync` that stops for steering
commits the stop on the branch, as `osq land` does, so the `osq plan <id>`
its message names works.

## Verify

`pnpm verify` runs both typechecks, the build, every test and lint. On
scratch repositories it proves that a stacked copy with no stacked-on file
is not cut while its dependency runs and is cut from the dependency's
archive once the file is back; that a dependent approved before its
dependency is synced and runs once the dependency lands, stays blocked
while it has not landed, and halts with `requirement_changed` when the
landed dependency rewrote a requirement it rewrites; that the next step
names only unlanded dependencies; and that a manual sync's conflict stop
halts the change with a trigger `osq plan` takes.

## Non-goals

- The Rust loop and Rust `osq sync`; the Rust run already reads a stacked
  dependency's archive from the default branch.
- Changing when a dependency counts as met for a change outside a
  worktree, or the stacked-on format.
- Unsticking 388 by hand; once this lands, the watcher syncs and halts it.

## Surface

- Changed: `osq sync <id>` on an active change that stops with
  `sync_conflict`, `requirement_changed` or `sync_verify_red` now commits a
  `regressed` stop on the change's branch, so the change needs steering.
- Changed: `osq status` and `osq show` no longer name a landed dependency
  in `blocked (waiting for <ids>)`.

## Decisions

- ADR 002: archive's delta merge is unchanged.
- ADR 003: osq alone writes git; the manual sync's stop commit is made by `osq sync`, a command the human runs, through the same `recordLandStop` `osq land` uses.
- ADR 004: the OpenSpec validator is unchanged.
- ADR 005: the validator's peer range is unchanged.
- ADR 006: every step here is deterministic; no gate is weakened, a landed dependency is read from the default branch.
- ADR 010: the validator is unchanged.
- ADR 012: the new sync runs inside the watcher's cycle while no task of the change runs, so the supervisor's restart rule is unchanged.
- ADR 018: a stop from the new sync, or from a manual sync, gives the same steering triggers the watcher's other syncs give, and auto-steer treats them alike.
- ADR 019: tapped planners are unchanged; `osq plan` steers the new halts as it steers the others.
- ADR 021: autopilot's recovery sees the same halts it sees from the other syncs.

## Assumptions

- The early cut of 388 was the race between `writeApprovalSeal` and the `.run/stacked-on` write in `recordStackedApproval`: 388's cut commit holds the stacked-on line and its parent is `main`, which only an empty entry list gives while 387 was approved. Tests that empty the file on purpose (`dropOverlapLines` in four land tests) still cut from `main`, so only a missing file waits.
- Halting from `osq sync` breaks no rule: it refuses while a watcher runs, and `osq land` already commits the same stop for archived changes.
- A rough version of this change, measured on 2026-11-12 in a scratch worktree, broke only `records a stop for an active change without halting it` in `tests/vcs-sync-command.test.ts` (task 4 replaces it) and the build-only dashboard tests that fail in any unbuilt worktree.

## Contract

### Requirement: Stacked cut

See `specs/watcher-and-harness/spec.md`, "Stacked cut", with the new
scenario "Stacked copy still being written".

### Requirement: Stacked approval

See `specs/spec-lint-and-approve/spec.md`, "Stacked approval", with
"Stacked-on written last and whole".

### Requirement: Watcher sync

See `specs/watcher-and-harness/spec.md`, "Watcher sync", with "Dependency
landed after the dependent was approved", "Unlanded dependency still
blocks" and "Landed dependency changed a requirement the dependent
rewrites".

### Requirement: Change next step

See `specs/status-inspection/spec.md`, "Change next step", with "Landed
dependency is not waited for".

### Requirement: Sync on request with steering stops

See `specs/version-control/spec.md`: it replaces "Sync on request", with
"Steering stop halts the change" in place of "Stop is recorded, not
halted".

## Human steps

### Before approval

None

### After landing

- Restart `osq watch` if it runs in a terminal, so it loads the new build. Its next cycle syncs 388 and halts it with `requirement_changed`; then run `osq plan 388`.

## Delta

- `specs/watcher-and-harness/spec.md`: MODIFIED "Stacked cut" (one new rule, one new scenario) and "Watcher sync" (a third sync point, three new scenarios); every existing scenario is unchanged.
- `specs/spec-lint-and-approve/spec.md`: MODIFIED "Stacked approval": `.run/stacked-on` is written last and whole, with one new scenario; its six scenarios are unchanged.
- `specs/status-inspection/spec.md`: MODIFIED "Change next step", one new scenario; its three scenarios are unchanged.
- `specs/version-control/spec.md`: REMOVED "Sync on request", ADDED "Sync on request with steering stops" with the same scenarios but "Steering stop halts the change" in place of "Stop is recorded, not halted".
- `src/core/status/landed-dependencies.ts` is created by task 2 and only read by task 3. No file is written by two tasks.
