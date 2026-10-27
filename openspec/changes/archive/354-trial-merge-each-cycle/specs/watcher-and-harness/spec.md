## ADDED Requirements

### Requirement: Trial merge before a task spawns
With `vcs.enabled` on and `GitVcs` selected, the watcher cycle SHALL call
`checkTrialMerge` in `src/watcher/sync-run.ts` for a change running in a
worktree each time it is about to spawn the change's next task: after the
step of "Watcher sync" and the state it derives again, and before the task
is picked. `checkTrialMerge` SHALL return what `findTrialConflict` returns.
It never runs while the change's lane runs, so a running task is never
interrupted; the change's next spawn meets the conflict instead.

When it returns a conflict, the watcher SHALL append a `trial_conflict` event
to the change's `.run/events/change.jsonl` whose data holds `side`, `kind`
and `paths`, then halt the change as "Worktree halt" says with reason
`sync_conflict` and one of these details, the paths joined with `, `:

- `default-branch`: `<folder>: a trial merge with <default branch> conflicts
  at <paths>; run osq plan <id>, and approving the revised plan merges
  <default branch> and reopens the tasks that own those files`
- `change`: `<folder>: a trial merge with <other folder>, which archived
  first and has not landed, conflicts at <paths>; run osq land <other id>
  first, then osq plan <id>`

It SHALL then spawn nothing for that change in that cycle. As a `conflict`
steering trigger, the change then waits as "Watcher leaves a change that
needs steering" says. When `checkTrialMerge` throws, the watcher SHALL log
`trial merge for <folder> failed: <message>` and spawn the task, because the
sync before archive and at land still merges for real.

#### Scenario: Default branch conflict found between tasks
- **WHEN** a two-task change in a worktree has task 1 verified, the default branch then gains a commit changing the same line of task 1's file `src/app.txt`, and a watcher cycle runs
- **THEN** `.run/regressed/change.md` has reason `sync_conflict` and a body starting `<folder>: a trial merge with main conflicts at src/app.txt`, `.run/events/change.jsonl` holds a `trial_conflict` event with `side` `main`, `kind` `default-branch` and `paths` `["src/app.txt"]` before the `regressed` event, task 2 never spawned, and the worktree's HEAD is task 1's commit

#### Scenario: Earlier archived change conflict found before land
- **WHEN** `001` archived in its worktree and has not landed, the running `002`, whose `.run/stacked-on` does not name `001`, has task 1 verified and task 2 pending, both write capability `orders`, both changed the same line of `src/app.txt`, and a watcher cycle runs
- **THEN** `002`'s `.run/regressed/change.md` has reason `sync_conflict` and a body starting `002-<words>: a trial merge with 001-<words>, which archived first and has not landed, conflicts at src/app.txt; run osq land 001 first`, and task 2 never spawned

#### Scenario: Conflict only in files osq rebuilds
- **WHEN** a two-task change in a worktree has task 1 verified, and the default branch then gains a commit that conflicts with the branch only in `openspec/specs/orders/spec.md`
- **THEN** the cycle spawns task 2, and the change has no `.run/regressed/change.md` and no `trial_conflict` event

#### Scenario: Running task left to finish
- **WHEN** a two-task change runs in a worktree, and while task 1's spawn runs the default branch gains a commit changing the same line of task 1's file
- **THEN** task 1 is verified and committed, then the change halts with reason `sync_conflict` naming that file, and task 2 never spawned
