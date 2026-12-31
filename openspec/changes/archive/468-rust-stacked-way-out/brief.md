---
queue_item: rust-stacked-way-out
queue_hash: sha256:fa5ca6aca8a1e6334c319fb5027fe5c2be9e5bfdffba08917fecc1af45dc087f
planner: null
date: 2026-12-30
---

### Goal

A change that waits for another one never halts by mistake, and a person can get a halted one going again with the command osq names.

### Context

On 2026-12-30 465 waited for 457. While osq moved 457 to its branch, the branch had no approval yet, and 465 halted with `dependency_changed`. Then neither `osq retry 465 change` nor `osq approve 465` found 465, because both pass over waiting changes.

### Requirements

- A change that is being moved to its branch still counts as approved.
- `osq retry <id> change` works for a waiting change.
- `osq approve <id>` works for a waiting change that halted, as the halt's own text says.

### Non-goals

- The order in which changes run.
