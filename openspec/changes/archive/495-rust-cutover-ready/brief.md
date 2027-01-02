---
queue_item: rust-cutover-ready
queue_hash: sha256:f48cbde1abd49ca0475d8e0e6429b770467f9a98792b9c4aa33718e2b2724b68
planner: null
date: 2027-01-02
---

### Goal

When this project moves to the database, every test still passes, on a developer's computer and on GitHub.

### Context

A rehearsal on a copy on 2027-01-02 moved 486 changes and took 7,534 files out of git. Ten Rust tests and two TypeScript tests then failed, because they read osq's own old records from the working tree. Git keeps those records in its history for good.

### Requirements

- Tests that read osq's old records take them from one fixed commit.
- The test that compares `osq.toml` with `osq.config.ts` accepts a `[state]` table.
- The TypeScript osq refuses a project whose state is in a database, so nothing writes a second truth.

### Non-goals

- The move itself.
