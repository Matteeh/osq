## ADDED Requirements

### Requirement: Crash recovery through the loop
With the features `osq_cli::features` gives, the loop SHALL finish and archive
a change whose run was killed after its last task's done marker was written,
without a human. This proves rust-run "Ended task recovery", rust-loop "Lock
reaping" and rust-archive "Done reaction" together, which no feature crate can
do alone.

#### Scenario: Killed after the last marker
- **WHEN** a test builds a git repository with an `osq.toml` whose executor is `pi` with a `bin` that does not exist, and an approved change `001-a` with one task, a `.run/events/1.jsonl` with one `started` and one `exited` line, `.run/done/1`, an empty `.run/output/1.jsonl` and a `.run/running/1.pid` holding a pid that has exited started now, once as it is and once with a `done` line added to the events, and then twice calls `Loop::pass` and waits for its lanes
- **THEN** both times `openspec/changes/archive/001-a` exists, `openspec/changes/001-a` does not, and the archived `.run/events/1.jsonl` holds one `done` line
