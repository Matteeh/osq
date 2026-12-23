---
queue_item: rust-autopilot
queue_hash: sha256:bb6ee83e1fdf9bbc2e129d4112f40e29bd2afa214c9d36c975d4f68ed55483a6
planner: null
date: 2026-11-29
---

### Goal

Build ADR 033: with autopilot on, osq plans and approves every queue-approved item whose dependencies have landed, and the loop runs and lands them.

### Requirements

- An `[autopilot]` block in `osq.toml`, off by default.
- A reaction or schedule step starts `osq plan <id> --run` for each eligible item, approves a `ready` plan through the same code as `osq approve` with no override flags, and marks the change as autopilot's.
- A non-ready plan, spent retries or a stop on land writes one stop record for that item with the one command that resumes it; the inbox and `osq status` show it, and `osq queue approve` clears it.
- Autopilot refuses to start, and `osq doctor` fails, when the planner harness is not named in `osq.toml`.

### Non-goals

- The steering planner.
- Notifications beyond the inbox.
