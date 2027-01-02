# rust-config

## MODIFIED Requirements

### Requirement: Notice settings
The `[notices]` table SHALL read into `Config.notices`, a rust-core
`NoticeLimits`, with the keys `maxShown`, `maxTasks`, `maxResolvedFiles`,
`quickTasks`, `quickRequirements` and `wideUses`, each a positive integer, and `rulePaths`, a list of strings that are not blank, in
that order. A missing key or table takes the default of rust-core "Notice
limits". Any other `rulePaths` value SHALL be `ConfigError::InvalidValue` with
the reason `must be a list of scope patterns`.

#### Scenario: Notice keys
- **WHEN** `parse_config` reads the row's text
- **THEN** `notices` is the default with the row's values, or the row's error is returned:

| Text | Result |
|---|---|
| empty | the default |
| `[notices]` | the default |
| `[notices]\nmaxShown = 1\nmaxTasks = 2\nmaxResolvedFiles = 3` | `max_shown` 1, `max_tasks` 2, `max_resolved_files` 3 |
| `[notices]\nrulePaths = ["docs/**", "a.md"]` | `rule_paths` `docs/**` and `a.md` |
| `[notices]\nquickTasks = 4\nquickRequirements = 5\nwideUses = 6` | `quick_tasks` 4, `quick_requirements` 5, `wide_uses` 6 |
| `[notices]\nwideUses = 0` | `InvalidValue` for `notices.wideUses`, `must be a positive integer` |
| `[notices]\nmaxShown = 0` | `InvalidValue` for `notices.maxShown`, `must be a positive integer` |
| `[notices]\nmaxTasks = 2.5` | `WrongType` for `notices.maxTasks`, expected `an integer` |
| `[notices]\nrulePaths = ["a", " "]` | `InvalidValue` for `notices.rulePaths`, `must be a list of scope patterns` |
| `[notices]\nrulePaths = [1]` | the same |
| `[notices]\nrulePaths = "a"` | the same |
| `[notices]\nshown = 1` | `UnknownKey` for `notices.shown` |
