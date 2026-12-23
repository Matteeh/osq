## ADDED Requirements

### Requirement: Autopilot settings
`parse_config` SHALL read the `[autopilot]` table, which turns ADR 033's
autopilot on for one project. It has no TypeScript counterpart beyond
`enabled`, the one key TypeScript's `autopilot` block takes:

| Key | Field | Value | Default |
|---|---|---|---|
| `enabled` | `enabled`, a `bool` | a boolean | `false` |
| `maxPlanners` | `max_planners`, a `u32` | a positive integer | `1` |

`Config.autopilot` SHALL be an `AutopilotConfig` with those two fields, in
the table's order, exported from the crate root and deriving `Debug`,
`Clone`, `Copy`, `PartialEq`, `Eq` and `Default` as the table's defaults
give it. The keys are read in the table's order. A value of the wrong type
SHALL be `WrongType` with the key, such as `autopilot.enabled`, and
`a boolean` or `an integer`; zero or a negative `maxPlanners` SHALL be
`InvalidValue` with the key `autopilot.maxPlanners` and the reason
`must be a positive integer`; and the table's other errors are those every
table gives.

#### Scenario: Autopilot keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `autopilot` is `AutopilotConfig::default()`: `enabled` false, `max_planners` 1 |
| `[autopilot]` | `enabled` false, `max_planners` 1 |
| `[autopilot]\nenabled = true` | `enabled` true, `max_planners` 1 |
| `[autopilot]\nenabled = true\nmaxPlanners = 3` | `enabled` true, `max_planners` 3 |
| `[autopilot]\nenabled = "yes"` | `WrongType { key: "autopilot.enabled", expected: "a boolean" }` |
| `[autopilot]\nmaxPlanners = 0` | `InvalidValue { key: "autopilot.maxPlanners", reason: "must be a positive integer" }` |
| `[autopilot]\nmaxPlanners = -2` | `InvalidValue { key: "autopilot.maxPlanners", reason: "must be a positive integer" }` |
| `[autopilot]\nmaxPlanners = "2"` | `WrongType { key: "autopilot.maxPlanners", expected: "an integer" }` |
| `[autopilot]\nplanner = "pi"` | `UnknownKey { key: "autopilot.planner" }` |
| `autopilot = true` | `WrongType { key: "autopilot", expected: "a table" }` |

### Requirement: Autopilot blocker
`autopilot_blocker(config: &Config) -> Option<String>` in `osq-kernel-config`
SHALL be pure and give the reason autopilot cannot plan with this config,
as ADR 033 decision 2 says, or `None` when it can. It checks, in this
order, whether or not `autopilot.enabled` is set, and gives the first
reason that holds:

1. `planner_named` is `false`:
   `osq.toml names no planner; add a [planner] table with harness and model`;
2. the planner's harness is not `pi`:
   `the [planner] harness is <name>; Rust autopilot plans with pi only`,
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
| `[planner]\nharness = "claude"\nmodel = "m"\n[vcs]\nenabled = true` | `Some("the [planner] harness is claude; Rust autopilot plans with pi only")` |
| `[planner]\nharness = "pi"\nmodel = "m"` | `Some("vcs.enabled is off; autopilot plans in git worktrees")` |
| `[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |

## MODIFIED Requirements

### Requirement: Config file
`load_config(root: &Path) -> Result<Config, ConfigError>` in
`osq-kernel-config` SHALL read `<root>/osq.toml` as UTF-8 text and return
`parse_config` of it. When the file does not exist it SHALL return
`Config::default()`. Any other read failure, such as the path being a
directory or the text not being UTF-8, SHALL be `ConfigError::Read` with
`path` set to `<root>/osq.toml` and `message` set to the IO error's display
text. `load_config` is the crate's only function that touches the file
system.

`parse_config(text: &str) -> Result<Config, ConfigError>` SHALL be pure.
It parses `text` as a TOML table, and text that is not valid TOML SHALL be
`ConfigError::Syntax` with the parser's display text as `message`. It then
reads the top-level keys `maxConcurrency`, `timeouts`, `vcs`, `executor`,
`planner`, `validator`, `pi`, `agy`, `opencode`, `codex`, `claude`,
`limits`, `gates`, `planning`, `bannedWords`, `traceability`, `land`,
`watch` and `autopilot` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch` and
`autopilot`,
as the
requirements of each key
say, and `planner_named`, which no key holds, as "Named planner" says. `Config` SHALL derive `Debug`, `Clone` and `PartialEq`, but not `Eq`,
since `planning.prices` holds floating-point prices, and
`Config::default()` SHALL equal `parse_config("")`.

Each table SHALL be checked for unknown keys before any of its values is
read, and the first unknown key in byte order SHALL be reported. After the
check of the top-level table, the keys SHALL be read in the order above,
and inside each table in the order its requirement lists them, so the
first problem in that order is the one returned. The file is never partly
applied.

#### Scenario: Missing osq.toml
- **WHEN** `load_config` runs on an empty temporary folder
- **THEN** it returns `Ok(Config::default())`

#### Scenario: Loaded osq.toml
- **WHEN** `load_config` runs on a temporary folder whose `osq.toml` holds `maxConcurrency = 4`
- **THEN** it returns a `Config` whose `max_concurrency` is 4 and whose other fields equal `Config::default()`'s

#### Scenario: Unreadable osq.toml
- **WHEN** `load_config` runs on a temporary folder where `osq.toml` is a directory
- **THEN** it returns `ConfigError::Read` whose `path` is that folder joined with `osq.toml` and whose `message` is not empty

#### Scenario: Not TOML
- **WHEN** `parse_config` reads `maxConcurrency = 1\n[vcs`
- **THEN** it returns `ConfigError::Syntax` whose `message` is not empty

#### Scenario: Unknown top-level key
- **WHEN** `parse_config` reads `[server]\nport = 4174\n[limits]\nmaxScopeFiles = 9`
- **THEN** it returns `ConfigError::UnknownKey` with `key` `server`
