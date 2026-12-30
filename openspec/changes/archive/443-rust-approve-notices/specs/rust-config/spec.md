## ADDED Requirements

### Requirement: Notice settings
The `[notices]` table SHALL read into `Config.notices`, a rust-core
`NoticeLimits`, with the keys `maxShown`, `maxTasks`, `maxResolvedFiles`, each
a positive integer, and `rulePaths`, a list of strings that are not blank, in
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
| `[notices]\nmaxShown = 0` | `InvalidValue` for `notices.maxShown`, `must be a positive integer` |
| `[notices]\nmaxTasks = 2.5` | `WrongType` for `notices.maxTasks`, expected `an integer` |
| `[notices]\nrulePaths = ["a", " "]` | `InvalidValue` for `notices.rulePaths`, `must be a list of scope patterns` |
| `[notices]\nrulePaths = [1]` | the same |
| `[notices]\nrulePaths = "a"` | the same |
| `[notices]\nshown = 1` | `UnknownKey` for `notices.shown` |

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
`watch`, `autopilot`, `format`, `retry`, `serve` and `notices` into
`Config`, whose
fields are `max_concurrency`, `timeouts`, `vcs`, `executor`, `planner`,
`validator`, `pi`, `agy`, `opencode`, `codex`, `claude`, `limits`,
`gates`, `planning`, `banned_words`, `traceability`, `land`, `watch`,
`autopilot`, `format`, `retry`, `serve` and `notices`,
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

### Requirement: Own repository config
osq's own repository SHALL hold `osq.toml` at its root, written by hand as
ADR 025 says, so Rust osq runs here with the settings TypeScript osq reads
from `osq.config.ts`. The file SHALL hold every setting of `osq.config.ts`
that rust-config reads, except `notices.rulePaths`, with the same value, under
the key the table gives, and no other key but the two below the table:

| `osq.config.ts` | `osq.toml` |
|---|---|
| `maxConcurrency` | `maxConcurrency` |
| `harness` | `harness` under `[executor]` |
| `validator.harness`, `validator.model` | the same keys under `[validator]` |
| each key of `timeouts` | the same key under `[timeouts]` |
| `vcs.enabled`, `vcs.author`, `vcs.prepare` | the same keys under `[vcs]` |
| `vcs.afterLand` | `afterLand` under `[vcs]`, followed by ` && sh scripts/install-osq.sh --update` |
| `pi.provider`, `pi.model`, `pi.thinking` | the same keys under `[pi]` |
| `opencode.bin`, `opencode.agent`, `opencode.variant` | the same keys under `[opencode]` |
| `opencode.model` | `model` under `[executor]`, right after `harness`, only while `harness` is `opencode` |
| `traceability.capabilities`, `traceability.mode`, `traceability.focusedTests` | the same keys under `[traceability]` |
| `traceability.mutation.command`, `traceability.mutation.budgetSeconds` | the same keys under `[traceability.mutation]` |
| each entry of `bannedWords` | one `[[bannedWords]]` table with `word` and `paths` |
| `gates.formatCommand` | `typescript` under `[format]` |

The `[format]` table, written after `[vcs]` and `[land]`, SHALL also hold
`rust` set to `rustfmt --edition 2024 {files}`, a Rust-only setting with no
`osq.config.ts` counterpart, since TypeScript's one `gates.formatCommand`
formats every file and biome leaves `crates/` alone. The `[land]` table,
written between `[vcs]` and `[format]`, SHALL hold only `default = "manual"`,
so a human lands each change of this repository. The longer `afterLand`
installs the landed build as the program that runs, which a running watcher
then restarts on.

Each setting of `osq.config.ts` that rust-config cannot read, and
`notices.rulePaths`, which it reads but the file does not hold yet, SHALL be one
`## - <setting>` line at the end of the file, under a note that says so:
the `OSQ_HARNESS` environment variable that overrides `harness`,
`gates.baselineVerify`,
`capabilities.requireGroups`, `notices.rulePaths`, `queue.maxPlanningSessions` and
`queue.maxPlanningCost`.

`tests/osq-own-toml.test.ts` SHALL keep the two files equal while both
programs are in the repository. It reads the default export of `osq.config.ts`
with `OSQ_HARNESS` unset, builds the whole text of `osq.toml` from it, and
fails when the committed file differs by a byte. It SHALL also fail when
`osq.config.ts` holds a setting that is neither in the table nor in the list,
naming the setting by its dotted path, so a new setting is either given to
Rust or listed. The value of a listed setting is not compared.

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
| `opencode.model` is `a/b` | the text differs from `osq.toml`, and holds the line `model = "a/b"` |
| `opencode.variant` is `low` | the text differs from `osq.toml`, and holds the line `variant = "low"` |
| `harness` is `pi` and `opencode.model` is `a/b` | the text differs from `osq.toml`, and does not hold `a/b` |
| `queue.maxPlanningCost` is 30 | the text equals `osq.toml` |
| `limits` is `{ maxScopeFiles: 9 }` | building throws an error whose message holds `limits.maxScopeFiles` |
| `vcs.defaultBranch` is `trunk` | building throws an error whose message holds `vcs.defaultBranch` |

#### Scenario: Rust reads the repository's file
- **WHEN** a corpus test reads the repository root's `osq.toml` with `load_config`
- **THEN** the file exists, the result is `Ok`, and its `max_concurrency` is 3
