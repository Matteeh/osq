# rust-core

## MODIFIED Requirements

### Requirement: Notice limits
`NoticeLimits` in `osq-core` SHALL hold when a change's plan is worth a notice
before its approval: `max_shown`, how many notices lead; `max_tasks` and
`max_resolved_files`, the most tasks and existing files of one task's scope
without a notice; `quick_tasks` and `quick_requirements`, the most tasks and
requirements of a plan that needs only a quick look; `wide_uses`, how many parts
make a part that they use a widely used one; and `rule_paths`, scope patterns of the project's own rule
files. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

#### Scenario: Default notice limits
- **WHEN** a test reads `NoticeLimits::default()`
- **THEN** it has `max_shown` 5, `max_tasks` 6, `max_resolved_files` 15, `quick_tasks` 2, `quick_requirements` 3, `wide_uses` 10 and no `rule_paths`
