---
queue_item: rust-retry-dead-patch
queue_hash: sha256:6568346963f0fe9eb98a235feffbe0f23daf0e2ba407dd6e947dc453473d4201
planner: null
date: 2026-11-29
---

### Goal

When a task finishes its work but dies only on a gate, such as the test-scope gate (301 task 3, after 25 minutes), the retry starts from scratch and can time out. The dead patch is already saved (`.run/dead/<task>.patch`).

### Requirements

- With an opt-in config key, a retry of a task that died only on a scope or test gate starts from its dead patch minus the paths that broke the gate, and the prompt says so.
- Without the key, nothing changes.
- The plan measures, from `osq query`, how many dead attempts since 300 died only on such a gate.

### Non-goals

- Starting from the patch after a red verify.
