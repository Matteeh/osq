## ADDED Requirements

### Requirement: Autopilot starts
In the schedule step, after the cut starts rust-loop "Cut starts"
describes, a pass SHALL start the autopilot lane, the scheduled planner
start of ADR 033 decision 4, when all of these hold: the config's
`autopilot.enabled` is true, rust-config `autopilot_blocker` gives `None`
for the config, the pass's holds have no `autopilot_stop` and do not hold
starts, and no autopilot lane is live. Otherwise it starts none.

The autopilot lane SHALL be one OS thread named `osq-autopilot` that builds
its own features with the loop's `Registry`, runs the invocation of
`queue` with the one argument `--autopilot` at the loop's root through
`run_command`, once, and sends exactly one `LaneReport` whose folder is
`autopilot`: `LaneOutcome::Finished` when the command gave an `Output`, and
`LaneOutcome::Failed` holding the `FeatureError`'s display when it gave an
error, or the panic's message when its body panicked. The lane is live
until housekeeping takes its report, and `wait_lanes` waits for it as for a
task lane. Housekeeping appends no `lane_failed` event for it, since it has
no change, and the pass report lists its report in `lanes` only when it is
`Failed`, so a step that started nothing writes no watch log line. The pass
never lists the lane in `started`.

#### Scenario: Pass runs the autopilot step
- **WHEN** a test runs a pass of a `Loop` whose registered `queue` feature records its arguments and gives an `Output`, on a scratch git repository with the row's `osq.toml` and files, where `<on>` is `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true`, then calls `wait_lanes` with 10 seconds and runs a second pass
- **THEN** the `queue` calls of the first pass are the row's, neither pass lists `autopilot` in `started`, and the second pass's `lanes` hold no `autopilot` report:

| `osq.toml` | Files | `queue` calls |
|---|---|---|
| `<on>` | none | one, with `--autopilot` |
| none | none | none |
| `[autopilot]\nenabled = true\n[vcs]\nenabled = true` | none | none |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"` | none | none |
| `<on>` | `openspec/.run/autopilot-stop.md` with `reason: halted`, `item: x`, `command: osq retry 001 1` and `at: 2026-11-04T10:00:00.000Z` | none |
| `<on>` | an approved active change `001-a` whose `.run/paused.md` holds starts until an hour after `now_ms` | none |

#### Scenario: Autopilot lane that fails
- **WHEN** a test runs a pass as in "Pass runs the autopilot step" with `<on>`, with a `queue` feature that gives a `Failed` error with the message `no`, and in a second case one that panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `autopilot` failed with `queue failed: no`, or with a message holding `boom`, no change folder gains a `lane_failed` event, and the test's thread does not panic

#### Scenario: A live autopilot lane is not started twice
- **WHEN** a test runs two passes as in "Pass runs the autopilot step" with `<on>`, with a `queue` feature that blocks until the test releases it, without calling `wait_lanes` between them
- **THEN** `queue` is called once in all before the test releases it

## MODIFIED Requirements

### Requirement: Pass holds
`read_holds(root: &Path, changes: &[PassChange], now_ms: i64) -> Holds`
in `osq-kernel-loop` SHALL read the conditions that hold starts into one
value, as ADR 031 section 2 says. `Holds` SHALL hold `pause:
Option<HeldPause>`, the first change in listing order whose rust-storage
`read_usage_pause` gives a record whose `until`, read with
`timestamp_ms`, is after `now_ms`, with that change's `folder`, the
record's `task` and its `until`; and `autopilot_stop:
Option<AutopilotStop>`, what rust-storage `read_autopilot_stop` gives.
`Holds::starts_held(&self) -> bool` SHALL be true exactly when `pause` is
some. The autopilot stop holds only autopilot's own start, rust-loop
"Autopilot starts", and its approval, rust-approve "Autopilot approval",
as ADR 033 decision 9 says, so it never holds a task, land or cut start.

#### Scenario: Holds by records
- **WHEN** a test writes the row's records into a root with active `001-a` and `002-b`, and reads the holds at `2026-11-04T10:00:00.000Z`
- **THEN** `pause`, `autopilot_stop` and `starts_held` are the row's:

| Records | Pause | Autopilot stop | Starts held |
|---|---|---|---|
| none | none | none | no |
| `002-b/.run/paused.md` with task `1`, until `2026-11-04T11:00:00.000Z`, source `harness` | `002-b`, task `1`, until `2026-11-04T11:00:00.000Z` | none | yes |
| `001-a/.run/paused.md` with task `1`, until `2026-11-04T09:00:00.000Z`, source `harness` | none | none | no |
| `openspec/.run/autopilot-stop.md` with reason `halted`, item `x` | none | some, reason `halted` | no |
