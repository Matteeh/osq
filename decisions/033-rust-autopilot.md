---
status: accepted
applies_to: [group:rust]
rule: With autopilot on, a human approves the queue once; osq plans and approves eligible items in parallel, keeps every gate and land mode, and stops for a human.
checks:
  - tests/rust-adrs.test.ts
  - crates/kernel/storage/tests/queue_approval.rs
  - crates/features/plan/tests/queue_approve.rs
  - crates/features/inbox/tests/inbox_queue.rs
  - crates/kernel/config/tests/planner_named.rs
  - crates/kernel/storage/tests/plan_run_record.rs
  - crates/features/plan/tests/plan_run_worker.rs
  - crates/features/plan/tests/plan_run_start.rs
  - crates/features/lint/tests/lint_plan_reaction.rs
  - crates/kernel/config/tests/config_autopilot.rs
  - crates/kernel/storage/tests/autopilot_records.rs
  - crates/features/plan/tests/queue_autopilot.rs
  - crates/kernel/loop/tests/pass_autopilot.rs
  - crates/features/approve/tests/approve_autopilot.rs
  - crates/features/doctor/tests/doctor_autopilot.rs
  - crates/features/inbox/tests/inbox_autopilot.rs
---
# 033. Rust autopilot

Date: 2026-11-21

## Status

Accepted by Mathias on approving change 398, rust-autopilot-adr, after a
decision session on 2026-11-21 recorded on the Notion Roadmap row
"Autopilot in Rust". It amends ADR 021 for group `rust`. ADR 021 still
governs the TypeScript autopilot.

Scope: this ADR governs every capability in group `rust`, the Rust crates, not
the TypeScript code under `src/`.

## Context

ADR 021 decides autopilot for the TypeScript watcher. Under it, one change
runs at a time, in queue order, and autopilot plans, approves and lands each
one itself. A halted change goes through a recovery ladder that ends in the
steering planner of ADR 018.

Since then, the Rust loop has changed what autopilot has left to do:

- ADR 027 runs approved changes in parallel when their dependencies are
  done and their scopes do not overlap.
- ADR 031 section 5 lands every `auto` change as a scheduled start
  (change 386). A `manual` change waits in ready to try for a human.
- The retry feature retries a dead task by itself up to
  `gates.autoRetries` (change 385).
- ADR 031 section 1 says autopilot's policy is reactions plus one hold, and
  the loop already reads `openspec/.run/autopilot-stop.md` as that hold.

What is left for autopilot is to plan an approved queue item with no change
yet, and to approve the plan when it is ready. A human approve tap for each
item adds no judgement that the queue session did not already give.

## Decision

1. **Off by default, per project.** A project turns it on with `enabled` in
   the `[autopilot]` table of its `osq.toml`. Without it, every queue item
   waits for `osq plan`, `osq approve` and `osq land` as before.
2. **The planner is named, never defaulted.** Autopilot starts only when
   `osq.toml` names the planner's harness and model itself, not through the
   planner role following the executor. With autopilot on and no named
   planner, autopilot starts nothing, and `osq doctor` fails with one line
   naming the missing keys.
3. **The queue approval is the human gate, as in ADR 021 decision 2.**
   `osq queue approve` records who approved and when, and the hash of every
   item's text, in `openspec/.run/queue-approval.md`, in the format the
   TypeScript command writes (ADR 025). An item whose text no longer matches
   its recorded hash, or that has none, is not approved. Autopilot never
   plans it, and the inbox says that the next `osq queue approve` covers it.
4. **Items run in parallel.** This departs from ADR 021 decision 3. An item
   is eligible when it is approved, has no change yet, and every item its
   `Depends on` line names has landed. Each pass, the schedule step starts
   the headless planner, `osq plan <id> --run` (ADR 019), for eligible items
   in queue order, at most `autopilot.maxPlanners` at once, so planning is
   a scheduled start like a land. Approved changes then run as ADR 027
   schedules them, with `maxConcurrency` and scope overlap as for any
   approved change.
5. **A ready plan is approved through `osq approve`.** The approve feature
   reacts to the planner's outcome event. When the outcome is `ready` and
   the change carries autopilot's marker, `.run/autopilot.md`, it approves
   the change through the same code as `osq approve`, with every gate that
   runs and never an override flag such as `--ignore-dirty` or `--base-ok`.
   The approval records that autopilot gave it under the queue approval.
   The planner never approves. The reaction is safe to rerun: a change that
   is already approved is left alone.
6. **Landing is the land mode's job.** This departs from ADR 021 decision
   7. Autopilot never runs `osq land`. An `auto` change lands as ADR 031
   section 5 schedules it. A `manual` change waits in ready to try. A land
   that stops stays a land stop, and the items that depend on it wait
   because their dependency has not landed.
7. **Every gate stays.** Lint, the approve gates, each task's `verify`, the
   change `verify`, the scope, test and dependency gates, the archive and
   land `check`, and any configured gate agent all run as they do without
   autopilot. A failed gate acts as it would with a human there.
8. **Recovery v1 is the retry feature, then a human.** This departs from
   ADR 021 decision 8. A dead task gets the automatic retries that
   `gates.autoRetries` allows, as without autopilot. There is no steering
   round. When the retries are spent, the change stays dead, and other
   items go on.
9. **An item stops on its change's own state.** A planner outcome other
   than `ready`, or a dead change whose retries are spent, stops that item.
   The inbox shows it as it shows that state today, with the one command
   that resumes it, such as `osq plan <id>` or `osq retry <id> <task>`.
   Autopilot writes no record of its own for an item.
   `openspec/.run/autopilot-stop.md` is written only for a stop that
   concerns the whole queue, such as a queue file osq cannot read. It holds
   every autopilot start and reaction until `osq queue approve` clears it.
   It never holds a start of an approved change.
10. **A human can always step in.** Turning autopilot off stops new planner
    starts and approvals and leaves every change where it is. Any command a
    human runs on a change works as without autopilot. Autopilot acts only
    on changes that carry its marker. All of its state is in files, so the
    loop picks it up again after a restart.

## Enforcement

- `tests/rust-adrs.test.ts` proves ADR 033 is accepted for group `rust`,
  names its checks and is linked from the index once.
- `crates/kernel/storage/tests/queue_approval.rs` proves the queue approval
  record keeps TypeScript's bytes and tells each item's approval.
- `crates/features/plan/tests/queue_approve.rs` proves `osq queue approve`
  records every item's hash and clears an autopilot stop, and `osq queue`
  shows each item's approval.
- `crates/features/inbox/tests/inbox_queue.rs` proves the inbox shows each
  item the approval does not cover.
- `crates/kernel/config/tests/planner_named.rs`,
  `crates/kernel/storage/tests/plan_run_record.rs`,
  `crates/features/plan/tests/plan_run_worker.rs`,
  `crates/features/plan/tests/plan_run_start.rs` and
  `crates/features/lint/tests/lint_plan_reaction.rs` prove the headless
  planner, its named harness and its outcome events.
- `crates/kernel/config/tests/config_autopilot.rs`,
  `crates/kernel/storage/tests/autopilot_records.rs`,
  `crates/features/plan/tests/queue_autopilot.rs`,
  `crates/kernel/loop/tests/pass_autopilot.rs`,
  `crates/features/approve/tests/approve_autopilot.rs`,
  `crates/features/doctor/tests/doctor_autopilot.rs` and
  `crates/features/inbox/tests/inbox_autopilot.rs` prove the `[autopilot]`
  table, `maxPlanners`, the planner start in the schedule step, the approve
  reaction, the queue stop, the doctor check and the inbox's planner item.

## Consequences

- A queue runs with nobody watching, several items at once, for one planner
  run per item.
- The quality of an unwatched build rests on the gates alone. A weak
  `verify` that a human would have caught at approval now runs.
- A stopped item waits until someone reads the inbox, while items that do
  not depend on it go on.
- Parallel planners cost more at once, and `maxPlanners` bounds that cost.

## Rejected

- **One change at a time, as in ADR 021.** The Rust loop already runs
  approved changes in parallel by their dependencies and scopes, and the
  queue's `Depends on` lines already say what must land first.
- **Autopilot landing changes itself.** The land mode, set by the planner
  and agreed at approval, already decides how each change lands.
- **The steering planner in the first version.** It is a later item. Until
  then, retries that run out need a human.
- **A default planner harness.** A planner that runs unwatched should be one
  the project chose, not whatever the executor happens to be.
- **Planning from a reaction.** An unplanned item has no change to deliver
  an event to, so planning is a scheduled start, as landing is.
- **An autopilot stop record for every item.** The change's own dead or
  planner state already says what stopped and how to resume it.
