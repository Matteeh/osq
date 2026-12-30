---
queue_item: rust-tests-under-load
queue_hash: sha256:4fed4fe98a17b1c551e46c670177fcefb63e94386a3adb7f011b35abb4734963
planner: null
date: 2026-12-30
---

### Goal

A change does not die or halt because the machine is busy.

### Context

On 2026-12-30 change 453 died twice while other checks ran beside it: a test's fake formatter waits one second for a file, and `git add` has ten seconds. Three more tests failed the same way that day: `command_that_times_out` in the archive crate, and `verify_record_while_running` and `follow_resets_the_stall_clock_for_every_line` in the harnesses crate.

### Requirements

- Each of the four tests proves the same thing with waits that a busy machine meets.
- git has a minute in this repository.

### Non-goals

- Retrying failed tests, or a new default for other projects.
