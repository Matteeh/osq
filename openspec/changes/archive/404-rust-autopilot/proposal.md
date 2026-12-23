---
title: Rust autopilot plans and approves queue items
depends_on: ["398", "399", "400"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-runners, rust-harnesses, rust-vcs, rust-specs, rust-lint, rust-show, cli-foundation, status-inspection, spec-lint-and-approve]
---
## Goal

ADR 033 decides how autopilot runs on the Rust loop. 398 accepted it, 399
added the headless planner, and 400 added the queue approval. This change
builds autopilot itself:

- An `[autopilot]` table in `osq.toml` turns it on, off by default, with
  `maxPlanners` bounding the planners that run at once.
- Each loop pass starts one autopilot step, `queue --autopilot`, when
  autopilot may plan. The step makes the change folder of each
  queue-approved item whose dependencies have landed, marks it as
  autopilot's in `.run/autopilot.md`, and starts its planner with
  `plan <folder> --run`.
- The approve feature reacts to `plan_linted`. When lint found an
  autopilot change ready, it approves the change through the same code as
  `osq approve`, with no override flag. The loop then runs the change and
  lands it as its land mode says.
- An item stops on its change's own state, as ADR 033 decision 9 says. The
  inbox shows a planner that did not get the plan ready as
  `autopilot planner <outcome>` with `osq plan <id>`. A dead change shows
  as it does today. A queue that does not read writes the whole-queue stop
  `openspec/.run/autopilot-stop.md`, which `osq queue approve` clears.
- `osq doctor` fails, and autopilot starts nothing, while `osq.toml` names
  no pi planner or git is off.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove each scenario below: the config and storage tests read text
and TypeScript-printed fixtures, the plan tests run the step in scratch git
repositories with a program that stands in for the planner, the loop and
approve tests deliver through `run_command` and `Loop::pass`, and the
doctor and inbox tests run their features. Task 8's own verify runs
`tests/rust-adrs.test.ts`.

## Non-goals

- The steering planner (ADR 018). A dead change whose retries are spent waits for a human.
- Notifications beyond the inbox.
- Landing. Autopilot never runs `osq land`. Land mode does that (ADR 031 section 5).
- A per-item stop record. ADR 033 decision 9 replaced it with the change's own state.
- Showing autopilot in `osq status` beyond the stop line it already prints.
- Turning autopilot on for osq's own repository. `osq.toml` is not changed.
- Planner harnesses other than pi, and planning with git off. Both follow from 399's `plan --run`.

## Surface

- Added: `[autopilot]` table in `osq.toml`, with `enabled` (default `false`) and `maxPlanners` (default `1`) (config keys).
- Added: `queue --autopilot` (internal argument, kept out of usage), which the loop runs.
- Added: Rust writes `.run/autopilot.md` in a change folder autopilot made, in TypeScript's format.
- Added: Rust writes `openspec/.run/autopilot-stop.md` with the reason `queue_unreadable`.
- Added: `osq doctor` line `autopilot`, printed only with autopilot on.
- Added: inbox planning line `— autopilot planner <outcome> — osq plan <id>`, with the JSON key `autopilotPlanner` (`outcome`).
- Changed: `osq queue approve` prints `Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue` when autopilot is off, as TypeScript does.

## Decisions

- ADR 022: no feature calls another. The plan feature plans and starts planners, the approve feature approves from its own reaction, and the loop only runs `queue --autopilot` through `run_command`.
- ADR 023: each step is a small named function in its own module: `blocks/autopilot.rs`, `read/autopilot.rs`, `queue/autopilot.rs`, `pass/autopilot.rs`, `approve/autopilot.rs`, `doctor/autopilot.rs`.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: `.run/autopilot.md` and `autopilot-stop.md` keep TypeScript's bytes, proven against TypeScript-printed fixtures.
- ADR 026: no OpenSpec CLI runs.
- ADR 027: unchanged. An approved autopilot change is scheduled like any approved change.
- ADR 028: `--autopilot` is an argument of the existing `queue` command, and the approval is approve's `react`.
- ADR 029: `[autopilot]` is read in the config kernel, strict about unknown keys. `maxPlanners` has no TypeScript counterpart.
- ADR 030: the approval reaction is safe to rerun. An approved change, or one whose folder left the checkout, is left alone, and a refused approval keeps the event for a later delivery.
- ADR 031: planning is a scheduled start like a land. The autopilot stop holds only autopilot's own start and approval.
- ADR 032: the autopilot step runs on its own lane thread, like a land lane. The planner runs detached in its own process group, as 399 made it.
- ADR 033: this is the item its Enforcement names `rust-autopilot`, decisions 1, 2, 4, 5, 9 and 10. Its `checks` gain the headless planner's tests and this change's tests, and both not-enforced bullets go.

## Assumptions

- The brief asked for one stop record per item. ADR 033 decision 9, accepted in 398, replaced that: an item stops on its change's own state, and `autopilot-stop.md` is kept for a queue that does not read. The inbox's `autopilot planner <outcome>` line is how a stopped planner shows.
- `osq status` already prints the autopilot stop line and each change's state, so it gains nothing here.
- Planner starts write no watch log line. The autopilot lane is logged only when it fails, so a pass that starts nothing stays quiet. A started planner shows in its `.run/plan-run.md` and in `osq queue` as planned.
- A refused autopilot approval, such as uncommitted changes in task scope or HEAD off the default branch, fails the reaction on every delivery until the cause is fixed. The watch log names it each time, and `osq approve <id>` by hand shows the same refusal.
- A usage pause holds planner starts, as it holds task starts and as TypeScript's autopilot waits on one.
- `maxPlanners` defaults to 1, so a project that turns autopilot on plans one item at a time unless it raises it.
- The unreadable-queue stop's command is `osq queue approve`, since that is what clears it. TypeScript writes `osq queue`.
- Approve now reacts to an event, so delivery writes `.run/delivered/approve` cursors. A prototype of the reaction passed every workspace test, so no pinned test changes for it.

## Contract

The deltas below hold the contract:

- rust-config: the `[autopilot]` table and `autopilot_blocker`.
- rust-init: the template lists the `[autopilot]` keys.
- rust-storage: the marker record and the stop writer.
- rust-plan: the autopilot step, its argument, and `queue approve`'s autopilot line.
- rust-loop: the autopilot lane, and what the stop holds.
- rust-approve: the approval reaction.
- rust-doctor: the autopilot line.
- rust-inbox: the autopilot planner item and its JSON.
- rust-core: ADR 033's checks.

## Human steps

### Before approval

None

### After landing

- To try autopilot on a project, add `[autopilot]` with `enabled = true`, a `[planner]` table naming pi and a model, and `[vcs]` with `enabled = true` to its `osq.toml`, run `osq doctor`, then `osq queue approve`.

## Delta

- `specs/rust-config/spec.md`: ADDED "Autopilot settings" and "Autopilot blocker"; MODIFIED "Config file" (the `autopilot` key), its scenarios kept.
- `specs/rust-init/spec.md`: MODIFIED "Init config file", its scenarios kept and "Config template lists autopilot" added.
- `specs/rust-storage/spec.md`: ADDED "Autopilot marker record" and "Autopilot stop writer".
- `specs/rust-plan/spec.md`: ADDED "Autopilot planner starts"; MODIFIED "Queue arguments" (its scenarios kept, and "Autopilot step argument errors" added) and "Queue approve" (the autopilot line, "Queue approved" reworded, "Queue approved with autopilot on" added).
- `specs/rust-loop/spec.md`: ADDED "Autopilot starts"; MODIFIED "Pass holds", its scenario kept.
- `specs/rust-approve/spec.md`: ADDED "Autopilot approval".
- `specs/rust-doctor/spec.md`: ADDED "Doctor autopilot check".
- `specs/rust-inbox/spec.md`: ADDED "Autopilot planner items"; MODIFIED "Inbox JSON" (the `autopilotPlanner` key), its scenario kept.
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions", with ADR 033's new checks.

No file is shared between tasks.
