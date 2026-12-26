---
queue_item: rust-opencode-harness
queue_hash: sha256:1abeb9661cad04f060aa1fac0eaf72ad91e115546627635cb4a6819b211f22ab
planner: null
date: 2026-12-22
---

### Goal

Rust osq can start only pi, while `osq.toml` names opencode as the executor, because osq's own work runs on the opencode-go quota. After the switch every task would be refused. Rust needs an opencode adapter before the switch.

### Context

Decided with the human on 2026-12-23: osq stays on opencode, so the adapter comes before the switch instead of moving the executor back to pi.

- TypeScript's adapter is `src/harness/opencode/opencode.ts` with `opencode-session.ts`; Rust's pi adapter is `crates/kernel/harnesses/src/pi/`, and the run feature starts it in `crates/features/run/src/feature/start.rs`.
- The Rust config kernel already names the `opencode` harness and reads `[opencode]` `bin` and `agent`; doctor already checks its program and version. The model's variant cannot be set yet.
- opencode leaves the last step's tokens out of its stream, so TypeScript reads them from `opencode session export` after the run.

### Requirements

- The Rust run feature starts opencode as the executor when `osq.toml` names it, with output files, adoption, stalls, timeouts and usage-limit pauses working as they do for pi.
- Token and cost records cover the whole run, the last step included.
- `osq.toml` can hold the model variant, and osq's own file holds the executor model and variant `osq.config.ts` holds.

### Non-goals

- opencode as the headless planner or the validator.
- Other harnesses: claude, codex and agy.
- Writing opencode's agent file from Rust `init`.
