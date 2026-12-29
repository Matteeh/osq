## ADDED Requirements

### Requirement: Serve settings
`parse_config` SHALL read the `[serve]` table into `Config.serve`, a
`ServeConfig` exported from the crate root and deriving `Debug`, `Clone`,
`PartialEq` and `Eq`. Its keys are read in the table's order:

| Key | Field | Default | Value |
|---|---|---|---|
| `port` | `port: u16` | 4173 | an integer from 0 through 65535; 0 asks the system for a free port |
| `allowedHosts` | `allowed_hosts: Vec<String>` | none | host names besides loopback, each `name` or `name:port` |
| `maxCalls` | `max_calls: u64` | 8 | how many calls run at once, a positive integer |

`port` and `allowedHosts` have TypeScript's names, defaults and rules.
`maxCalls` is Rust's own, since each call takes a thread there. A port out
of range SHALL be `InvalidValue` with the reason `must be an integer from 0
through 65535`. A host that is empty or holds whitespace or `/` SHALL be
`InvalidValue` with the key `serve.allowedHosts` and the reason `must hold
only host names, each name or name:port`, and a value that is not an array
of strings SHALL be `WrongType` with `an array of strings`. The table's
other errors are those every table gives. There is no key for the address
to bind, because the server binds only loopback.

#### Scenario: Serve keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table, a row naming only what differs from the defaults:

| Text | Result |
|---|---|
| empty | `port` 4173, no `allowed_hosts`, `max_calls` 8 |
| `[serve]` | the defaults |
| `[serve]\nport = 0` | `port` 0 |
| `[serve]\nport = 65535` | `port` 65535 |
| `[serve]\nport = 65536` | `InvalidValue { key: "serve.port", reason: "must be an integer from 0 through 65535" }` |
| `[serve]\nport = -1` | the same error |
| `[serve]\nport = "80"` | `WrongType { key: "serve.port", expected: "an integer" }` |
| `[serve]\nallowedHosts = ["box.example.ts.net", "box:8443"]` | `allowed_hosts` holds both, in order |
| `[serve]\nallowedHosts = [""]` | `InvalidValue { key: "serve.allowedHosts", reason: "must hold only host names, each name or name:port" }` |
| `[serve]\nallowedHosts = ["a b"]` | the same error |
| `[serve]\nallowedHosts = ["https://box"]` | the same error |
| `[serve]\nallowedHosts = [1]` | `WrongType { key: "serve.allowedHosts", expected: "an array of strings" }` |
| `[serve]\nallowedHosts = "box"` | the same error |
| `[serve]\nmaxCalls = 2` | `max_calls` 2 |
| `[serve]\nmaxCalls = 0` | `InvalidValue { key: "serve.maxCalls", reason: "must be a positive integer" }` |
| `[serve]\nhost = "0.0.0.0"` | `UnknownKey { key: "serve.host" }` |
| `serve = true` | `WrongType { key: "serve", expected: "a table" }` |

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
`watch`, `autopilot`, `format`, `retry` and `serve` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch`,
`autopilot`, `format`, `retry` and `serve`,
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
