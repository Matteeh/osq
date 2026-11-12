# Tasks

- [x] 1. When a stacked copy has no stacked-on file, the watcher waits instead of cutting it, and approval writes that file whole
- [x] 2. When a change's unmet dependency has landed on the default branch, its next step no longer waits for it
- [x] 3. When every unmet dependency of a blocked worktree change has landed, the watcher syncs the change and runs its next task or halts it
- [x] 4. When osq sync stops an active change for steering, it commits the stop on the change's branch so osq plan can steer it
