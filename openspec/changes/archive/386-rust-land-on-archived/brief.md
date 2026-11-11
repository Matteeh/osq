---
queue_item: rust-land-on-archived
queue_hash: sha256:c97df6daac815b3fb8848f47b7a46407e917b4d4943d1bc21c2033fe709a3b58
planner: null
date: 2026-11-11
---

### Goal

A change the Rust loop archives waits for a human to run `osq land`, even when its plan says it may land by itself. ADR 031 section 5 makes landing the land feature's reaction to `archived` for a change whose land mode is `auto`.

### Context

As of 2026-11-11:

- 363 added the land mode: `land: auto | manual` and `try:` in the proposal, rust-specs `read_proposal_land`, core's `LandMode`, the `[land]` default in rust-config, and the Land and Try lines in show.
- Rust `osq land <id>` syncs, verifies, lands and runs the after-land command; it stops on a conflict or a red verify with a steering trigger.
- Changes land one at a time (ADR 027), in land order.

### Requirements

- The land feature reacts to `archived`: a change whose land mode is `auto`, from its proposal or the config default, is landed as `osq land <id>` lands it, when every change it depends on has landed.
- A `manual` change is left archived, and a stop is recorded as `osq land` records it and reported once.
- An archived `auto` change that waited for a dependency lands after that dependency does; say in the plan which event or pass brings it back.
- Tests cover auto, manual, the config default, a waiting dependency, a land stop and a second delivery, and add their files to ADR 031's checks.

### Non-goals

- A ready-to-try card in the inbox.
- Pushing to a remote; server mode owns that.
