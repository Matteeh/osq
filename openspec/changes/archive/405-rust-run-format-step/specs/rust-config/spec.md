## ADDED Requirements

### Requirement: Format settings
`parse_config` SHALL read the `[format]` table, the format command of each
language, which Rust reads in place of TypeScript's one
`gates.formatCommand`. Its keys are the `id`s of rust-core "Languages", in
their order: `typescript`, `rust`, `python` and `go`. Each value is a
string holding `{files}`, kept trimmed, as TypeScript checks
`gates.formatCommand`. A value that is not a string SHALL be `WrongType`
with the key, such as `format.rust`, and `a string`; a string without
`{files}` SHALL be `InvalidValue` with the key and the reason
`must be a command containing {files}`; and the table's other errors are
those every table gives.

`Config.format` SHALL be a `FormatConfig`, exported from the crate root,
deriving `Debug`, `Clone`, `PartialEq`, `Eq` and `Default`, whose
`command(&self, language: Language) -> Option<&str>` gives the trimmed
command of that language, or `None` when its key is unset. An absent
table gives `FormatConfig::default()`, with no command.

#### Scenario: Format commands
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table, where a list names `command` for `TypeScript`, `Rust`, `Python` and `Go`:

| Text | Result |
|---|---|
| empty | none, none, none, none |
| `[format]` | none, none, none, none |
| `[format]\nrust = "rustfmt --edition 2024 {files}"` | none, `rustfmt --edition 2024 {files}`, none, none |
| `[format]\ntypescript = "  biome format --write {files}  "\ngo = "gofmt -w {files}"` | `biome format --write {files}`, none, none, `gofmt -w {files}` |
| `[format]\npython = "ruff format {files}"` | none, none, `ruff format {files}`, none |
| `[format]\nrust = "cargo fmt"` | `InvalidValue { key: "format.rust", reason: "must be a command containing {files}" }` |
| `[format]\nrust = 1` | `WrongType { key: "format.rust", expected: "a string" }` |
| `[format]\njava = "x {files}"` | `UnknownKey { key: "format.java" }` |
| `format = "x {files}"` | `WrongType { key: "format", expected: "a table" }` |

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
`watch`, `autopilot` and `format` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch`,
`autopilot` and `format`,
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

### Requirement: Own repository config
osq's own repository SHALL hold `osq.toml` at its root, written by hand as
ADR 025 says, so Rust osq runs here with the settings TypeScript osq reads
from `osq.config.ts`. The file SHALL hold every setting of `osq.config.ts`
that rust-config reads, with the same value, under the key the table gives,
and no other key:

| `osq.config.ts` | `osq.toml` |
|---|---|
| `maxConcurrency` | `maxConcurrency` |
| `harness` | `harness` under `[executor]` |
| `validator.harness`, `validator.model` | the same keys under `[validator]` |
| each key of `timeouts` | the same key under `[timeouts]` |
| `vcs.enabled`, `vcs.author`, `vcs.prepare`, `vcs.afterLand` | the same keys under `[vcs]` |
| `pi.provider`, `pi.model`, `pi.thinking` | the same keys under `[pi]` |
| `opencode.bin`, `opencode.agent` | the same keys under `[opencode]` |
| `traceability.capabilities`, `traceability.mode`, `traceability.focusedTests` | the same keys under `[traceability]` |
| `traceability.mutation.command`, `traceability.mutation.budgetSeconds` | the same keys under `[traceability.mutation]` |
| each entry of `bannedWords` | one `[[bannedWords]]` table with `word` and `paths` |
| `gates.formatCommand` | `typescript` under `[format]` |

The `[format]` table, written right after `[vcs]`, SHALL also hold `rust`
set to `rustfmt --edition 2024 {files}`, a Rust-only setting with no
`osq.config.ts` counterpart, since TypeScript's one `gates.formatCommand`
formats every file and biome leaves `crates/` alone.

Each setting of `osq.config.ts` that rust-config cannot read SHALL be one
`## - <setting>` line at the end of the file, under a note that says so:
the `OSQ_HARNESS` environment variable that overrides `harness`,
`gates.baselineVerify`,
`capabilities.requireGroups`, `opencode.model`, `opencode.variant`,
`notices.rulePaths`, `queue.maxPlanningSessions` and
`queue.maxPlanningCost`.

`tests/osq-own-toml.test.ts` SHALL keep the two files equal until the
switch. It reads the default export of `osq.config.ts` with `OSQ_HARNESS`
unset, builds the whole text of `osq.toml` from it, and fails when the
committed file differs by a byte. It SHALL also fail when `osq.config.ts`
holds a setting that is neither in the table nor in the list, naming the
setting by its dotted path, so a new setting is either given to Rust or
listed. The value of a listed setting is not compared.

#### Scenario: Own config files agree
- **WHEN** the test builds the text of `osq.toml` from the default export of `osq.config.ts`, read with `OSQ_HARNESS` unset
- **THEN** it equals the bytes of the repository's `osq.toml`

#### Scenario: A changed setting is caught
- **WHEN** the test builds the text from a copy of that export with the row's change
- **THEN** the row's outcome holds:

| Change | Outcome |
|---|---|
| `maxConcurrency` is 4 | the text differs from `osq.toml` |
| `pi.model` is `other` | the text differs from `osq.toml` |
| `timeouts.gitSeconds` is 20 | the text differs from `osq.toml`, and holds the line `gitSeconds = 20` |
| `bannedWords` gains `{ word: 'x', paths: ['a'] }` | the text differs from `osq.toml` |
| `gates.formatCommand` is `x {files}` | the text differs from `osq.toml`, and holds the line `typescript = "x {files}"` |
| `queue.maxPlanningCost` is 30 | the text equals `osq.toml` |
| `limits` is `{ maxScopeFiles: 9 }` | building throws an error whose message holds `limits.maxScopeFiles` |
| `vcs.defaultBranch` is `trunk` | building throws an error whose message holds `vcs.defaultBranch` |

#### Scenario: Rust reads the repository's file
- **WHEN** a corpus test reads the repository root's `osq.toml` with `load_config`
- **THEN** the file exists, the result is `Ok`, and its `max_concurrency` is 3
