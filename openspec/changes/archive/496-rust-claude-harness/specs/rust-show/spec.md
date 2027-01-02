# rust-show

## MODIFIED Requirements

### Requirement: Planner offer
`plan` SHALL be offered only when `osq plan <id> --run` would start a planner
by rust-plan "Plan run checks": git is on, `osq.toml` names a `[planner]` whose
harness osq can start, as rust-config "Startable harnesses" says, the change is unplanned or ready for approval, and its folder
holds `plan-prompt.md`. TypeScript offers it more often, because its planner
also runs on other harnesses and steers an approved change.

#### Scenario: When a planner can start
- **WHEN** the operation answers for the row's change of `show-project` in a git repository
- **THEN** the verbs are the row's, and `plan` has the command `osq plan <id> --run` and a null target:

| Change | `osq.toml` | `plan-prompt.md` | Verbs |
|---|---|---|---|
| `001-active` | git on, `[planner]` with `pi` | yes | `approve`, `plan` |
| `007-unplanned` | the same | yes | `plan` |
| `005-steering` | the same | yes | none |
| `007-unplanned` | the same | no | none |
| `007-unplanned` | git on, no `[planner]` | yes | none |
| `007-unplanned` | git on, `[planner]` with `claude` | yes | `plan` |
| `007-unplanned` | git on, `[planner]` with `codex` | yes | none |
| `007-unplanned` | `[planner]` with `pi`, git not on | yes | none |
