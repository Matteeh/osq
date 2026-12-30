## ADDED Requirements

### Requirement: Notice limits
`NoticeLimits` in `osq-core` SHALL hold when a change's plan is worth a notice
before its approval: `max_shown`, how many notices lead; `max_tasks` and
`max_resolved_files`, the most tasks and existing files of one task's scope
without a notice; and `rule_paths`, scope patterns of the project's own rule
files. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

#### Scenario: Default notice limits
- **WHEN** a test reads `NoticeLimits::default()`
- **THEN** it has `max_shown` 5, `max_tasks` 6, `max_resolved_files` 15 and no `rule_paths`
