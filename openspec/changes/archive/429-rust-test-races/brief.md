---
planner: null
date: 2026-12-28
---

### Goal

Two Rust tests no longer fail by chance on a busy machine, so they stop costing a task an attempt.

### Requirements

- The test of stopping a process group sends its signal only once the script has set its trap.
- The test of the background start reads the fake supervisor's record only once it is complete.

### Non-goals

- Longer limits, or running a failed test again.
