# rust-specs

## ADDED Requirements

### Requirement: Plan review
`read_plan_review(project_root, folder, limits, users)` SHALL say how much
review the plan of one change folder needs, as a `PlanReview`: its `level` and
its `reasons`, never empty. `users` holds how many parts use each part. Each row
that holds gives one reason, in this order:

| Given when | Reason |
|---|---|
| the notice `rules_path` is given | `Can change the project's rules` |
| the notice `removed_requirement` is given | `Removes <count> requirement(s)` |
| the notice `adr_departure` is given | `Goes against a decision` |
| the notice `large_scope` is given | `A task can change many files` |
| the notice `package_json` is given | `Can change the packages it uses` |
| the notice `new_capability` is given | `Adds a new part` |
| there are more tasks than `quick_tasks` | `Has <count> tasks` |
| the deltas add, change, remove and rename more requirements than `quick_requirements` | `Writes <count> requirements` |
| a delta changes, removes or renames a requirement of a part that `wide_uses` or more parts use | `Changes <part>, which <count> parts use`, one for each |
| `users` is none | `osq could not read which parts use each other` |

The level is `careful` when "Approval notices" gives a red notice, `normal` when
it does not and there is a reason, and `quick` otherwise. A quick plan has the one
reason `Only <tasks> and <requirements>`, or `Only <tasks>, and no requirement
changes`. A count of one has its noun without `s`. A folder without a task that
parses has no plan, and SHALL give none. The level never refuses anything.

#### Scenario: Plans and their review
- **WHEN** a change with one task of its own scope holds the row, nine parts use `alpha` and ten use `beta`, and the limits are the defaults with `max_resolved_files` 2
- **THEN** its level and reasons are the row's:

| Holds | Level | Reasons |
|---|---|---|
| nothing else | `quick` | `Only 1 task, and no requirement changes` |
| one changed requirement of `alpha` | `quick` | `Only 1 task and 1 requirement` |
| a second task, two renamed requirements of `alpha` and one added to `beta` | `quick` | `Only 2 tasks and 3 requirements` |
| three tasks | `normal` | `Has 3 tasks` |
| four added requirements | `normal` | `Writes 4 requirements` |
| a scope of three files | `normal` | `A task can change many files` |
| a scope with a `package.json` | `normal` | `Can change the packages it uses` |
| a new part `gamma` | `normal` | `Adds a new part` |
| one changed, or one renamed, requirement of `beta` | `normal` | `Changes beta, which 10 parts use` |
| the scope `AGENTS.md` | `careful` | `Can change the project's rules` |
| a departure from an ADR | `careful` | `Goes against a decision` |
| a removed requirement of `alpha` and one of `beta` | `careful` | `Removes 2 requirements`; `Changes beta, which 10 parts use` |

#### Scenario: Plans without a full answer
- **WHEN** the only task does not parse, and when a small plan is read and `users` is none
- **THEN** the first gives no review, and the second is `normal` with the one reason `osq could not read which parts use each other`
