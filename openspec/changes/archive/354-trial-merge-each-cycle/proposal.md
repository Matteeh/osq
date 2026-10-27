---
title: The watcher finds a conflict with main or an earlier change within one cycle
depends_on: ["353"]
verify: pnpm verify
features:
  reads: [version-control, watcher-and-harness, status-inspection, spec-lint-and-approve, cli-foundation, metrics-and-reporting, traceability]
---
## Goal

A running change learns that it will conflict as soon as its next task is
about to spawn, not hours later at land. 326 and 331 conflicted from the
moment 331 archived at 19:08; osq found it at 21:48, when `osq land 326`
merged main after all five of 326's tasks were done, and the whole run was
lost.

Before each task spawns, the watcher now trial-merges the change's branch
with the default branch and with each earlier archived change that has not
landed and writes one of its capabilities, using `git merge-tree`, which
writes nothing. A conflict that the sync would not rebuild itself halts the
change as `sync_conflict`, so the conflict handling 353 builds takes over:
`osq plan`, then approval merges and reopens only the owning tasks.

## Verify

`pnpm verify` runs the typechecks, build, every test and lint. It proves both
`git merge-tree` forms and the form choice, the trial conflict rules and
their memory of merged tips, the watcher's halt between tasks for the default
branch and for an earlier archived change, a conflict only in files osq
rebuilds, a running task left to finish, the `Halted:` line in `osq show`,
and the doctor line naming the form.

## Non-goals

- Resolving the conflict or choosing which tasks rerun; 353 does that.
- Changing the land order or stacking.
- Semantic conflicts that merge cleanly; verify at sync and land still catches them.
- Trial merges while a task runs, before archive, or for archived changes; the sync before archive and at land merges for real.
- A git with no `git merge-tree`; every git has the older form.
- The Rust loop; it ports this when it ports watcher sync.

## Surface

- Added: `trial_conflict` event in `.run/events/change.jsonl`, with `side`, `kind` and `paths`.
- Added: halt details `<folder>: a trial merge with <default branch> conflicts at <paths>; ...` and `<folder>: a trial merge with <other folder>, which archived first and has not landed, conflicts at <paths>; ...`, under the existing reason `sync_conflict`.
- Added: `Halted: <reason>: <first line>` line and `halt` JSON key in `osq show` for an active change.
- Changed: doctor's `git` line adds `; trial merges use git merge-tree --write-tree` or `; trial merges use the older git merge-tree form`.
- Added: watcher log line `trial merge for <folder> failed: <message>`.

## Decisions

- ADR 003: the trial merge writes no branch, ref, index or worktree; osq alone runs git, and the halt changes only the change's `.run/`.
- ADR 006: a deterministic osq check finds the conflict and blocks the change until a human steers it; no agent judges the merge.
- ADR 002: archive still applies deltas without a model; living-spec conflicts do not count because archive and sync rebuild them.
- ADR 007: the trial merge spawns only git, with osq's own git environment; no role gets new environment.
- ADR 010: the validator is untouched; it still judges only at archive.
- ADR 012: the watcher only skips a spawn; it never stops a running task.
- ADR 018: with autoSteer on, the halt's `conflict` trigger starts one steering planner as any other trigger does.
- ADR 019: a tapped planner for the halted change runs as today.
- ADR 014: server mode runs the same watcher on its own clone, so it gets the same check.
- ADR 016: the trial merge lives in the version-control slice, the hook in the watcher, and the show line in status-inspection.
- ADR 017: lock files count through `lockRebuildCommand`, the languages kernel's list, as the sync counts them.
- ADR 021: autopilot meets the halt as any other `sync_conflict` steering trigger.

## Assumptions

- Agreed with the human: the trial merge runs only when a task is about to spawn, never while one runs; an earlier archived change's conflict halts at once and says to land that change first; there is no "trial merges off" state, since every git has the older form; `osq show` gains a `Halted:` line for every change-level halt of an active change.
- Approving a revised plan before the earlier change lands merges a default branch that does not hold that change yet, so the next spawn halts again on the same conflict. The detail says to land it first.
- A change stacked on an earlier change is never compared with it, and is not compared with the default branch while it awaits a dependency, as "Watcher sync" skips it.
- The memory of merged tips lives in the watcher process; a restart costs one more `git merge-tree` per change.
- A trial merge that throws logs one line and the task still spawns, because the real merges before archive and at land still run.
- The inbox card of a halted change already prints the marker's body under `output:`, which names the side and the paths, so the inbox needs no change.
- This machine's git is 2.34, so only the older form runs for real here; the `--write-tree` form is proven with a fake git binary.
- Depends on 353 because the default-branch detail says approval merges and reopens the owning tasks, which 353 builds.

## Contract

### Requirement: Trial merge before a task spawns

See `specs/watcher-and-harness/spec.md`, `specs/version-control/spec.md` and `specs/status-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/version-control/spec.md`: ADDED "Vcs trial merge", "Trial conflict of a running change" and "Trial merge form in doctor".
- `specs/watcher-and-harness/spec.md`: ADDED "Trial merge before a task spawns".
- `specs/status-inspection/spec.md`: ADDED "Change halt in show".
- Tasks 2 and 3 share `tests/trial-merge-support.ts`: task 2 creates it and task 3 may extend it.
