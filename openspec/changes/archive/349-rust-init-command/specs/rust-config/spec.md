## ADDED Requirements

### Requirement: Traceability settings
`traceability` SHALL be a table read into `Config.traceability`, a
`TraceabilityConfig` struct deriving `Debug`, `Clone`, `PartialEq` and
`Eq`, as TypeScript's `validateTraceabilityConfig` in
`src/core/foundation/config-traceability.ts` reads it. Its keys, in reading
order, are `capabilities`, `mode`, `focusedTests` and `mutation`:

- `capabilities` into `capabilities: TraceabilityCapabilities`, an enum of
  `All` and `Named(Vec<String>)`: the string `all` gives `All`, a list of
  strings gives `Named` with them in order, and any other value is
  `InvalidValue` with reason `must be "all" or a list of capability names`.
  Unset, it is `Named` with no names.
- `mode` into `mode: TraceabilityMode`, an enum of `Warn` and `Require`
  read from `warn` and `require`; any other value is `InvalidValue` with
  reason `must be one of: warn, require`. Unset, it is `Warn`.
- `focusedTests` into `focused_tests: Option<String>`, kept as written: a
  value that is not a string is `WrongType` with `a string`, and a string
  without `{files}` is `InvalidValue` with reason
  `must be a command containing {files}`. Unset, it is `None`.
- `mutation` into `mutation: Option<MutationConfig>`, a table whose keys,
  in reading order, are `command` and `budgetSeconds`, read into
  `command: String` by the shared string rule, required, a missing one
  being `InvalidValue` with reason `is required`, and `budget_seconds: u64`
  by the shared integer rule, 300 when unset. Unset, it is `None`.

An absent table gives `TraceabilityConfig::default()`, `Named` with no names
and `Warn`. Every key is named by its dotted path, such as
`traceability.mutation.command`. The types are exported from the crate
root. `TraceabilityConfig::scope()` SHALL give TypeScript's
`traceabilityScope`: `every capability` for `All`, the names joined by `, `
for a `Named` list with names, and `None` for one without.

#### Scenario: Traceability values
- **WHEN** `parse_config` reads the row's text, written with `\n` escapes
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| `` | `TraceabilityConfig::default()`, scope none |
| `[traceability]\ncapabilities = "all"` | capabilities `All`, mode `Warn`, scope `every capability` |
| `[traceability]\ncapabilities = ["alpha", "beta"]\nmode = "require"` | capabilities `Named(["alpha", "beta"])`, mode `Require`, scope `alpha, beta` |
| `[traceability]\nfocusedTests = "node --test {files}"` | focused tests `node --test {files}` |
| `[traceability.mutation]\ncommand = "stryker run"` | mutation command `stryker run`, budget 300 |
| `[traceability.mutation]\ncommand = "stryker run"\nbudgetSeconds = 60` | mutation command `stryker run`, budget 60 |
| `[traceability]\ncapabilities = "some"` | `InvalidValue { key: "traceability.capabilities", reason: "must be \"all\" or a list of capability names" }` |
| `[traceability]\ncapabilities = [1]` | `InvalidValue { key: "traceability.capabilities", reason: "must be \"all\" or a list of capability names" }` |
| `[traceability]\nmode = "strict"` | `InvalidValue { key: "traceability.mode", reason: "must be one of: warn, require" }` |
| `[traceability]\nfocusedTests = "node --test"` | `InvalidValue { key: "traceability.focusedTests", reason: "must be a command containing {files}" }` |
| `[traceability]\nfocusedTests = 3` | `WrongType { key: "traceability.focusedTests", expected: "a string" }` |
| `[traceability.mutation]\nbudgetSeconds = 60` | `InvalidValue { key: "traceability.mutation.command", reason: "is required" }` |
| `[traceability.mutation]\ncommand = "s"\nbudgetSeconds = 0` | `InvalidValue { key: "traceability.mutation.budgetSeconds", reason: "must be a positive integer" }` |
| `traceability = 1` | `WrongType { key: "traceability", expected: "a table" }` |
| `[traceability]\ncoverage = true` | `UnknownKey { key: "traceability.coverage" }` |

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
`limits`, `gates`, `planning`, `bannedWords` and `traceability` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words` and `traceability`, as the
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
