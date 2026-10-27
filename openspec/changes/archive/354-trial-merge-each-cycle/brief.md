---
queue_item: trial-merge-each-cycle
queue_hash: sha256:ce09d3ca53d424302d472edaad3bb8cdd8a497077ca281647471713544fcc6df
planner: null
date: 2026-10-26
---

### Goal

A running change learns that it will conflict as soon as the conflict exists, not hours later at land. osq finds it itself with a trial merge, with no agent and no checkout, so little work is lost.

### Context

As of 2026-10-24:

- "Watcher sync" (watcher-and-harness) merges the default branch into a running change only before its first task, before a retried attempt, and before archive. Nothing compares a running change with changes that archived ahead of it and have not landed, and "Land refusals" makes the earlier archive land first.
- 326 and 331 conflicted from the moment 331 archived at 19:08. osq found it at 21:48, when `osq land 326` merged main, after all five of 326's tasks were done, so the whole run was lost.
- A trial merge needs no worktree. On git 2.34, `git merge-tree <base> <branch1> <branch2>` printed 326's conflict in 0.6 s, with conflict markers in `crates/features/land/src/land/sync.rs` and `crates/kernel/storage/src/lib.rs`. It also listed `Cargo.lock` and `openspec/specs/rust-storage/spec.md`, which land already rebuilds (lockfile since 262, living specs since 107). Since git 2.38, `git merge-tree --write-tree --name-only` reports conflicted paths directly with an exit code.

### Requirements

- Each watcher cycle trial-merges every change running in a worktree. It merges against the default branch's tip, and against each change that is archived but not landed and would land first under "Land refusals". It writes nothing to any branch, index or worktree.
- Conflicts in files osq rebuilds itself (living specs, and lockfiles that land rebuilds) do not count.
- A trial merge is done once per pair of tips: it reruns only when one of the two branches moves, so an idle cycle costs one ref read per change.
- On a counted conflict, osq records an event naming the other side and the conflicted files, and stops the change before its next task spawns as a sync conflict, so the existing conflict handling takes over. A task that is running is never interrupted.
- `osq show` and the inbox show the conflict, the other change or the default branch, and the files.
- The vcs adapter chooses `--write-tree` on git 2.38 or later and the older form otherwise. A git that supports neither makes doctor name the missing check, and the watcher records once that trial merges are off.
- Scenario tests cover: a conflict with the default branch found mid-run, a conflict with an archived earlier change found before land, a conflict only in a living spec or lockfile that is ignored, unchanged tips that do not merge again, and a running task left to finish.

### Non-goals

- Resolving the conflict or choosing which tasks to rerun; `conflict-reruns-owning-tasks` does that.
- Changing the land order or stacking.
- Semantic conflicts that merge cleanly; verify at sync and land still catches those.
- The Rust loop; it ports this when it ports watcher sync.
