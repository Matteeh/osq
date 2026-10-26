---
queue_item: rust-plan-failures-block-dependents
queue_hash: sha256:62e13fcaee125bd8e99ba74251773415af4f05ce87a9f7f75a5ad6263f708743
planner: null
date: 2026-10-26
---

### Goal

One failing change should not stop the whole team's planning. Today any dead or regressed task anywhere refuses every `osq plan --next`, so several teams or lanes sharing a repository wait on each other's failures. A failure blocks only the queue items that depend on it, and a red default branch still blocks everything, because every change starts from it.

### Context

As of 2026-10-25:

- `crates/features/plan/src/next/select.rs` collects every active failure (`failures`) and refuses with `failure_message` before it picks an item; TypeScript does the same in `src/core/status/queue-planning.ts`.
- Queue items name their needs in a `Depends on` line, and queue slugs map to change ids through the queue state the plan feature already reads (`landed_ids`).
- Approve already waits for an approved change whose scope overlaps (170), so overlap is checked where real scopes exist.
- 342 (2026-10-25) died because main's Rust verify was red, a failure that would have killed any Rust change, related or not.

### Requirements

- An active failure refuses a queue item only when the item depends on the failing change's queue item, directly or through other items. The refusal names those failures with their retry commands, as today.
- A failure that shows the default branch's own verify is red still refuses every item. The plan decides which recorded reasons show that; 342's `blocked` death on a corpus test outside its scope is the case to cover.
- Every other active failure is listed in the planning prompt under a short `Active failures` heading, with its change, target, reason and retry command, so the planner sees it without being stopped.
- A named item (`osq plan --next <slug>`) follows the same rule.

### Non-goals

- The TypeScript `osq plan --next`; it keeps its global refusal until Rust replaces it.
- Telling languages apart for a red default branch; a later item, once queue items say which languages they touch.
- Overlap checks at planning time; approve owns them.
