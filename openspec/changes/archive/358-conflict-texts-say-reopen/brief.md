---
queue_item: conflict-texts-say-reopen
queue_hash: sha256:78df7556a85c545f622736f3706a10832cc4e72513c6d836cd997f75718a9a09
planner: null
date: 2026-10-26
---

### Goal

After 347 (Rust) and 353 (TypeScript), approving past a conflict merges the default branch and reopens only the tasks that own a conflicted file. The sync conflict message and the steering prompt still say approval restarts the change and every task runs again. Make them say what happens.

### Context

As of 2026-10-26:

- Sync conflict stop: `{folder}: {paths} conflict with {default}; run osq plan {id}, and approving the revised plan restarts osq/{folder} from {default}`, in `crates/kernel/sync/src/text.rs` and `src/core/vcs/sync-main.ts`.
- Steering prompt lines: `Approval restarts osq/<folder> from <default branch>, and every task runs again.` and `Every task runs again after the restart. Revise any task the conflict shows is wrong.`, in `src/cli/plan-steer.ts` and `crates/features/plan/src/steer/prompt.rs`.
- Rust tests and goldens pin these texts (`crates/kernel/sync/tests/`, `crates/features/land/tests/land_sync.rs`, plan steer goldens), and TypeScript tests pin them too.

### Requirements

- The sync conflict stop says that approving the revised plan reopens the tasks that own the conflicted files.
- The steering prompt tells the planner that approval keeps done tasks whose files did not conflict, reopens the owners and the tasks after them, and stops when no task owns a conflicted file, so the plan must give each conflicted file an owner.
- TypeScript and Rust print the same texts; goldens printed from `dist` are refreshed.

### Non-goals

- Changing what approval does on a conflict.
