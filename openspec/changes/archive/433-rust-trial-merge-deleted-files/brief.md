---
planner: null
date: 2026-12-29
---

### Goal

With git older than 2.38, a file that one side deletes and the other side never changed is not a conflict.

### Context

On 2026-12-29, 432 landed and deleted 13 files on main. 420 never touched them, yet the watcher stopped it with `sync_conflict` naming all 13. The machine has git 2.34.1, so `trial_merge` used its older form, which counts every `removed in` section as a conflict. A retry cleared it.

### Scope

`crates/kernel/vcs/src/git/trial.rs` and its test only. A file one side deletes and the other changes stays a conflict.
