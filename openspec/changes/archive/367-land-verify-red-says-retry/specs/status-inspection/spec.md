## MODIFIED Requirements

### Requirement: Next step detail and format
`detail` SHALL be `do the steps before approval first` for a
`ready-for-approval` change with steps before approval, `waiting for <ids>` for
`blocked`, `needs steering` for a `dead` change whose derived state has
`steering`, except that it SHALL be `needs steering, or osq retry <id> change
if the red verify came from outside the change` when that state's first
trigger targets `change` with trigger `regression` and reason
`sync_verify_red`, `archive commit failed` for a `dead` archived change
whose archive commit failed, `not landed` for `archived`, `paused until <time>` for a `running`
change whose `readActivePause` returns a pause, with `<time>` from
`formatPauseUntil`, and null otherwise. `formatNextStep`
SHALL render the state with spaces for hyphens, then ` (<detail>)` when set,
then ` — <command>` when set.

#### Scenario: Failed verification
- **WHEN** an archived change's latest `verification_recorded` outcome is `failed`
- **THEN** `formatNextStep` renders `landed`

#### Scenario: Steering format
- **WHEN** change 007 needs steering
- **THEN** `formatNextStep` renders `dead (needs steering) — osq plan 007`

#### Scenario: Not landed format
- **WHEN** change 007 is archived and the default branch does not hold it
- **THEN** `formatNextStep` renders `archived (not landed) — osq land 007`, and `osq show 007` prints `Next: archived (not landed) — osq land 007`

#### Scenario: Paused format
- **WHEN** approved change 007 has a pending task and its `.run/paused.md` holds task `1` until `2099-01-01T09:30:00.000Z`
- **THEN** `formatNextStep` renders `running (paused until 2099-01-01 09:30 UTC) — osq show 007`, `osq show 007` prints `Next: running (paused until 2099-01-01 09:30 UTC) — osq show 007`, and `osq status` prints `  next: running (paused until 2099-01-01 09:30 UTC) — osq show 007` under the change

#### Scenario: Passed pause format
- **WHEN** the same change's `.run/paused.md` holds until `2000-01-01T00:00:00.000Z`
- **THEN** `formatNextStep` renders `running — osq show 007`

#### Scenario: Red verify after sync next step
- **WHEN** change 001 archived in its worktree, the default branch then added a file that makes its verify exit 1, and `osq land 001` stopped with `sync_verify_red`
- **THEN** `readNextStep` for its archived folder is `dead` with command `osq plan 001` and detail `needs steering, or osq retry 001 change if the red verify came from outside the change`, and `formatNextStep` renders `dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001`

### Requirement: Steering inbox items
A change whose derived state has `steering` SHALL have exactly one needs-you
item and at most one dispatch item. The needs-you item SHALL be the halt item
of its first trigger's target (`change-regressed` for `change`, else
`task-dead` or `task-regressed` for that task), with command `osq plan <id>`
and `steering: { trigger, reason }` from that trigger; for a `blocked` trigger
it SHALL also carry `blocked: { need }` as "Blocked inbox items" says. Every
other halt item of that change SHALL be left out. Its text row SHALL be
`<row> — needs steering: <trigger> (<reason>) — osq plan <id>`, where `<row>`
is the task row for a task target and `  <id>: <title>` for the change target,
and a blocked trigger adds `: <need>` after `(<reason>)`, with whitespace in the
need collapsed to single spaces. When the item has no task, no `autoSteer`,
and steering trigger `regression` with reason `sync_verify_red`, the row SHALL
end `— osq plan <id>, or osq retry <id> change if the red verify came from
outside the change` instead. In `osq inbox`, the item's card SHALL print
`  needs steering: <describeTrigger>` on the line after `  why:`.

#### Scenario: One item for a change with two triggers
- **WHEN** an approved change has a `verify_red` change regression and a stuck task 2
- **THEN** `osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "regression", reason: "verify_red" }` and command `osq plan <id>`, and no item for task 2

#### Scenario: Stuck task row
- **WHEN** task 1 of change 002, titled `First dead`, is stuck with reason `verify_red`
- **THEN** its text row is `  002: <title> — task 1: First dead — needs steering: stuck (verify_red) — osq plan 002`

#### Scenario: Steering card
- **WHEN** `osq inbox` prints the card of a change whose task 3 is blocked
- **THEN** the card's line after `  why:` is `  needs steering: task 3 blocked (blocked)`

#### Scenario: Red verify after sync row
- **WHEN** change 001, titled `Order flow`, archived in its worktree and `osq land 001` stopped with `sync_verify_red`
- **THEN** `osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "regression", reason: "sync_verify_red" }` and command `osq plan 001`, and its text row is `  001: Order flow — needs steering: regression (sync_verify_red) — osq plan 001, or osq retry 001 change if the red verify came from outside the change`

### Requirement: Planner start eligibility
`canStartPlanner(next, location, config)` in
`src/core/status/plan-run-eligible.ts` SHALL be true only when `location` is
`active`, `vcs.enabled` is true, and `next.state` is `unplanned` or
`ready-for-approval`, or is `dead` with a detail that starts with
`needs steering`. It SHALL read nothing else.

#### Scenario: Who may start a planner
- **WHEN** `canStartPlanner` reads each next step and location below with `vcs.enabled` on, unless the row says otherwise
- **THEN** it returns:

| Next step | Location | Result |
|---|---|---|
| `unplanned` | `active` | true |
| `ready-for-approval` | `active` | true |
| `dead`, detail `needs steering` | `active` | true |
| `dead`, detail `revised plan ready` | `active` | false |
| `dead`, detail null | `active` | false |
| `planning` | `active` | false |
| `running` | `active` | false |
| `dead`, detail `needs steering` | `archived` | false |
| `unplanned`, `vcs.enabled` off | `active` | false |

#### Scenario: Planner start after a red verify after sync
- **WHEN** `canStartPlanner` reads a `dead` next step with detail `needs steering, or osq retry 001 change if the red verify came from outside the change`, with `vcs.enabled` on
- **THEN** it returns true for location `active` and false for `archived`
