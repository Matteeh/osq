---
queue_item: rust-lint-plan-slips
queue_hash: sha256:f7042ec87421908a866e91cf83674c0f26bdebde36327ce0783755f3bee2e004
planner: null
date: 2026-12-28
---

### Goal

Two planning mistakes pass `osq lint` and show up later. A lint finding shows them while the plan is still being written, without another rule to remember in PLANNER.md.

### Context

As of 2026-12-23:

- All eight tasks of 404 listed the change's own delta specs in `scope`. `osq approve` refused, since the new files were uncommitted, and with `--ignore-dirty` an executor could have edited the specs a human approved. One other task since 300 (306 task 1) scoped a change folder.
- Since 300, 19 of 312 pre-spawn verifies did not start as `verify_starts` said. The 14 looked at all declared `red` and passed. 405 task 3 did too: its verify names only a test that already exists.

### Requirements

- `osq lint` gives an error for a task whose `scope` covers a file in its own change folder, naming the task and the entry.
- `osq lint` gives a warning for a task that declares `verify_starts: red` when every test its verify names already exists and no earlier task of the change creates or changes one, naming the task and suggesting `green`.
- The plan measures the second check on the archive since 300 and leaves it out when most of its findings are wrong.

### Non-goals

- The same checks in TypeScript.
- Running a verify during lint.
