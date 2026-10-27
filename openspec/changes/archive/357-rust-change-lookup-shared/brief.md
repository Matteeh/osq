---
queue_item: rust-change-lookup-shared
queue_hash: sha256:cedd4e3f258fdc7a76ad749f5dfc3700ee0bf30a524546ebd03d3109b21847b1
planner: null
date: 2026-10-26
---

### Goal

After 346, every Rust feature reads a change id through core's `parse_change_id`, but each crate still runs its own loop: list the changes, take the first one the id names in a location, else fail with its own not-found text. One storage-kernel lookup should do that step for every feature that lists `ChangeEntry` folders.

### Context

As of 2026-10-25:

- Approve, reject, lint, run, archive, retry, plan and show each filter a `ChangeEntry` listing by location and `ChangeId::names` on their own; land matches its own `WorktreeChange` list.
- The not-found texts differ per command because they match TypeScript's, which matters less once Rust osq replaces TypeScript.

### Requirements

- One storage-kernel function finds the first change an id names in a listing, for the locations the caller gives, and features call it in place of their own loops.
- Every Rust command that takes a change id fails with one not-found text that names the input and the accepted forms, as core's refusal does.
- Each command's existing lookup tests pass, with only the not-found texts changed.

### Non-goals

- How the listings are built (worktrees, stacked folders, git on or off), which stays with each feature.
- TypeScript's lookup.
