---
queue_item: rust-cut-wakes-loop
queue_hash: sha256:aef1192fe75dd0c01d99fb9aadcdc98937379f0449a1557123c441eaa4b767ba
planner: null
date: 2026-12-31
---

### Goal

When the change it waited for has archived, a waiting change starts at once, not up to 30 seconds later.

### Context

The loop cuts a waiting change into its worktree in a lane of its own. Nothing wakes the loop when that lane ends, because no watched file changes, so it sleeps until the next poll. Seen on 2026-12-31 in a trial with three small changes in a row: 68 seconds, of which 60 were these two waits. With the fix it took 4.

### Requirements

- The loop runs its next pass as soon as a cut has finished.
- A cut that fails is not tried again before the poll, so nothing spins.

### Non-goals

- Other lanes, whose ends already change watched files.
