# Tasks

## 1. Building blocks

- [x] 1. When an event line has the type lock_reaped or stray_stopped, core reads it into its Event variant and writes it back unchanged
- [x] 2. When the harnesses kernel stops a recorded process group, it sends TERM, waits up to the grace, and sends KILL only to a group still alive

## 2. Reaping in the loop

- [x] 3. When the loop kernel reaps a change, it reaps each running lock whose holder is gone or stale, appending one lock_reaped event per lock and leaving the lock
- [x] 4. When the loop kernel reaps a change, it stops each recorded process group whose task has no kept lock, appends stray_stopped, and never signals an unrecorded process
- [x] 5. When the loop runs a pass, housekeeping reaps every active change, a change whose next task holds a running lock stays busy, and the report gives the reaped locks, stopped groups and stale deadline

## 3. The run feature's reaction

- [x] 6. When a lock_reaped event reaches the run feature, it records the task dead with TypeScript's reaped marker, commits it in a worktree, and removes the lock

## 4. ADR checks

- [x] 7. When osq reads ADR 032, its checks name the group stop, reaping and reaped lock tests, section 5 says the change lock needs no reaping, and reaping leaves its open list
