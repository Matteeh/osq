## ADDED Requirements

### Requirement: Approval merges past a default-branch trigger
`approveSteeredChange` SHALL approve a change whose triggers include a
default-branch trigger through `approveDefaultBranchSteering` in
`src/core/spec/approve-default-branch.ts`. After the running-task refusal, it
SHALL lint and review the digest with the checkout as project root and the
change folder where it is, refusing on lint errors as any approval does, so
the revised plan is judged against the checkout's living specs. It SHALL then
commit the change folder as it stands in the worktree, the planner's edits and
every marker included, with the message `osq: <id> replanned`, authored by
`vcs.author`, so the branch keeps the plan it is leaving. When `status` shows
no path under the change folder, the branch already holds that plan, and it
SHALL skip the commit and go on. It never restarts the branch: every trigger,
`conflict` included, takes the merge below, as Rust's approve does.

For an archived change it SHALL move the folder from the worktree's archive
directory to its changes directory. It SHALL put the default branch's copy of
every living spec in place in the worktree, as step 3 of "Default branch
sync" does for an active change, write `.run/requirements-base` with the
default branch's tip, append observed planning records, write the seal with
`writeApprovalSeal`, and commit the folder and the living specs with
`osq: <id> approved`. It SHALL then run `syncWithDefaultBranch` for the
change with `skipVerify`. On a stop other than `sync_conflict` it SHALL fail
with the stop's message, and the change keeps its triggers until it is
approved again.

When that sync stops with `sync_conflict`, with `<paths>` the stop's
`conflicts`, a task owns a path when `scopeCoversPath` gives true for its task
file's `scope` and the path:

- When a path in `<paths>` is the change folder or lies under it, or no task
  owns it, approval SHALL fail with
  `<folder>: <those paths> conflict with <default branch>, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan`,
  where `<those paths>` are those paths in `<paths>`'s order joined by `, `,
  leaving the branch at its `osq: <id> approved` commit, every marker as it
  was, and the triggers in place.
- Otherwise it SHALL run `syncWithDefaultBranch` again with `skipVerify` and
  `takeDefault` set to `<paths>`, failing with any stop's message. With
  `<first>` the first task in task order that owns a path in `<paths>`, every
  done task from `<first>` on, in task order, is reopened: its `.run/done/<n>`
  is renamed to `.run/done/<n>.<ordinal>`, with `<ordinal>` the next attempt
  ordinal `retrySpec` would give the task, and `.run/events/<n>.jsonl` gains
  one `retry` event whose `target` is `<n>`, whose `reason` is
  `sync_conflict` and whose `attempt` is `<ordinal>` plus one, as a retry
  writes one. The executor then redoes the task on top of the default
  branch's code, with its earlier result file as its previous attempt.

After the merge, it SHALL refresh with `refreshRecertifiedDoneMarker` every
remaining done task's marker whose scope hash differs on the merged tree, so
the next scope audit does not count osq's own merge as a regression; the
archive's re-run of every task verify still judges those tasks. It SHALL then
retire each trigger through `retrySpec` as "Approval after steering" does.
Every done task that was not reopened stays done.

`osq approve` SHALL print the approval lines with `  Worktree: <path>`,
`  Branch: osq/<folder>` and `  Merged <default branch> into osq/<folder>`,
then, after a conflict, `  Reopened <reopened> (<paths> conflicted)`
followed by `; kept <kept>` when a done task before `<first>` stays done,
then `  Continues from task <n>`. `<paths>` are joined by `, `; `<reopened>`
names the reopened tasks and `<kept>` the done tasks before `<first>`, each in
task order as `task <a>`, `tasks <a> and <b>`, or `tasks <a>, <b> and <c>`,
and `<reopened>` is `no task` when none is reopened. These are Rust's texts.
It SHALL write nothing to the checkout and never write the default branch.

#### Scenario: Conflict reopens the owning tasks
- **WHEN** an active three-task change in a worktree, whose tasks' scopes are `src/alpha.js`, `src/beta.js` and `src/gamma.js` and whose done tasks are the row's, halted with a `sync_conflict` stop after its branch and the default branch each wrote the row's files with their own text, and a human runs `osq approve <id>`
- **THEN** the output holds `  Merged main into osq/<folder>`, the row's reopened line and `  Continues from task <n>` with the row's task; the branch's tip is `osq: <id> sync main`, a merge whose tree holds each of the row's files with the default branch's text; each reopened task's `.run/done/<n>.1` holds its old marker's bytes, `.run/done/<n>` is gone and `.run/events/<n>.jsonl` ends with a `retry` event whose `target` is `<n>`, whose `reason` is `sync_conflict` and whose `attempt` is 2; and every kept task's `.run/done/<n>` remains:

| Files | Done tasks | Reopened line | Continues from |
|---|---|---|---|
| `src/beta.js` | 1, 2, 3 | `  Reopened tasks 2 and 3 (src/beta.js conflicted); kept task 1` | 2 |
| `src/gamma.js` | 1, 2, 3 | `  Reopened task 3 (src/gamma.js conflicted); kept tasks 1 and 2` | 3 |
| `src/alpha.js`, `src/gamma.js` | 1, 2, 3 | `  Reopened tasks 1, 2 and 3 (src/alpha.js, src/gamma.js conflicted)` | 1 |
| `src/beta.js` | 1 | `  Reopened no task (src/beta.js conflicted); kept task 1` | 2 |

#### Scenario: Conflict no task owns stops for planning
- **WHEN** the same change halted with a `sync_conflict` stop on the row's file, which the branch and the default branch each wrote with their own text, and a human runs `osq approve <id>`
- **THEN** it exits 1 with the row's message, the branch's tip is `osq: <id> approved` with no merge in progress, and every `.run/done/<n>` keeps its bytes:

| File | Message |
|---|---|
| `src/delta.js` | `<folder>: src/delta.js conflict with main, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan` |
| `openspec/changes/<folder>/notes.md` | `<folder>: openspec/changes/<folder>/notes.md conflict with main, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan` |

#### Scenario: Reopened change lands
- **WHEN** the first row's change of "Conflict reopens the owning tasks" is approved and watcher cycles run until it archives, and a human runs `osq land <id>`
- **THEN** task 1 does not spawn again, tasks 2 and 3 spawn once more, and the land succeeds

#### Scenario: Red verify reopens the change
- **WHEN** an archived two-task change's land recorded a `sync_verify_red` stop, a planner added task 3 in the worktree's archive folder, and a human runs `osq approve <id>`
- **THEN** the folder is in the worktree's changes directory, the branch holds `osq: <id> approved` and then `osq: <id> sync main`, `.run/done/1` and `.run/done/2` remain, the regression is kept as `.run/regressed/change.1.md`, and the output says `Merged main into osq/<folder>` and `Continues from task 3`

#### Scenario: Reopened change runs and archives
- **WHEN** that change is approved again and watcher cycles run
- **THEN** tasks 1 and 2 do not spawn, task 3 spawns and is verified, and the change archives in its worktree

#### Scenario: Changed requirement judged against the default branch
- **WHEN** an active change halted with `requirement_changed` on `orders: Order totals`, a planner rewrote that requirement's delta against the default branch's text, and a human runs `osq approve <id>`
- **THEN** `.run/requirements-base` holds the default branch's tip, the branch holds `osq: <id> sync main`, and a later sync does not stop on `Order totals`

#### Scenario: Merge that conflicts reopens
- **WHEN** a change halted with `requirement_changed`, and the default branch also changed a line of a file a task's scope holds that the change changed
- **THEN** approval merges, takes the default branch's version of that file, reopens that task and the tasks after it, and prints the `  Reopened ` line

### Requirement: Halted runs resume after approval
With `vcs.enabled` on and `GitVcs` selected, a change that the watcher halted
with a steering trigger SHALL run again and land once a planner revises its
plan in the worktree and a human runs `osq approve <id>`, with no git command
run by hand. The scenarios below are proven end to end in a temporary git
repository with a fake executor, through `approveCommand`, `landCommand` and
`runWatcherOnce`, each starting from the halt as a run produces it and ending
with `osq land <id>` exiting 0.

#### Scenario: Sync conflict reopens the owning task
- **WHEN** the default branch changes the same line of `src/one.txt` while the only task of a change in a worktree runs, the watcher halts the change before archive, a planner edits `tasks/1.md` in the worktree, a human runs `osq approve <id>`, `osq watch --once` runs, and the human runs `osq land <id>`
- **THEN** `.run/regressed/change.md` had reason `sync_conflict`, `osq approve` prints `  Reopened no task (src/one.txt conflicted)` when task 1 was not yet done or `  Reopened task 1 (src/one.txt conflicted)` when it was, and `Continues from task 1`, task 1 spawns once more, and `osq land` exits 0 with the reopened attempt's `src/one.txt` on the default branch

#### Scenario: Failed check at archive steered
- **WHEN** a change's `check: node check.cjs` exits 1 at archive because `src/two.txt` is missing, a planner adds task 2 with scope `src/two.txt` in the worktree, a human runs `osq approve <id>`, `osq watch --once` runs, and the human runs `osq land <id>`
- **THEN** `.run/regressed/change.md` had reason `verify_red`, `osq approve` prints `Continues from task 2`, task 1 does not spawn again, task 2 spawns, and `osq land` exits 0 with `src/two.txt` on the default branch

## REMOVED Requirements

### Requirement: Approval after a default-branch trigger
**Reason**: Replaced by "Approval merges past a default-branch trigger": a conflict no longer restarts the change; it reopens the tasks that own the conflicted files, or stops for replanning.
**Migration**: None; approval needs no new step.

### Requirement: Approval resumes a halted run
**Reason**: Replaced by "Halted runs resume after approval", whose sync-conflict scenario reopens the owning task instead of restarting.
**Migration**: None.
