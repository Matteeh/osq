---
title: A default-branch conflict reruns only the tasks that own the conflicted files
depends_on: []
verify: pnpm verify
features:
  reads: [spec-lint-and-approve, version-control, watcher-and-harness, cli-foundation, metrics-and-reporting, status-inspection]
---
## Goal

When the default branch conflicts with a change, TypeScript `osq approve`
restarts the change: it cuts `osq/<folder>` again from the default branch
and every task runs again. 326 lost a complete, archived run that way over
two small hunks that only two of its five tasks owned. Rust's approve (347)
already does better, and this change brings TypeScript to the same rule and
texts:

- approval merges the default branch, takes the default branch's version of
  each conflicted file, and reopens only the done tasks from the first task
  that owns a conflicted file on;
- every other done task stays done and is recertified on the merged tree;
- a conflicted file that no task owns, or one inside the change folder,
  stops approval with a message asking for a plan where a task owns it.

The restart path is removed.

The first archive of this change failed: the archive applies the deltas to
the living specs before its change-level verify, and scenario lookup then
merged this change's REMOVED requirements a second time and refused. Task 4
makes the lookup leave out of the delta what the living spec already holds,
so any change that removes or renames a requirement whose capability has
`scenario()` tests can archive.

## Verify

`pnpm verify` runs the typechecks, build, every test and lint. It proves the
sync's resolution table, the reopen table and the unowned-file stop through
`osq approve`, a reopened change that runs, archives and lands, and the
sync-conflict recovery from halt to land.

## Non-goals

- A merge agent that resolves conflicts itself.
- Ordering changes so they do not conflict.
- The Rust approve; 347 built this rule there.
- Rewording the sync conflict message and the plan prompt's steering lines, which still say approval restarts the change and every task runs again. They stay equal to Rust's; a queue item rewords them in both languages.
- Recording the unowned-file stop as an approval stop, as Rust does; TypeScript fails with the message and changes no marker, as it does for every other approval stop today.

## Surface

- Added: `  Reopened <tasks> (<paths> conflicted); kept <tasks>` line in `osq approve` output.
- Removed: `  Restarted from <default branch>; kept the old branch as osq/<folder>-restarted-<n>` line, and the `osq/<folder>-restarted-<n>` branches approval made.
- Added: the approval refusal `<folder>: <paths> conflict with <default branch>, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan`.

## Decisions

- ADR 003: osq alone does the merge and the reopen; agents run no git, and nothing writes the default branch or the checkout.
- ADR 004: lint still runs the OpenSpec validator as before approval.
- ADR 005: no OpenSpec version change.
- ADR 006: the merge and reopen are deterministic osq steps; a conflict nobody owns blocks with a replanning step instead of guessing.
- ADR 021: autopilot approves through the same path, so a conflict there now costs only the owning tasks.
- ADR 011: traceability stays in warn mode; task 4 changes only how the lookup merges, not what the trial checks.

## Assumptions

- Agreed with the human: match Rust 347, including the stop for unowned files, and remove the restart.
- A reopened task's executor gets its earlier result file as the previous attempt, as after any retry, and redoes its edits on the default branch's version of each conflicted file.
- `src/core/spec/approve.ts` is at 249 of its 250 lines; the result field swaps in place.
- The living spec's scenarios name the restart, so "Approval after a default-branch trigger" and "Approval resumes a halted run" are REMOVED and ADDED again as "Approval merges past a default-branch trigger" and "Halted runs resume after approval"; task 1 deletes `tests/recovery-restart-remove-fails.test.ts`, which proves a scenario of the removed requirement, so the change verify stays green from task 1 on.
- Leaving already-applied REMOVED and RENAMED entries out only in the lookup is safe because `osq lint` already refuses a REMOVED or RENAMED that names no living requirement before approval; ADDED and MODIFIED already merge twice without harm.

## Contract

### Requirement: Approval merges past a default-branch trigger

See `specs/spec-lint-and-approve/spec.md` and `specs/version-control/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/version-control/spec.md`: ADDED "Sync taking the default branch's version".
- `specs/spec-lint-and-approve/spec.md`: ADDED "Approval merges past a default-branch trigger" and "Halted runs resume after approval"; REMOVED "Approval after a default-branch trigger" and "Approval resumes a halted run".
- `specs/traceability/spec.md`: MODIFIED "Effective scenario lookup", adding the already-applied rule and the scenario "Delta already in the living spec".
- Tasks 2 and 3 share `src/core/spec/approve.ts`, `src/cli/approve.ts`, `src/core/spec/approve-default-branch-merge.ts` and `tests/steering-approve-default-branch.test.ts`; task 3 finishes what task 2 starts.
- Task 1 also fixes `makeLookupRoot` in `tests/inbox-overlap-reapproved.test.ts` and `tests/stack-overlap-reapproved.test.ts`, which copied a delta this change lacks whenever `OSQ_CHANGE` was set and so failed the change verify of any change without a `status-inspection` or `watcher-and-harness` delta.
