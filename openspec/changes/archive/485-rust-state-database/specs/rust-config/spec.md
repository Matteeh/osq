# Spec Delta: rust-config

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
`watch`, `autopilot`, `format`, `retry`, `serve`, `notices` and `state` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch`,
`autopilot`, `format`, `retry`, `serve`, `notices` and `state`,
as the requirements of each key say, and `planner_named`, which no key holds, as "Named planner" says. `Config` SHALL derive `Debug`, `Clone` and `PartialEq`, but not `Eq`,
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

## ADDED Requirements

### Requirement: State settings
The `[state]` table SHALL read into `Config.state`, a `StateConfig` with the
field `database: Option<String>`. Its only key is `database`, the id of the
database that keeps the project's state (ADR 035). Without the table or the key
it is `None`, and the state is in files. A value with anything but small
letters, digits and hyphens SHALL be `ConfigError::InvalidValue` with the reason
`must hold only small letters, digits and hyphens`, because the id names a
folder.

#### Scenario: State keys
- **WHEN** `parse_config` reads the row's text
- **THEN** `state` has the row's `database`, or the row's error is returned:

| Text | Result |
|---|---|
| empty | `None` |
| `[state]` | `None` |
| `[state]\ndatabase = "osq-7f3a"` | `osq-7f3a` |
| `[state]\ndatabase = "../other"` | `InvalidValue` for `state.database` |
| `[state]\ndatabase = "Osq"` | the same |
| `[state]\ndatabase = "a b"` | the same |
| `[state]\ndatabase = 7` | `WrongType` for `state.database`, expected `a string` |
| `[state]\nfile = "a"` | `UnknownKey` for `state.file` |
| `state = "a"` | `WrongType` for `state`, expected `a table` |
