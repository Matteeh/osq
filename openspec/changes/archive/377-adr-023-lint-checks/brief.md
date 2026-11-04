---
planner: null
date: 2026-11-03
---

Depends on: 376

### Goal

376 added the restriction lints and `allow-unwrap-in-tests` to ADR 023 as an amendment, with tests that pin them, but ADR 023's `checks` still lists only `tests/rust-adrs.test.ts`.

### Context

As of 2026-11-04:

- 376 (running) adds `tests/rust-workspace-lints.test.ts` and `tests/rust-clippy-settings.test.ts` and the `## Amendment, 2026-11-03` section of `decisions/023-rust-code-style.md`.
- `tests/rust-adrs.test.ts` and rust-core "Rust rebuild decisions" pin each Rust ADR's checks in a row.

### Requirements

- ADR 023's `checks` gains `tests/rust-workspace-lints.test.ts` and `tests/rust-clippy-settings.test.ts`, and the ADR checks test still passes.

### Non-goals

- Changing any lint.
