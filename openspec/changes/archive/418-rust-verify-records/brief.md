---
queue_item: rust-verify-records
queue_hash: sha256:49e16515f957d120f5e1ed3eb51e6ccd059a2a7dce564e8a63e705c0c171a553
planner: null
date: 2026-12-28
---

### Goal

The second trial of Rust osq, on 2026-12-28, went through every step with nothing patched, and found two mistakes in how osq records a verify. The first one stops the automatic retry without a word.

### Context

- The run feature writes a dead marker's command between plain quotes, `command: "<verify>"`. A verify that holds a double quote or a backslash makes the marker's frontmatter invalid YAML, so rust-retry's dead reaction finds no reason and does nothing, and a human retry names the reason `dead`. It happens in `verdict.rs` three times and in `pre_spawn.rs` once. The archive feature writes the command as a JSON string already.
- The archive writes the `duration` of its `verify_ran` and `regressed` events in milliseconds. TypeScript writes seconds there, and `osq show` prints it as seconds, so 49 milliseconds read as 49 seconds.

### Requirements

- A dead marker's frontmatter reads back with the command as the task or proposal gives it, whatever characters it holds.
- A task whose verify holds double quotes gets the automatic retry any other task gets.
- The archive's durations are in seconds with two decimals, as TypeScript writes them.

### Non-goals

- The `verify_ran` of a sync, which TypeScript writes in milliseconds too.
- Rewriting markers and events that exist.
