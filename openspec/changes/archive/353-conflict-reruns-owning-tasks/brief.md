---
queue_item: conflict-reruns-owning-tasks
queue_hash: sha256:69f903e1bbe17a06581639e2b59344501142ceb2e15ed59c24d06cecb7163933
planner: null
date: 2026-10-26
---

### Goal

When merging the default branch into a change conflicts, osq keeps every done task whose files did not conflict and reruns only the tasks that own a conflicted file, plus the tasks after them. A conflict costs a task, not the whole change.

### Context

As of 2026-10-24:

- "Approval after a default-branch trigger" (spec-lint-and-approve, `src/core/spec/approve-default-branch.ts`) has two paths. Merge keeps done tasks and recertifies them on the merged tree ("Done tasks stay done"). Restart, taken for any `conflict` trigger, cuts `osq/<folder>` from the default branch's tip in `restartDefaultBranchBranch` (`approve-default-branch-restart.ts`), and every task runs again.
- 326 lost a complete, archived run that way. Its land conflicted on two hunks with 331: a clippy let-chain rewrite in `crates/features/land/src/land/sync.rs` (task 3's scope) and one `pub mod` line in `crates/kernel/storage/src/lib.rs` (tasks 2 and 3). Tasks 1, 4 and 5 owned none of the conflicted files, but all five ran again, about 2 hours. Earlier that day 326 had already restarted once over 334.
- Of 159 pairs of changes that ran at the same time between 2026-10-17 and 2026-10-24, 10 shared a code file, mostly re-export lists such as storage's `lib.rs` and `read/mod.rs`. So conflicts are rare and usually small, and rerunning everything is the worst possible cost for them.
- Task ownership of a file comes from each done task's resolved `scope`, as the scope audit already resolves it.

### Requirements

- On a `conflict` trigger, approve merges the default branch, takes the default branch's version of each conflicted file, and commits the merge on `osq/<folder>`, with no restart and no new branch.
- Each done task whose resolved scope holds a conflicted file is reopened, together with every task after the first reopened one. Its done marker is kept as a previous attempt, so the executor's prompt carries its result file, and the executor redoes the task's edits on top of the default branch's code.
- Every other done task stays done and is recertified on the merged tree, as the merge path does today.
- A conflicted file that no done task's scope holds still takes today's restart.
- `osq approve` prints which tasks were reopened and why, naming the conflicted files, for example `Reopened tasks 2 and 3 (crates/kernel/storage/src/lib.rs conflicted); tasks 1 kept`. `osq show` lists the reopened tasks as pending.
- Scenario tests cover: a conflict on one task's file that reopens that task and the later ones and keeps the earlier ones, a conflict on a file no task owns that restarts, and a reopened change that runs, archives and lands.

### Non-goals

- A merge agent that resolves conflicts itself; it can come later and try before tasks are reopened.
- Ordering changes so they do not conflict (`overlap-wait-survives-reapproval` and the ordering ADR).
- The Rust approve feature; `rust-approve-default-branch-steering` builds this rule Rust-first, and this item should match its texts.
