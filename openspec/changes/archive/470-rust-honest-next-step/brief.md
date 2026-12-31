---
queue_item: rust-honest-next-step
queue_hash: sha256:6562b175348e17f786c928fc27e75e3eab00409152fcec1ab176b64dde4057ca
planner: null
date: 2026-12-31
---

### Goal

`osq show` and `osq status` name the change a waiting change waits for, and say so when no task runs.

### Context

On 2026-12-31 466 waited for 465, but osq said "waiting for 456", which had landed long before: a waiting change lies outside the project, so osq looked for 456 in the wrong folder. 469 waited too, and osq said "running". And 465 was stuck for 17 minutes while osq said "running", so nobody noticed.

### Requirements

- A waiting change names every change it still waits for, also those it waits for because both write one capability.
- An approved change with a task to do and none running says so.

### Non-goals

- A new state word in the JSON documents.
