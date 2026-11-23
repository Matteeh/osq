---
title: "osq plan <id> --run plans a change headless in Rust"
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-runners, rust-harnesses, rust-vcs, rust-loop, cli-foundation, watcher-and-harness]
---
## Goal

Autopilot (ADR 033) needs a planner it can start without a human, and Rust
has none. TypeScript has one, `osq plan <id> --run` (ADR 019). This change
ports it for an unapproved change in the checkout:

- `plan <id> --run` starts a detached worker and records it running.
- The worker runs the planner on pi in a scratch worktree, copies back only
  the plan files, and appends a new `plan_ran` event.
- The lint feature reacts to that event, lints the change, finishes the
  `.run/plan-run.md` record as `ready` or `lint_red`, and appends
  `plan_linted`. That is the event autopilot's approve reaction will read.
- `osq approve` refuses a change while its planner runs.

The decisions taken with the human on 2026-11-21:

- the planner runs on pi, with the model `[planner]` names;
- `[planner]` must be named in `osq.toml`, with no default;
- lint is a reaction, so no feature calls another (ADR 022);
- steering a dead change in place is left out.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove each scenario below. The plan tests run the worker against a
committed fake pi in scratch git repositories, and the lint test delivers
`plan_ran` through `run_command`.

## Non-goals

- Autopilot itself, the `[autopilot]` table, the queue approval and the
  doctor check. Those are the queue items `rust-queue-approve` and
  `rust-autopilot`.
- Replanning a dead change that needs steering in its worktree (ADR 018).
  Steering stays a handoff.
- A Claude Code harness in Rust. Only pi plans.
- Showing the planner run in `osq show`, `osq status` or the inbox.
- The dashboard's Start planning button.
- Writing `auto-steer.md`, or reading any record of the TypeScript steering
  planner.

## Surface

- Added: `osq plan <id> --run [--notes <text>]` in Rust (flags), started detached.
- Added: `--worker` (internal flag), which the detached process gets.
- Added: event types `plan_ran` and `plan_linted` in a change's `change.jsonl`.
- Added: the refusal texts of rust-plan "Plan run checks" and "Plan run start", and rust-approve's live-planner refusal.
- Changed: `osq plan` now accepts `--notes` together with `--run`.

## Decisions

- ADR 019: the planner runs detached, in a scratch worktree of the checkout's `HEAD`, writes only plan files back, and never approves. Lint decides `ready` or `lint_red`.
- ADR 022: the plan feature never calls the lint feature. Lint reacts to `plan_ran`, and both read and write only through the storage kernel.
- ADR 023: each new step is a small named function, and `run.rs` orchestrates the IO.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: `.run/plan-run.md` keeps TypeScript's bytes, proven against TypeScript-printed fixtures. The two event types are new, and only Rust writes them.
- ADR 026: no OpenSpec CLI runs. The lint reaction uses the Rust lint checks.
- ADR 027: unchanged. A planner run is not a scheduled change.
- ADR 028: `--run` and `--worker` are arguments of the existing `plan` command, and the reaction is lint's `react`.
- ADR 029: `planner_named` is read from `osq.toml`, and the timeouts come from `timeouts`.
- ADR 030: the reaction is safe to rerun. It acts only while the record is `running`, and `run_command` delivers `plan_ran` when the worker's command ends.
- ADR 031: lint gating the planner's result is a reaction in the feature that owns lint.
- ADR 032: the worker is a separate process in its own process group. No async is added.
- ADR 033: this is the headless planner its Enforcement names `rust-plan-run`. Planning runs only with a named planner (decision 2), and `plan_linted` is the event its approve reaction will read (decision 5). Its `checks` gain nothing yet, because `rust-autopilot` adds them.

## Assumptions

- ADR 033 (change 398) lands first. This change depends on it in name only: no file is shared, and lint asks for the `ADR 033:` line above only once 398 is in `decisions/`.
- The planner's timeout and stall are the task timeout and stall in `timeouts`, 3600 seconds for osq, not TypeScript's `autoSteer.timeoutSeconds` of 1800. This avoids a new config key now.
- `--run` and `--worker` are left out of `plan`'s usage line and help, because the usage line is pinned by existing tests. Autopilot is the main caller. Make them visible in a later change if you want humans to use them.
- The worker's harness events go to `.run/events/planner.jsonl` of the change folder, as TypeScript's do.
- Only pi can plan, and your pi holds only a DeepSeek key, so a `[planner]` for osq would be pi with a DeepSeek model until another key is added to pi.
- `osq.toml` is not changed here. Naming a planner for osq's own repository is a step for when autopilot is turned on.

## Contract

The deltas below hold the contract:

- rust-core: the two event types.
- rust-storage: the plan-run record.
- rust-config: the named planner.
- rust-plan: the arguments, the checks, the worker and the start.
- rust-lint: the reaction.
- rust-approve: the refusal.

## Human steps

### Before approval

- Approve 398 (ADR 033) first, or together with this change.

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Event types", with `plan_ran`, `plan_linted`, their enums and the new scenario "Plan event lines". The existing scenarios are kept.
- `specs/rust-storage/spec.md`: ADDED "Plan run record".
- `specs/rust-config/spec.md`: MODIFIED "Config file" (the `planner_named` field) and ADDED "Named planner".
- `specs/rust-plan/spec.md`: MODIFIED "Plan arguments" (the existing scenarios are kept, and "Run argument refusals" is added), and ADDED "Plan run checks", "Plan run worker" and "Plan run start".
- `specs/rust-lint/spec.md`: ADDED "Plan run lint reaction".
- `specs/rust-approve/spec.md`: ADDED "Live planner refusal".

Shared files: tasks 4 and 5 both write `crates/features/plan/src/feature.rs`, `crates/features/plan/src/run.rs` and `crates/features/plan/src/run/**`. Task 5 runs after task 4, and the watcher recertifies task 4 when its verify still passes.
