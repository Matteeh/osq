---
queue_item: rust-database-adr-built
queue_hash: sha256:9d8bdae45c79321debbc404e2b79f1029a9fbb66abef53df0164843505d0568b
planner: null
date: 2027-01-02
---

### Goal

ADR 035 and the code say the same before the first project moves to the database.

### Context

The first version of the database leaves out some things ADR 035 describes. The state of osq moves, while the plan files stay in git. Someone who reads the decision today expects more than there is.

### Requirements

- An amendment names each difference between the decision and the code, and says what stays a goal.
- The list of checks names the tests that prove the parts that exist.

### Non-goals

- A new decision. Nothing that was decided is dropped.
