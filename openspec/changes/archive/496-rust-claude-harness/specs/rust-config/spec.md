# rust-config

## MODIFIED Requirements

### Requirement: Autopilot blocker
`autopilot_blocker(config: &Config) -> Option<String>` in `osq-kernel-config`
SHALL be pure and give the reason autopilot cannot plan with this config,
as ADR 033 decision 2 says, or `None` when it can. It checks, in this
order, whether or not `autopilot.enabled` is set, and gives the first
reason that holds:

1. `planner_named` is `false`:
   `osq.toml names no planner; add a [planner] table with harness and model`;
2. "Startable harnesses" says osq cannot start the planner's harness:
   `osq cannot start the [planner] harness <name>; name pi, opencode or claude`,
   where `<name>` is the harness's `as_str()`;
3. `vcs.enabled` is `false`:
   `vcs.enabled is off; autopilot plans in git worktrees`.

The doctor and the plan feature both word a blocked autopilot with it.

#### Scenario: Autopilot blockers
- **WHEN** `autopilot_blocker` reads the `Config` `parse_config` gives for each text below
- **THEN** it gives the row's result

| Text | Result |
|---|---|
| empty | `Some("osq.toml names no planner; add a [planner] table with harness and model")` |
| `[executor]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `Some("osq.toml names no planner; add a [planner] table with harness and model")` |
| `[planner]\nharness = "codex"\nmodel = "m"\n[vcs]\nenabled = true` | `Some("osq cannot start the [planner] harness codex; name pi, opencode or claude")` |
| `[planner]\nharness = "pi"\nmodel = "m"` | `Some("vcs.enabled is off; autopilot plans in git worktrees")` |
| `[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |

## ADDED Requirements

### Requirement: Startable harnesses
`Harness::is_startable(self) -> bool` in `osq-kernel-config` SHALL say whether
osq can start the harness, for a task or for a plan. It is the one answer every
feature asks for, and rust-harnesses "Named harness" builds exactly these.

#### Scenario: Harnesses osq can start
- **WHEN** `is_startable` is asked for each harness
- **THEN** it is true for `Pi`, `Opencode` and `Claude`, and false for `Agy`, `Codex` and `Mock`
