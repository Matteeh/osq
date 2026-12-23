## ADDED Requirements

### Requirement: Retry settings
`parse_config` SHALL read the `[retry]` table, whose one key is
`fromDeadPatch`, a boolean, `false` by default. A value that is not a
boolean SHALL be `WrongType` with the key `retry.fromDeadPatch` and
`a boolean`, and the table's other errors are those every table gives.

`Config.retry` SHALL be a `RetryConfig`, exported from the crate root,
deriving `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Default`, whose
`from_dead_patch: bool` holds the key's value. An absent table gives
`RetryConfig::default()`, with `from_dead_patch` false. TypeScript has no
such setting; it is Rust's opt-in for rust-run "Restore from the dead
patch".

#### Scenario: Retry keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table:

| Text | Result |
|---|---|
| empty | `from_dead_patch` false |
| `[retry]` | `from_dead_patch` false |
| `[retry]\nfromDeadPatch = true` | `from_dead_patch` true |
| `[retry]\nfromDeadPatch = false` | `from_dead_patch` false |
| `[retry]\nfromDeadPatch = "yes"` | `WrongType { key: "retry.fromDeadPatch", expected: "a boolean" }` |
| `[retry]\nfromPatch = true` | `UnknownKey { key: "retry.fromPatch" }` |
| `retry = true` | `WrongType { key: "retry", expected: "a table" }` |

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
`watch`, `autopilot`, `format` and `retry` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch`,
`autopilot`, `format` and `retry`,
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
