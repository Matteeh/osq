---
queue_item: rust-autopilot-adr
queue_hash: sha256:5c0e9dc0f63370e3efa452560466c465307a616543ec57591dacfbeac52eb050
planner: null
date: 2026-11-21
---

### Goal

ADR 021 decides autopilot for the TypeScript watcher: one change at a time, and autopilot itself lands each change. ADR 031 makes autopilot in Rust reactions plus one hold, and Rust already lands `auto` changes (386) and retries dead tasks (385). The Rust autopilot needs its own decision before it is built.

### Context

Decided with the human on 2026-11-21 (Notion: Roadmap row "Autopilot in Rust"):

- Parallel: autopilot plans and approves every queue-approved item whose `Depends on` items have landed; ADR 027's scheduler and `maxConcurrency` run them.
- The human gate stays `osq queue approve` with item hashes, as in ADR 021.
- Landing is the land mode's job (`land: auto` or `manual`), not autopilot's.
- Recovery v1: when automatic retries are spent, the item stops with one stop record and the one command that resumes it; other items go on. The steering planner of ADR 018 is a later item.
- The planner harness and model must be named in `osq.toml`; with none, autopilot refuses to start and `osq doctor` fails. There is no default.
- Off by default per project.

### Requirements

- ADR 033, Rust autopilot, accepted for group `rust`, amends ADR 021 for that group with the decisions above, each as a numbered decision, and names the checks later items add.
- ADR 021 keeps governing the TypeScript autopilot.

### Non-goals

- Any code.
- The steering planner.
