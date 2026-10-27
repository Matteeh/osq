---
queue_item: rust-proposal-land-mode
queue_hash: sha256:01926face9a78a8c114bb9c6680c3d0f162c5eecd2794168be8e76e1c6e8bf2e
planner: null
date: 2026-10-26
---

### Goal

The loop will land a change by itself only when its planner said it may. Loop design brief Q1: the proposal says `land: auto` or `land: manual`, with an optional `try:` that says how a human tries a manual change. Lint checks it now, so plans carry it before the loop reads it.

### Context

As of 2026-10-26:

- Proposal frontmatter already holds linted keys such as `verify` and `check`; the specs kernel parses it and the lint feature reports findings (334: JSON shape).
- Q1: `osq lint` rejects any other land value; `osq.toml` holds the default; approve's view shows the mode so approving also agrees to it. `try:` is a command or text a future preview reads.

### Requirements

- The specs kernel reads `land` and `try` from a proposal's frontmatter; a missing `land` takes the config default.
- `osq lint` fails on a `land` value other than `auto` or `manual`, and on a `try` that is set while `land` is `auto`.
- The config kernel reads the default from `osq.toml`, and `osq init`'s commented `osq.toml` lists it.
- `osq show` prints the land mode, and `try` when set.
- `PLANNER.md`'s managed block tells planners when to choose `manual`.

### Non-goals

- The loop acting on it, and a "ready to try" state.
- TypeScript lint.
