# Spec Delta: rust-show

## MODIFIED Requirements

### Requirement: Graph operation
`ShowFeature` SHALL offer as its second operation `graph`, with the
summary `Every change and capability, and which change needs, reads or writes
which`, `Access::Read`, the path `graph` and no input. It answers with "Graph
document" and writes nothing. A config or git that cannot be read SHALL give
`FeatureError::failed`.

#### Scenario: Graph operation offered
- **WHEN** `ShowFeature` is asked for its operations, and `graph` is called on a folder whose `osq.toml` sets `vcs.enabled` to a text
- **THEN** the operations are `change`, `graph` and `actions`, the second as above, and the call gives an error whose text starts with `graph failed: `

## ADDED Requirements

### Requirement: Actions operation
`ShowFeature` SHALL offer as its third and last operation `actions`, with the
summary `What a person can do with one change`, `Access::Read`, no path and
one input, `change`, described as `the change's id or full folder name`. It has
no path because the server answers it together with the write token. It finds
the change as "Change operation" does and gives the same errors, with the
command `actions`. It answers with `folderKey`, the change's folder name,
`actions` and `manual`, as "Offered actions" says, and writes nothing.

#### Scenario: Actions operation offered
- **WHEN** `ShowFeature` is asked for its operations, and `actions` is called with `{}` and with `{"change":"099"}`
- **THEN** the last operation has the name, summary, access and input above and no path, and the calls give a `Usage` error displayed `usage of actions: expected a change` and `NotFound` with `Change "099" was not found`

### Requirement: Offered actions
`actions` SHALL list what a person can do with the change now, each as its
`verb`, the whole `command` it stands for, and `target`, the task or `change`
of a retry and null otherwise, in this order:

1. `approve`, `osq approve <id>`, when the next step is `ready-for-approval`.
2. Unless the next step's detail starts with `needs steering`: for an active
   change that regressed, `retry` with the target `change` and `reject`, `osq
   reject <id> --reason <text>`; for each of its dead or regressed tasks,
   `retry` with the task's number. For an archived change with git on, only
   `retry` with the target `change`, and only when its regression's reason is
   `commit_failed`.
3. `land`, `osq land <id>`, when nothing is listed so far, git is on, the
   change does not need steering, and it is archived on a branch of its own
   that has not landed.
4. `plan`, `osq plan <id> --run`, as "Planner offer" says.

`manual` SHALL hold the next step's command when it is none of the listed ones
and does not start with `osq show ` or `osq land `, and SHALL be empty
otherwise. A change without a next step has no action.

#### Scenario: Actions equal TypeScript's
- **WHEN** the operation answers for the row's change of a copy of `show-project`, with the row's git setup and halts
- **THEN** each document equals the row's member of the golden `actions-golden/actions.json`, which TypeScript's `getWebActions` printed for the same setup, without its `plan` actions, because no row has a `[planner]`:

| Member | What is listed |
|---|---|
| `active`, `approved`, `running`, `blocked`, `archived`, `rejected` without git | `approve` for the first, nothing for the others |
| `dead` | `retry` of task 1 |
| `steering`, `unplanned` without git | nothing, and `osq plan <id>` in `manual` |
| `regressed`: the change regressed and its task 2 died | `retry` of the change, `reject`, `retry` of task 2 |
| `active-vcs` | `approve` |
| `dead-vcs` | `retry` of task 1 |
| `steering-vcs`, `unplanned-vcs` | nothing, and `osq plan <id>` in `manual` |
| `landed-vcs`, `no-branch-vcs` | nothing |
| `unmoved-vcs`: archived in its worktree | `land` |
| `commit-failed-vcs`: the archive commit failed there | `retry` of the change |

### Requirement: Planner offer
`plan` SHALL be offered only when `osq plan <id> --run` would start a planner
by rust-plan "Plan run checks": git is on, `osq.toml` names a `[planner]` whose
harness is `pi`, the change is unplanned or ready for approval, and its folder
holds `plan-prompt.md`. TypeScript offers it more often, because its planner
runs on every harness and also steers an approved change.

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
| `007-unplanned` | git on, `[planner]` with `claude` | yes | none |
| `007-unplanned` | `[planner]` with `pi`, git not on | yes | none |
