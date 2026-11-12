## MODIFIED Requirements

### Requirement: Stacked cut
With `vcs.enabled` and `GitVcs` selected, each watcher cycle SHALL, before it
lists changes, visit every active change in a stacked tree in numeric order,
skipping one that has `.run/regressed/change.md`. For each, it SHALL read
`.run/stacked-on` with `parseStackedOn` and the state of each line's
dependency through "Stack dependency state", and decide:

- a stacked copy with no `.run/stacked-on` file waits, unchanged, because
  approval writes that file last, whole, by renaming a finished temporary
  file into place, so a copy without it is still being written; a file with
  no line goes on to the rules below;
- a declared line whose dependency is `unapproved`, or `approved` or
  `archived` with a hash other than the recorded one, halts the change with
  `dependency_changed`;
- an overlap line whose change is `unapproved` is left out of the rest of
  the decision, because the conflict it guarded against is gone; an overlap
  line whose change is `approved` or `archived` stays in the decision
  whatever hash it records, because a re-approved change still rewrites
  what it shares until it lands;
- otherwise any `approved` dependency means the change waits, unchanged;
- otherwise, when every remaining dependency is `landed`, or none remains,
  the base is the default branch;
- otherwise the base is the `osq/<dependency>` branch of the first
  `archived` dependency, in line order, whose branch holds
  `<archive>/<other>` for every other `archived` dependency and for every
  `landed` overlap dependency. When none does, the change waits, unchanged,
  if any remaining line is an overlap line, and otherwise halts with
  `dependency_diverged`.

To cut, it SHALL create `osq/<folder>` at the base unless that branch
exists, add its worktree at the path "Worktree location" gives unless a
worktree has that branch, and run `vcs.prepare` there as approval does.
Unless the branch's tip already holds `<changes>/<folder>/.run/approved`, it
SHALL then replace the worktree's `<changes>/<folder>` with the stacked copy,
write `.run/base` there with the worktree's HEAD commit, and commit that
folder with subject `osq: <id> approved` and author `vcs.author`. Last, it
SHALL delete the stacked approval directory and log
`stacked <folder> on <base>: worktree <path>`. The same cycle SHALL then run
the change from its worktree. A cut that fails SHALL halt the change with
`stack_cut_failed` and the error's message, and SHALL keep the branch, any
worktree it added, and the stacked approval. After `osq retry <id> change`,
the next cycle cuts again and reuses the branch and worktree that exist. With `vcs.enabled` off, or under `NoVcs`,
the step SHALL do nothing.

#### Scenario: Chain approved at once
- **WHEN** `001-a` and `002-b`, with `depends_on: ["001"]`, are approved one after the other in a temporary repository and `runWatcherOnce` runs with an adapter that edits one file per task
- **THEN** `osq/001-a` ends with `osq: 001 archived`, `osq/002-b`'s first commit is `osq: 002 approved` whose parent is that archive commit and whose `.run/base` names it, `osq/002-b` ends with `osq: 002 archived`, the stacked approval directory is gone, and the checkout's files are unchanged

#### Scenario: Dependency still running
- **WHEN** `002-b` is stacked on `001-a` and `001-a` has a pending task that a cycle does not finish
- **THEN** no branch `osq/002-b` exists and `002-b` has no regression marker

#### Scenario: Dependency landed by hand
- **WHEN** `001-a` archived on its branch, a human squash-merges `osq/001-a` into `main` and commits, and a cycle runs
- **THEN** `osq/002-b` is cut from `main`'s tip and the log names `main` as the base

#### Scenario: Two dependencies on separate branches
- **WHEN** `003-c` depends on `001-a` and `002-b`, both archived on their own branches, and neither branch holds the other's archive
- **THEN** `003-c` halts with `dependency_diverged` and no branch `osq/003-c` exists

#### Scenario: Cut fails and resumes
- **WHEN** `vcs.prepare` exits 1 during the cut, then is fixed, and a human runs `osq retry <id> change`
- **THEN** the first cycle halts with `stack_cut_failed` and keeps the branch, the worktree at the path "Worktree location" gives, and the stacked approval, and the next cycle reuses that worktree and ends with exactly one `osq: <id> approved` commit on the branch and no stacked approval

#### Scenario: Flag off
- **WHEN** `vcs.enabled` is off and a stacked approval directory exists
- **THEN** a cycle creates no branch and writes nothing in that directory

#### Scenario: Overlapping changes approved at once
- **WHEN** `001-a` and `002-b`, both writing `orders` and with `depends_on: []`, are approved one after the other in a temporary repository and `runWatcherOnce` runs with an adapter that edits one file per task
- **THEN** `osq/002-b`'s first commit is `osq: 002 approved` whose parent is `osq/001-a`'s `osq: 001 archived` commit, `osq/002-b` ends with `osq: 002 archived` without a sync of the default branch, and the stacked approval directory is gone

#### Scenario: Overlap lines in the cut
- **WHEN** `003-c`'s `.run/stacked-on` holds only the overlap lines below, each with the hash recorded at approval, and a cycle runs
- **THEN** the cycle does what the table says:

| Overlap lines and their changes | Outcome |
|---|---|
| `001-a`, rejected on its branch | cut from the default branch, no halt |
| `001-a`, approved again under another hash | waits; no branch `osq/003-c`, no halt |
| `001-a`, still approved | waits; no branch `osq/003-c` |
| `001-a` and `002-b`, archived on separate branches | waits; no branch `osq/003-c`, no halt |
| `001-a` landed after `003-c` was approved, `002-b` archived on a branch without `001-a`'s archive | waits; no branch `osq/003-c` |
| `001-a` and `002-b`, both landed | cut from the default branch |

#### Scenario: Overlapped change approved again before it lands
- **WHEN** in a temporary repository `001-a`, writing `orders`, is approved into its worktree, `002-b`, also writing `orders`, is approved and stacked with an overlap line on `001-a`, then `001-a`'s approved hash changes as a steer and re-approval leave it, and `runWatcherOnce` runs with an adapter that leaves `001-a`'s task pending
- **THEN** after that cycle no branch `osq/002-b` exists, `002-b`'s stacked approval remains and `002-b` has no regression marker; once `001-a` is archived on its branch and squash-merged into `main` by hand, the next cycle cuts `osq/002-b` from `main`'s tip

#### Scenario: Stacked copy still being written
- **WHEN** `001-a` is approved into its worktree, `002-b`, with `depends_on: ["001"]`, is approved and stacked on it, `002-b`'s stacked copy, which holds `.run/approved`, then has its `.run/stacked-on` file removed, as a copy approval is still writing has none, and cycles run until `001-a` is archived on its branch
- **THEN** no cycle created a branch `osq/002-b`, the stacked approval directory is still there, and `002-b` has no regression marker; once the file is written back with the bytes approval wrote, the next cycle cuts `osq/002-b` with parent `osq/001-a`'s `osq: 001 archived` commit

### Requirement: Watcher sync
With `vcs.enabled` on and `GitVcs` selected, the watcher cycle SHALL run
`syncWithDefaultBranch` for a change running in a worktree, passing a progress
callback that logs each line, at three points and no others:

- Before it spawns a task, after the worktree check of "Worktree run" passes
  and before the scope audit, when no task of the change has a
  `.run/done/<n>` marker, or when the next task's attempt, as
  `readRetryContext` counts it from the task's events, is above 1: an
  attempt after an automatic retry, an `osq retry`, or a requeued
  recertification.
- Before it archives, after that worktree check passes and before
  `checkAndArchiveSpec`.
- For a `blocked` change, after that worktree check passes, when "Stack
  dependency state" reads every unmet dependency as `landed`: its branch
  lacks their archives only because it was cut before they landed. After a
  sync that merged, the cycle SHALL derive the change's state again and, when
  the change now has a pending task, start it in the same cycle. A dependency
  that is not `landed` leaves the change `blocked` with no sync.

It SHALL skip all three while `awaitedDependencies`, given the checkout's project
root, lists any entry for the change, because a stacked dependent's branch
holds its dependency's archive until the dependency lands. When the sync
stops, the watcher SHALL halt the change as "Worktree halt" says, with the
stop's `reason`, `requirement_changed`, `sync_conflict`, `sync_verify_red`,
or `sync_failed`, and the stop's message as the detail. The first three are
steering triggers, so the watcher then leaves the change alone as "Watcher
leaves a change that needs steering" says. It SHALL then spawn nothing and archive nothing for that change in
that cycle. Any other error the sync throws SHALL halt it the same way with
`sync_failed`. After a sync that merged, the cycle SHALL derive the change's
state again before it picks the task.

#### Scenario: Sync before the first task
- **WHEN** a commit adding `src/other.txt` lands on the default branch after a change is approved into a worktree, and a watcher cycle runs
- **THEN** the branch holds `osq: <id> sync main` before `osq: <id> task 1 verified`, and `src/other.txt` existed in the worktree when the adapter spawned task 1

#### Scenario: No sync between tasks
- **WHEN** the default branch gains a commit after task 1 of a two-task change is verified
- **THEN** task 2 spawns with no sync commit after task 1's commit, and `osq: <id> sync main` comes after task 2's commit and before `osq: <id> archived`

#### Scenario: Conflict halts the change
- **WHEN** the default branch changes the same line of a file that the change's only task changed, after the task is verified and before archive
- **THEN** `.run/regressed/change.md` has reason `sync_conflict` and names the file, no `osq: <id> archived` commit exists, and the worktree's HEAD is the task's commit

#### Scenario: Stacked dependent waits for its dependency
- **WHEN** `002` was cut from `001`'s archive commit, `001` has not landed, and the default branch moved
- **THEN** `002` runs and archives with no sync commit on its branch

#### Scenario: Dependency lands during the dependent's run
- **WHEN** `002` was cut from `001`'s archive commit, and while `002`'s task runs the default branch gains an unrelated commit and `osq land 001` lands `001`
- **THEN** `002` archives after `osq: 002 sync main`, and `osq land 002` then lands it

#### Scenario: Red verify before archive needs steering
- **WHEN** the default branch gains a commit that makes the only task's `verify` exit 1, after the task is verified and before archive
- **THEN** `.run/regressed/change.md` has reason `sync_verify_red`, and later cycles write no commit and spawn nothing for the change

#### Scenario: Sync before a retried attempt
- **WHEN** a two-task change approved into a worktree has task 1 verified, task 2's first attempt reads `src/tool.txt` as `broken\n` and dies with `verify_red`, the default branch then gains a commit changing `src/tool.txt` to `fixed\n`, and task 2 is retried the row's way
- **THEN** task 2's second attempt reads `src/tool.txt` as `fixed\n`, the branch's subjects after `osq: <id> task 1 verified` are, in order, `osq: <id> task 2 dead, reason verify_red`, `osq: <id> sync main`, `osq: <id> task 2 verified` and `osq: <id> archived`, and the archived folder holds `.run/done/2`

| Retry | gates.autoRetries |
|---|---|
| automatic | 1 |
| `osq retry <id> 2` | 0 |

#### Scenario: Sync stop before a retried attempt
- **WHEN** a two-task change approved into a worktree has task 1 verified, task 2's first attempt dies with `verify_red`, the default branch then gains a commit writing task 1's file with other content than task 1 wrote, and `gates.autoRetries` is 1
- **THEN** `.run/regressed/change.md` has reason `sync_conflict` and names that file, task 2 spawned once, and later cycles spawn nothing for the change

#### Scenario: Dependency landed after the dependent was approved
- **WHEN** `002-b`, with `depends_on: ["001"]`, is approved into its worktree while `001-a` is unapproved, then `001-a` is approved, archived on its branch by `runWatcherOnce`, and squash-merged into `main` by hand, and a cycle runs
- **THEN** `osq/002-b` holds `osq: 002 sync main` before `osq: 002 task 1 verified`, and `openspec/changes/archive/001-a` existed in `002-b`'s worktree when the adapter spawned `002-b`'s task

#### Scenario: Unlanded dependency still blocks
- **WHEN** the same `001-a` is archived on its branch but not merged into `main`, and a cycle runs
- **THEN** `osq/002-b` has no `osq: 002 sync main` commit, the adapter never spawned a task of `002-b`, and `002-b` has no regression marker

#### Scenario: Landed dependency changed a requirement the dependent rewrites
- **WHEN** `001-a` and `002-b` both modify requirement "Order totals" of capability `orders`, `002-b`, with `depends_on: ["001"]`, was approved into its worktree while `001-a` was unapproved, and `001-a` then archived and was squash-merged into `main`, and a cycle runs
- **THEN** `002-b`'s `.run/regressed/change.md` has reason `requirement_changed` and names `orders: Order totals`, `deriveSteering` gives `002-b` one trigger with target `change` and trigger `requirement_changed`, and the adapter never spawned a task of `002-b`
