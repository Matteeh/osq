---
queue_item: rust-plan-run
queue_hash: sha256:7fbc18bd6fdd3dae7e351be4c1fe6b94938de0fc4edd2bec1af9ec42cf238783
planner: null
date: 2026-11-21
---

### Goal

Autopilot needs a planner it can start without a human. TypeScript has one (ADR 019, `osq plan <id> --run`, with `src/cli/plan-run.ts`, `plan-run-worker.ts` and `src/core/run/plan-run-record.ts`); the Rust plan feature only hands the prompt to a planning tool, and refuses `--notes` without `--run`.

### Context

- The Rust config kernel already has a `planner` role (`PlannerConfig`, which follows the executor when unset).
- ADR 019 decides the prompt, the agent role's environment (ADR 007), a scratch worktree for a change folder in the checkout, and the outcomes `ready`, `unchanged`, `lint_red`, `failed` and `timed_out`.

### Requirements

- `osq plan <id> --run [--notes <text>]` runs the planner harness headless on the same prompt `osq plan <id>` prints, records the run and its outcome the way TypeScript's plan-run record does, and lints the result.
- A planner harness and model must be named explicitly in `osq.toml` for `--run`; without them it refuses with one line naming the keys.
- The run is bounded by a timeout from config, and its child processes end within seconds when it is killed.

### Non-goals

- Autopilot itself.
- The dashboard's start-planning button (ADR 019's server side).
