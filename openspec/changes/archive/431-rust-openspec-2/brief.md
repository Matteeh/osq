---
planner: null
date: 2026-12-28
---

Depends on: rust-switch

### Goal

osq's parity checks compare it with OpenSpec 1.13.1, from September 2026. OpenSpec is at 2.4.2, and the weekly check against the latest version has failed since 2026-11-23. This change brings the comparison up to date and writes down where osq differs on purpose.

### Context

Measured on 2026-12-23 with 2.4.2 on a copy of the 38 living specs and changes 404 to 407:

- Without `--strict` everything passes. With `--strict` 37 specs and all four changes fail, every one on a single rule added in 1.14.1: a requirement text over 500 characters. 772 of 1,319 requirements are longer; the median is 596.
- Since 2.1.1 `openspec archive` writes a blank line after `## Purpose` in a spec it creates. `merge/base.rs` in the specs kernel does not. The archive comparison passes on 2.0.0 and 2.1.0 and fails on 2.1.1 and 2.4.2, in the cases `new-capability` and `second-change`.
- Since 1.14.2 OpenSpec warns, and fails under `--strict`, when a delta spec holds text that archiving does not carry into the living spec. Rust already refuses an unknown delta section.
- The rest of 2.x is about skills, presets and agent setup, which osq does not use.

### Requirements

- A living spec that Rust creates at archive has a blank line after `## Purpose`. Living specs that already exist keep their bytes.
- Rust validation refuses a delta spec holding text that archiving would drop, or the plan shows that it already does.
- osq does not adopt the 500-character limit. An ADR amending ADR 026 records that as a deliberate difference with the numbers above, and the validate parity check ignores that one finding and no other.
- The parity checks run against 2.4.2 as the pinned version, and the weekly job passes against the latest one.

### Non-goals

- Rewriting long requirements.
- OpenSpec skills, presets, stores and lifecycle actions.
- The TypeScript merge and validator.
