## ADDED Requirements

### Requirement: Open changes in the graph
Each `WebGraph` change node SHALL carry `taskStates`, the state of each of its
tasks in task order, from the same marker derivation as `osq status`, and
`nextStep` and `autoSteer`, as `readWebChangeNext` reads them for the change
document. All three SHALL be optional on `WebChangeNode`, so documents built
before them stay valid.

Reading a next step can cost a git call, so an archived change SHALL be asked
for one only when it lives in an osq worktree or a stacked copy, or when its
markers ask for steering. Any other archived change has landed and SHALL
carry null for both.

#### Scenario: Task states in the graph
- **WHEN** an active change has a done, a running and a regressed task
- **THEN** its node's `taskStates` are `done`, `running` and `regressed`

#### Scenario: Next step in the graph
- **WHEN** the graph is built for a project holding the changes below
- **THEN** each node's `nextStep` has this state and detail:

| change | state | detail |
| --- | --- | --- |
| active, not approved | `ready-for-approval` | null |
| archived in its worktree, not landed | `archived` | `not landed` |
| archived in the project's own tree | null | null |
| rejected | null | null |

### Requirement: Changes list rows
The `#/changes` view SHALL draw one row per change with the shared `ChangeRow`.
A whole row SHALL be one link to the change's page, a plain `href`, so it
opens in a new tab as any link does. A row SHALL show the id, the state in the
words the change page uses, the title, a note, and, for an open change, one
step per task.

A change is open until it has landed or was rejected. `changeSummary(node)`
in `packages/ui/src/changes/list-model.ts` SHALL build the row. The note SHALL
join with ` · ` the tasks done, an open change's `nextStep.detail`, the
rejection reason, the planning cost and the execution cost through the shared
cost formatter, and the archive date, leaving out what a change does not have:
a cost is left out only when no session or task ran.

#### Scenario: Rows in words
- **WHEN** `changeSummary` reads each change below, named by its location and `nextStep.state`; an active one has two of four tasks done and has not run, and the landed one ran with one of two costs reported and was planned once with none
- **THEN** it has the status, tone, live dot and note below:

| change | status | tone | live | note |
| --- | --- | --- | --- | --- |
| active, `unplanned` | `Needs a plan` | `accent` | no | `2 of 4 tasks done` |
| active, `ready-for-approval` | `Waiting for you` | `accent` | no | `2 of 4 tasks done` |
| active, `planning` | `Planning` | `blue` | yes | `2 of 4 tasks done` |
| active, `running` | `Running` | `blue` | yes | `2 of 4 tasks done` |
| active, `blocked`, detail `waiting for 421` | `Blocked` | `neutral` | no | `2 of 4 tasks done · waiting for 421` |
| active, `dead` | `Halted` | `red` | no | `2 of 4 tasks done` |
| active, `dead`, `autoSteer` `ready` | `Waiting for you` | `accent` | no | `2 of 4 tasks done · revised plan ready` |
| archived, `archived`, detail `not landed` | `Ready to land` | `green` | no | `4 of 4 tasks done · not landed · archived 2026-12-28` |
| archived, null | `Landed` | `neutral` | no | `1 of 1 task done · planning not reported · execution $1.25 · archived 2026-12-20` |
| rejected, null, reason `Not needed` | `Rejected` | `neutral` | no | `0 of 3 tasks done · Not needed` |

#### Scenario: Task steps in a row
- **WHEN** a change's tasks are `done`, `running`, `dead`, `regressed` and `pending`
- **THEN** its steps are done, running, failed, failed and waiting
- **AND** the same change has no steps once it has landed

### Requirement: Changes list filter
The changes view SHALL offer a choice of one of `Open`, `Landed`, `Rejected`
and `All`, start on `Open`, and say how many changes it shows. The app SHALL
keep the choice, so it is still picked after opening a change and going back. Open changes
SHALL come first, then the rest, each group by descending id.

#### Scenario: Filtering the list
- **WHEN** `filterChanges` reads a rejected 2, a landed 3, a running 5, an archived 6 that has not landed, and a landed 8
- **THEN** it shows these, in this order:

| filter | changes |
| --- | --- |
| `open` | 6, 5 |
| `landed` | 8, 3 |
| `rejected` | 2 |
| `all` | 6, 5, 8, 3, 2 |

#### Scenario: Opening the changes list
- **WHEN** the app opens on `#/changes` with those five changes
- **THEN** `Open` is picked, and the list says `2 changes`
- **AND** it draws one link for 6 and one for 5, and nothing else

## REMOVED Requirements

### Requirement: Changes list
**Reason**: The table becomes a list of the shared rows, with a filter and the change page's words for each state.
**Migration**: "Changes list rows" and "Changes list filter" replace it.
