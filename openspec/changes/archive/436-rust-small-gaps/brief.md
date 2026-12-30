---
queue_item: rust-small-gaps
queue_hash: sha256:6279d16901146d38ac0193954747ce002af5490b44b58fd4ab6fe14216848875
planner: null
date: 2026-12-29
---

### Goal

The small things a person meets first are right in Rust osq: its version, its help and what doctor says.

### Context

Found on 2026-12-29, the first day the human's own terminal ran Rust osq. `Cargo.toml` still says `0.0.0` and `package.json` says `0.3.0`, so every commit Rust osq writes ends with `Osq-Version: 0.0.0`, and `osq status` says `osq v0.0.0 (rust)`. `osq --version` and `osq help` are refused as unknown commands; only `osq --help` works. `osq --help` says doctor checks "the configuration and the pi harness", but doctor checks whichever harness is configured. Doctor's `planning-prices` warning names `<synthetic>`, which Claude Code writes for messages no model made.

### Requirements

- Rust osq is version 0.4.0, set once in the workspace's `Cargo.toml`. Its commits, its `started` events and the watcher's record say so.
- `osq --version` prints the version, and `osq help` prints what `osq --help` prints.
- The help line of doctor names no harness.
- Doctor's `planning-prices` leaves out `<synthetic>`.

### Non-goals

- A release or a tag, which the human makes.
- `osq help <command>`.
- Changing the versions old commits and events hold.
- Prices for real models, which the human sets in `osq.toml`.
