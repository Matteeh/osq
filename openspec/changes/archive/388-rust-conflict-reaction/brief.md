---
queue_item: rust-conflict-reaction
queue_hash: sha256:7dee25b748d3c3b515200ef62bacc7cb1bc0328801ae83cc54462c1db1ad75e8
planner: null
date: 2026-11-11
---

### Goal

The Rust loop trial-merges every running change each pass and records `conflict_found`, and then nothing happens: the change runs on and fails at land. ADR 031 section 4 says what must follow, so a conflict costs minutes, not a run.

### Context

As of 2026-11-11:

- rust-loop "Pass conflicts" appends `conflict_found` with `against` and `paths` once per conflict that stays.
- ADR 031 section 4: a code conflict in files a task owns reopens that task and every task after it, as approval does since 347 and 353; a conflict in the change folder, or in a file no task's scope holds, stops the change for planning. The change later in land order yields.
- The sync kernel can merge and take the default branch's version of conflicted paths (353), and Rust approve reopens owning tasks for a steered change (347).

### Requirements

- The retry feature reacts to `conflict_found`: it syncs the change, and reopens the owning task and those after it, or writes the steering trigger that stops the change for planning, as section 4 says.
- A conflict against a change that has not landed yet waits; say in the plan how, since only the default branch can be merged.
- A second delivery, and a conflict already handled, change nothing.
- Tests build the conflicts in git repositories with osq worktrees, as the loop's conflict tests do, and add their files to ADR 031's checks.

### Non-goals

- The steering planner that replans a stopped change.
- Conflicts found at land; land already stops on them.
