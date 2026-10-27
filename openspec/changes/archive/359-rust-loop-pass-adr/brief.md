---
queue_item: rust-loop-pass-adr
queue_hash: sha256:39ccf5f2254e0084c1d5f8f46971f44547481f7b6562934830ec80a675652442
planner: null
date: 2026-10-26
---

### Goal

The Rust loop is the last thing between osq and the switch to Rust. Its design was agreed in a session on 2026-10-24 and 2026-10-25, and it is written down only in Notion. An accepted ADR makes it binding for every loop item after this one.

### Context

As of 2026-10-26:

- The Notion page "Loop design brief (2026-10-24)" under OSQ > Roadmap holds the agreement: a thin loop on ADR 030 reactions, five kinds of automatic action (schedule, gate, reaction, hold, housekeeping), the pass order, one writer per change through `.run/delivery.lock`, trial merges each pass, and the answers to Q1–Q5 and Q7 (land mode `land: auto | manual` with `try:`, six agent hook points, gate agents report and osq decides, independent reactions, lock waits by holder, one scope-audit gate).
- Q4 makes the validator a gate at `before_land` by default, which departs from ADR 010 ("never stops or changes the change").
- ADR 030 (326) is the reactions backbone; ADR 027 is the start rule; ADR 006 says a gate blocks or is removed.
- Every ADR ships with its enforcement (Roadmap page, "Enforcement to build").

### Requirements

- `decisions/031-rust-loop-pass.md` records the five kinds, the pass order, the single-writer lock and how long a command waits for it, conflict handling, the land mode, and the agent hook points with how a gate agent's findings decide, each as the brief's answers say.
- ADR 010 is amended so the validator may run as a gate where config says so.
- The ADR names its enforcement: the items that build each piece, and the checks that keep the loop thin (no loop code that a feature reaction could own).
- The ADR's rule is short enough for `osq lint`, and `osq spec`/the ADR index list it.

### Non-goals

- Threads, async and supervision; `rust-loop-runtime-adr` decides those.
- Building any of it.
