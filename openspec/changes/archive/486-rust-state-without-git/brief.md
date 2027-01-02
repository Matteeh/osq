---
queue_item: rust-state-without-git
queue_hash: sha256:2ae27784ada69ad6df4934ea0c09bb956e5ccf9701bd9b0c541d022cd75d83b7
planner: null
date: 2027-01-02
---

### Goal

With a database, osq's commits hold code, specs and plan files only, and a crash still never loses a finished task's commit.

### Context

ADR 035 section 1. Today osq finds a task whose commit is missing by the uncommitted done marker in git status. A database has no such trace, so the prototype noted beside a done or dead record that its commit was made. A task without a note newer than its record is committed on the next run, and a commit with nothing to add is no error.

### Requirements

- A dead task, a retry, a rejection, a land and a stop work when git has nothing to commit.
- A stacked change, a worktree and the checkout read the same state.
- Without a database every commit stays as it is.

### Non-goals

- Moving plan files out of git.
