## ADDED Requirements

### Requirement: Land settings
`parse_config` SHALL read the `[land]` table, whose one key `default` is the
land mode a change takes when its proposal names none: the string `auto` or
`manual`, read as rust-core's `LandMode`, `LandMode::Auto` when absent.
`Config.land` SHALL be a `LandConfig` with the field `default`, exported
from the crate root and deriving `Debug`, `Clone`, `Copy`, `PartialEq` and
`Eq`. Another string SHALL be `InvalidValue` with the key `land.default` and
the reason `must be "auto" or "manual"`, and the table's other errors are
those every table gives.

#### Scenario: Land default
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `land.default` is `LandMode::Auto` |
| `[land]\ndefault = "manual"` | `land.default` is `LandMode::Manual` |
| `[land]\ndefault = "later"` | `InvalidValue { key: "land.default", reason: "must be \"auto\" or \"manual\"" }` |
| `[land]\ndefault = 1` | `WrongType { key: "land.default", expected: "a string" }` |
| `[land]\nmode = "auto"` | `UnknownKey { key: "land.mode" }` |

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
`limits`, `gates`, `planning`, `bannedWords`, `traceability` and `land`
into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability` and `land`, as the
requirements of each key
say. `Config` SHALL derive `Debug`, `Clone` and `PartialEq`, but not `Eq`,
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
