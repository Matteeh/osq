---
queue_item: rust-mutants-memory
queue_hash: sha256:ad6cbade68efeb4ba3238efea5caf0879b2d3dee83a1f3a15538b2dd55d83ddb
planner: null
date: 2027-01-02
---

### Goal

The mutation check gives each process it starts a memory limit, so a broken mutant fails alone.

### Context

A mutant can make a test allocate without end. On 2026-12-31 a test used 13 of 15 GB and was killed, and 25 minutes later WSL stopped, probably for the same reason.

### Requirements

- `scripts/mutants-rust.sh` limits each process to about 10 GB, and `OSQ_MUTANTS_MEMORY_KB` changes that.
- A system that cannot set the limit runs the check without one.

### Non-goals

- A limit for agents or for normal test runs.
