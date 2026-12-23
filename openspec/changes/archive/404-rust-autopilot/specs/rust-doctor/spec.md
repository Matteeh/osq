## ADDED Requirements

### Requirement: Doctor autopilot check
When `osq.toml` loaded and its `autopilot.enabled` is true, `doctor` SHALL
print one `autopilot` line right after the lines of "Doctor validator
checks" and before the line of "Doctor stray processes", as ADR 033
decision 2 says. It is `[fail] autopilot: <reason>` when rust-config
`autopilot_blocker` gives a reason, and otherwise
`[ok] autopilot: on, planner pi <model>, at most <n> planners at once`,
where `<model>` is the planner's model and `<n>` is
`autopilot.maxPlanners`. With autopilot off, or when `osq.toml` did not
load, there is no `autopilot` line. A `[fail]` line fails `doctor` as
every `[fail]` line does.

#### Scenario: Doctor autopilot lines
- **WHEN** `doctor` runs on a scratch git repository whose `osq.toml` is the row's text, written with `\n` escapes, whatever the other checks give
- **THEN** the lines of its output, or of its failure's message, hold the row's `autopilot` line once, after every validator line and before any stray line, or no line starting `[ok] autopilot:` or `[fail] autopilot:` when the row says none, and a `[fail]` row makes `doctor` fail:

| `osq.toml` | `autopilot` line |
|---|---|
| no `[autopilot]` table | none |
| `[autopilot]\nenabled = false` | none |
| `[autopilot]\nenabled = true` | `[fail] autopilot: osq.toml names no planner; add a [planner] table with harness and model` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "claude"\nmodel = "m"` | `[fail] autopilot: the [planner] harness is claude; Rust autopilot plans with pi only` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"` with `[vcs]` off | `[fail] autopilot: vcs.enabled is off; autopilot plans in git worktrees` |
| `[autopilot]\nenabled = true\nmaxPlanners = 2\n[planner]\nharness = "pi"\nmodel = "m"` with `[vcs]` on | `[ok] autopilot: on, planner pi m, at most 2 planners at once` |
