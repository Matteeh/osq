# rust-config Specification

## Purpose
The config kernel reads a project's `osq.toml` into typed settings, with TypeScript's default for every key the file leaves out, so no Rust crate writes a limit or a timeout as a number and none reads the file itself.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/config/**, osq.toml, tests/osq-own-toml.test.ts -->
The rust-config capability SHALL own the `osq-kernel-config` crate:
its manifest, its source and its tests. It SHALL also own osq's own
`osq.toml` and the test that keeps it equal to `osq.config.ts`.

#### Scenario: Config crate ownership
- **WHEN** file ownership is resolved for the config kernel
- **THEN** system maps `crates/kernel/config/**` to rust-config

#### Scenario: Own config ownership
- **WHEN** file ownership is resolved for `osq.toml` and `tests/osq-own-toml.test.ts`
- **THEN** system maps each to rust-config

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

### Requirement: Config errors
`ConfigError` SHALL be an enum with the variants `Read { path: PathBuf,
message: String }`, `Syntax { message: String }`, `UnknownKey { key:
String }`, `WrongType { key: String, expected: &'static str }` and
`InvalidValue { key: String, reason: String }`, deriving `Debug`, `Clone`,
`PartialEq` and `Eq` and implementing `std::error::Error` with no source.

A `key` SHALL be the dotted path of the key in the file: the key itself at
the top level, such as `maxConcurrency`, and `<table>.<key>` inside a
table, such as `timeouts.gitSeconds`. `expected` SHALL be one of `a
table`, `an integer`, `a boolean` and `a string`.

The shared value rules SHALL be:

- a table key whose value is not a TOML table is `WrongType` with `a table`;
- an integer key whose value is not a TOML integer, a float included, is `WrongType` with `an integer`, and one below 1 is `InvalidValue` with reason `must be a positive integer`;
- a boolean key whose value is not a TOML boolean is `WrongType` with `a boolean`;
- a string key whose value is not a TOML string is `WrongType` with `a string`, and one that is empty after trimming is `InvalidValue` with reason `must be a non-empty string`; a string is kept trimmed unless its requirement says otherwise.

#### Scenario: Error texts
- **WHEN** each error below is displayed
- **THEN** its text is the one in the table

| Error | Text |
|---|---|
| `Read { path: "/p/osq.toml", message: "Is a directory (os error 21)" }` | `cannot read /p/osq.toml: Is a directory (os error 21)` |
| `Syntax { message: "unclosed table" }` | `osq.toml is not valid TOML: unclosed table` |
| `UnknownKey { key: "timeouts.gitSecs" }` | `timeouts.gitSecs is not an osq.toml key` |
| `WrongType { key: "vcs.enabled", expected: "a boolean" }` | `vcs.enabled must be a boolean` |
| `InvalidValue { key: "maxConcurrency", reason: "must be a positive integer" }` | `maxConcurrency must be a positive integer` |

### Requirement: Timeouts and concurrency
`maxConcurrency` SHALL be an integer read into `Config.max_concurrency: u64`,
default 1. `timeouts` SHALL be a table read into `Config.timeouts`, a
`Timeouts` struct of `std::time::Duration` fields deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`. Its keys, in reading order, are integers:

| Key | Field | Unit | Default |
|---|---|---|---|
| `staleLockSeconds` | `stale_lock` | seconds | 2700 |
| `taskTimeoutSeconds` | `task_timeout` | seconds | 1800 |
| `verifyTimeoutSeconds` | `verify_timeout` | seconds | 600 |
| `harnessPreflightSeconds` | `harness_preflight` | seconds | 10 |
| `harnessKillGracePeriodMs` | `harness_kill_grace` | milliseconds | 5000 |
| `gitSeconds` | `git` | seconds | 10 |
| `gitCommitSeconds` | `git_commit` | seconds | 120 |
| `gitRemoteSeconds` | `git_remote` | seconds | 120 |
| `gitWorktreeRemoveSeconds` | `git_worktree_remove` | seconds | 1800 |
| `changeLockWaitSeconds` | `change_lock_wait` | seconds | 30 |
| `changeLockRetryMs` | `change_lock_retry` | milliseconds | 100 |
| `taskStallSeconds` | `task_stall` | seconds | 900 |
| `outputPollMs` | `output_poll` | milliseconds | 200 |

The defaults are TypeScript's `DEFAULT_CONFIG.timeouts`, `DEFAULT_GIT_SECONDS`,
`DEFAULT_GIT_COMMIT_SECONDS`, `DEFAULT_GIT_REMOTE_SECONDS` and
`DEFAULT_GIT_WORKTREE_REMOVE_SECONDS`, and
`DEFAULT_CONFIG.maxConcurrency`. The two change lock keys have no
TypeScript counterpart: `change_lock_wait` is how long a command waits for
a change lock another command holds, as ADR 031 section 3 decides, and
`change_lock_retry` is how often it tries the lock again while it waits.
`task_stall` has no TypeScript counterpart either: it is how long a task's
harness may write no output before osq stops it as stalled, as ADR 032
section 3 decides. `output_poll` has none either: it is how often osq reads
a running task's output files and checks its recorded process, as ADR 032
section 3 decides.

#### Scenario: Timeout defaults
- **WHEN** `parse_config` reads each text below
- **THEN** `max_concurrency` is 1 and `timeouts` holds every default of the table above, with `stale_lock` `Duration::from_secs(2700)` and `harness_kill_grace` `Duration::from_millis(5000)`

| Text |
|---|
| the empty text |
| `[timeouts]` |
| `maxConcurrency = 1\n[timeouts]\ngitSeconds = 10` |

#### Scenario: Every timeout set
- **WHEN** `parse_config` reads `maxConcurrency = 3\n[timeouts]\nstaleLockSeconds = 3600\ntaskTimeoutSeconds = 2400\nverifyTimeoutSeconds = 900\nharnessPreflightSeconds = 20\nharnessKillGracePeriodMs = 2500\ngitSeconds = 15\ngitCommitSeconds = 180\ngitRemoteSeconds = 240\ngitWorktreeRemoveSeconds = 600\nchangeLockWaitSeconds = 45\nchangeLockRetryMs = 250\ntaskStallSeconds = 300\noutputPollMs = 50`
- **THEN** `max_concurrency` is 3 and `timeouts` holds, in field order, 3600 s, 2400 s, 900 s, 20 s, 2500 ms, 15 s, 180 s, 240 s, 600 s, 45 s, 250 ms, 300 s and 50 ms

#### Scenario: Timeout errors
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the error in the table

| Text | Error |
|---|---|
| `maxConcurrency = 0` | `InvalidValue { key: "maxConcurrency", reason: "must be a positive integer" }` |
| `maxConcurrency = "3"` | `WrongType { key: "maxConcurrency", expected: "an integer" }` |
| `timeouts = 5` | `WrongType { key: "timeouts", expected: "a table" }` |
| `[timeouts]\ngitSecs = 5` | `UnknownKey { key: "timeouts.gitSecs" }` |
| `[timeouts]\ngitSeconds = 1.5` | `WrongType { key: "timeouts.gitSeconds", expected: "an integer" }` |
| `[timeouts]\ngitSeconds = -1` | `InvalidValue { key: "timeouts.gitSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nstaleLockSeconds = 0\ngitSeconds = 0` | `InvalidValue { key: "timeouts.staleLockSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nzzz = 1\ngitSeconds = 0` | `UnknownKey { key: "timeouts.zzz" }` |
| `[timeouts]\ngitWorktreeRemoveSeconds = 0` | `InvalidValue { key: "timeouts.gitWorktreeRemoveSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nchangeLockWaitSeconds = 0` | `InvalidValue { key: "timeouts.changeLockWaitSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nchangeLockRetryMs = "1"` | `WrongType { key: "timeouts.changeLockRetryMs", expected: "an integer" }` |
| `[timeouts]\ntaskStallSeconds = 0` | `InvalidValue { key: "timeouts.taskStallSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\noutputPollMs = 0` | `InvalidValue { key: "timeouts.outputPollMs", reason: "must be a positive integer" }` |

### Requirement: Version control settings
`vcs` SHALL be a table read into `Config.vcs`, a `VcsConfig` struct deriving
`Debug`, `Clone`, `PartialEq` and `Eq`. Its keys, in reading order:

| Key | Field | Type | Default |
|---|---|---|---|
| `enabled` | `enabled` | `bool` | `false` |
| `author` | `author` | `Option<String>` | `None` |
| `worktreeRoot` | `worktree_root` | `String` | `~/.osq/worktrees` |
| `defaultBranch` | `default_branch` | `Option<String>` | `None` |
| `prepare` | `prepare` | `Option<String>` | `None` |
| `afterLand` | `after_land` | `Option<String>` | `None` |
| `manualEdits` | `manual_edits` | `ManualEdits` | `ManualEdits::Keep` |

`author` SHALL be kept as written, not trimmed, and SHALL look like
`Name <email>` as TypeScript's `^\S.*\s<[^<>]+>$` says: its first character
is not whitespace, it ends with `<`, an email of one or more characters
holding neither `<` nor `>`, and `>`, and the character before that `<` is
whitespace. Any other author string is `InvalidValue` with reason
`must look like "Name <email>"`. `enabled = true` with no `author` is
`InvalidValue` with key `vcs.author` and reason
`is required when vcs.enabled is true`. `ManualEdits` is an enum of `Keep`
and `Block`, read from exactly `"keep"` or `"block"`; any other string is
`InvalidValue` with reason `must be "keep" or "block"`. The other strings
follow the shared string rule. `default_branch` stays `None` when unset,
since the vcs kernel asks origin before it falls back to `main`.

#### Scenario: Version control defaults
- **WHEN** `parse_config` reads each of the empty text, `[vcs]` and `[vcs]\nenabled = false`
- **THEN** `vcs` holds every default of the table above

#### Scenario: Every version control key set
- **WHEN** `parse_config` reads `[vcs]\nenabled = true\nauthor = "osq <osq@noreply.invalid>"\nworktreeRoot = " /srv/osq/worktrees "\ndefaultBranch = "trunk"\nprepare = "pnpm install --frozen-lockfile"\nafterLand = "pnpm build"\nmanualEdits = "block"`
- **THEN** `vcs` is enabled, with author `osq <osq@noreply.invalid>`, worktree root `/srv/osq/worktrees`, default branch `trunk`, prepare `pnpm install --frozen-lockfile`, after land `pnpm build` and `ManualEdits::Block`

#### Scenario: Version control errors
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the error in the table

| Text | Error |
|---|---|
| `vcs = "on"` | `WrongType { key: "vcs", expected: "a table" }` |
| `[vcs]\nbranch = "main"` | `UnknownKey { key: "vcs.branch" }` |
| `[vcs]\nenabled = "yes"` | `WrongType { key: "vcs.enabled", expected: "a boolean" }` |
| `[vcs]\nenabled = true` | `InvalidValue { key: "vcs.author", reason: "is required when vcs.enabled is true" }` |
| `[vcs]\nauthor = 7` | `WrongType { key: "vcs.author", expected: "a string" }` |
| `[vcs]\nauthor = "osq"` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nauthor = "osq <>"` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nauthor = " osq <a@b>"` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nauthor = "osq<a@b>"` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nauthor = "osq <a@b> "` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nauthor = "a <b<c>"` | `InvalidValue { key: "vcs.author", reason: "must look like \"Name <email>\"" }` |
| `[vcs]\nprepare = "  "` | `InvalidValue { key: "vcs.prepare", reason: "must be a non-empty string" }` |
| `[vcs]\nmanualEdits = "drop"` | `InvalidValue { key: "vcs.manualEdits", reason: "must be \"keep\" or \"block\"" }` |

#### Scenario: Short author accepted
- **WHEN** `parse_config` reads `[vcs]\nauthor = "a <b>"`
- **THEN** `vcs.author` is `Some("a <b>")` and `vcs.enabled` is `false`

### Requirement: Role settings
`executor`, `planner` and `validator` SHALL be tables read into
`Config.executor`, `Config.planner` and `Config.validator`. A harness name
is a string read into the enum `Harness`, one of `Agy`, `Opencode`, `Mock`,
`Codex`, `Pi` and `Claude`, whose `as_str` gives `agy`, `opencode`, `mock`,
`codex`, `pi` and `claude`; any other string, after trimming, is
`InvalidValue` with reason
`must be one of: agy, opencode, mock, codex, pi, claude`. Models and agents
follow the shared string rule. Every type here derives `Debug`, `Clone`,
`PartialEq` and `Eq`, and `Harness` also `Copy`.

`executor`'s keys, in reading order, are `harness` and `model`, read into
`ExecutorConfig { harness: Harness, model: Option<String> }`. `harness`
defaults to `Agy`. When `model` is unset it takes the default of the
executor's harness, as TypeScript's `DEFAULT_CONFIG` gives one:

| Harness | Default model |
|---|---|
| `agy` | `gemini-3.8-flash-high` |
| `opencode` | `deepseek/deepseek-flash` |
| `mock`, `codex`, `pi`, `claude` | `None` |

`planner`'s keys, in reading order, are `harness`, `model` and `agent`, read
into `PlannerConfig { harness: Harness, model: Option<String>, agent:
Option<String> }`. Without a `planner` table the planner follows the
executor, as TypeScript's `resolvePlannerSelection` does: the executor's
harness and model, and agent `osq-planner` when that harness is `opencode`,
else `None`. With a `planner` table, a missing `harness` or `model` is
`InvalidValue` with reason `is required`, and an `agent` given for `codex`,
`pi` or `claude` is `InvalidValue` with key `planner.agent` and reason
`is not supported by the <harness> harness`. A missing agent is
`osq-planner` for `opencode` and `None` for the others.

`validator`'s keys, in reading order, are `enabled`, `harness`, `model` and
`timeoutSeconds`, read into `ValidatorConfig { enabled: bool, harness:
Option<Harness>, model: Option<String>, timeout: Duration }`. Without a
`validator` table, `Config.validator` is `None`. With one, `enabled`
defaults to `true`, `timeoutSeconds` is an integer defaulting to 900, and
while `enabled` is `true` a missing `harness` or `model` is `InvalidValue`
with reason `is required when validator.enabled is true`.

#### Scenario: Role defaults
- **WHEN** `parse_config` reads the empty text
- **THEN** `executor` is `Agy` with model `gemini-3.8-flash-high`, `planner` is `Agy` with model `gemini-3.8-flash-high` and no agent, and `validator` is `None`

#### Scenario: Executor model by harness
- **WHEN** `parse_config` reads `[executor]\nharness = "<harness>"` for each harness below
- **THEN** `executor` and `planner` both hold that harness and the model in the table, and `planner.agent` is the agent in the table

| Harness | Model | Planner agent |
|---|---|---|
| `agy` | `Some("gemini-3.8-flash-high")` | `None` |
| `opencode` | `Some("deepseek/deepseek-flash")` | `Some("osq-planner")` |
| `mock` | `None` | `None` |
| `codex` | `None` | `None` |
| `pi` | `None` | `None` |
| `claude` | `None` | `None` |

#### Scenario: Every role key set
- **WHEN** `parse_config` reads `[executor]\nharness = "pi"\nmodel = " deepseek/deepseek-flash "\n[planner]\nharness = "opencode"\nmodel = "opencode-go/deepseek-v4.1-flash"\nagent = "osq-architect"\n[validator]\nenabled = true\nharness = "claude"\nmodel = "claude-opus-5-5"\ntimeoutSeconds = 1200`
- **THEN** `executor` is `Pi` with model `deepseek/deepseek-flash`, `planner` is `Opencode` with model `opencode-go/deepseek-v4.1-flash` and agent `osq-architect`, and `validator` is enabled with `Claude`, model `claude-opus-5-5` and a 1200-second timeout

#### Scenario: Role tables with defaults
- **WHEN** `parse_config` reads each text below
- **THEN** the role it sets is the value in the table

| Text | Value |
|---|---|
| `[executor]\nmodel = "m"` | `executor` is `Agy` with model `Some("m")` |
| `[planner]\nharness = "opencode"\nmodel = "m"` | `planner` is `Opencode` with model `Some("m")` and agent `Some("osq-planner")` |
| `[planner]\nharness = "agy"\nmodel = "m"\nagent = "a"` | `planner` is `Agy` with model `Some("m")` and agent `Some("a")` |
| `[validator]\nharness = "claude"\nmodel = "m"` | `validator` is `Some` enabled with `Some(Claude)`, model `Some("m")` and a 900-second timeout |
| `[validator]\nenabled = false` | `validator` is `Some` disabled with no harness, no model and a 900-second timeout |

#### Scenario: Role errors
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the error in the table

| Text | Error |
|---|---|
| `executor = "pi"` | `WrongType { key: "executor", expected: "a table" }` |
| `[executor]\nharnes = "pi"` | `UnknownKey { key: "executor.harnes" }` |
| `[executor]\nharness = "gpt"` | `InvalidValue { key: "executor.harness", reason: "must be one of: agy, opencode, mock, codex, pi, claude" }` |
| `[executor]\nharness = 1` | `WrongType { key: "executor.harness", expected: "a string" }` |
| `[executor]\nmodel = ""` | `InvalidValue { key: "executor.model", reason: "must be a non-empty string" }` |
| `[planner]\nmodel = "m"` | `InvalidValue { key: "planner.harness", reason: "is required" }` |
| `[planner]\nharness = "pi"` | `InvalidValue { key: "planner.model", reason: "is required" }` |
| `[planner]\nharness = "pi"\nmodel = "m"\nagent = "a"` | `InvalidValue { key: "planner.agent", reason: "is not supported by the pi harness" }` |
| `[planner]\nharness = "codex"\nmodel = "m"\nagent = "a"` | `InvalidValue { key: "planner.agent", reason: "is not supported by the codex harness" }` |
| `[planner]\nharness = "claude"\nmodel = "m"\nagent = "a"` | `InvalidValue { key: "planner.agent", reason: "is not supported by the claude harness" }` |
| `[validator]\nretries = 1` | `UnknownKey { key: "validator.retries" }` |
| `[validator]\nenabled = 1` | `WrongType { key: "validator.enabled", expected: "a boolean" }` |
| `[validator]\nmodel = "m"` | `InvalidValue { key: "validator.harness", reason: "is required when validator.enabled is true" }` |
| `[validator]\nharness = "claude"` | `InvalidValue { key: "validator.model", reason: "is required when validator.enabled is true" }` |
| `[validator]\nenabled = false\ntimeoutSeconds = 0` | `InvalidValue { key: "validator.timeoutSeconds", reason: "must be a positive integer" }` |

### Requirement: Pi settings
`pi` SHALL be a table read into `Config.pi`, a `PiConfig` struct deriving
`Debug`, `Clone`, `Default`, `PartialEq` and `Eq`, as TypeScript's
`validatePiConfig` reads it. Its keys, in reading order, are `bin`,
`provider`, `model` and `thinking`, read into the `Option<String>` fields
of the same names. Each follows the shared string rule and is `None` when
unset, so an absent `pi` table gives `PiConfig::default()`.

#### Scenario: Pi settings read
- **WHEN** `parse_config` reads each row's text
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| empty | `pi` equals `PiConfig::default()` |
| `[pi]` | `pi` equals `PiConfig::default()` |
| `[pi]\nbin = " /opt/pi/bin/pi "\nprovider = " deepseek "\nmodel = "deepseek/deepseek-flash"\nthinking = "high"` | `pi` holds `bin` `/opt/pi/bin/pi`, `provider` `deepseek`, `model` `deepseek/deepseek-flash` and `thinking` `high` |
| `[pi]\nprovider = "deepseek"` | `pi` holds `provider` `deepseek` and no other field |
| `[pi]\nbin = "  "` | `InvalidValue` with key `pi.bin` and reason `must be a non-empty string` |
| `[pi]\nprovider = ""` | `InvalidValue` with key `pi.provider` and reason `must be a non-empty string` |
| `[pi]\nmodel = " "` | `InvalidValue` with key `pi.model` and reason `must be a non-empty string` |
| `[pi]\nthinking = ""` | `InvalidValue` with key `pi.thinking` and reason `must be a non-empty string` |
| `[pi]\nmodel = 3` | `WrongType` with key `pi.model` and expected `a string` |
| `[pi]\nharness = "pi"` | `UnknownKey` with key `pi.harness` |
| `pi = "pi"` | `WrongType` with key `pi` and expected `a table` |

### Requirement: Lint limits
`limits` SHALL be a table read into `Config.limits`, a `Limits` struct of
`u64` fields deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, as
TypeScript merges `limits` over `DEFAULT_CONFIG.limits`. Its keys, in
reading order, follow the shared integer rule and take the default when
unset, so an absent `limits` table gives `Limits::default()`:

| Key | Field | Default |
|---|---|---|
| `maxScopeFiles` | `max_scope_files` | 8 |
| `maxFeatureWrites` | `max_feature_writes` | 2 |
| `maxContractTables` | `max_contract_tables` | 1 |
| `maxAcceptanceLines` | `max_acceptance_lines` | 7 |
| `importGraphDepth` | `import_graph_depth` | 2 |
| `maxListedImporters` | `max_listed_importers` | 8 |
| `maxRuleLength` | `max_rule_length` | 160 |
| `maxProjectRules` | `max_project_rules` | 10 |
| `cardOutputLines` | `card_output_lines` | 20 |
| `markerOutputLines` | `marker_output_lines` | 40 |
| `markerLineChars` | `marker_line_chars` | 400 |
| `maxListedLineEndings` | `max_listed_line_endings` | 5 |

The defaults are TypeScript's `DEFAULT_CONFIG.limits`, each a named
constant in the config crate.

#### Scenario: Limit defaults
- **WHEN** `parse_config` reads each text below
- **THEN** `limits` equals `Limits::default()`, which holds every default of the table above, `max_scope_files` 8 and `max_listed_line_endings` 5 among them

| Text |
|---|
| the empty text |
| `[limits]` |
| `[limits]\nmaxScopeFiles = 8` |

#### Scenario: Every limit set
- **WHEN** `parse_config` reads `[limits]\nmaxScopeFiles = 11\nmaxFeatureWrites = 12\nmaxContractTables = 13\nmaxAcceptanceLines = 14\nimportGraphDepth = 15\nmaxListedImporters = 16\nmaxRuleLength = 17\nmaxProjectRules = 18\ncardOutputLines = 19\nmarkerOutputLines = 20\nmarkerLineChars = 21\nmaxListedLineEndings = 22`
- **THEN** `limits` holds, in field order, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21 and 22

#### Scenario: One limit set
- **WHEN** `parse_config` reads `[limits]\n<key> = 99` for each key below
- **THEN** `limits` holds 99 in the row's field and the default in every other field

| Key | Field |
|---|---|
| `maxScopeFiles` | `max_scope_files` |
| `maxFeatureWrites` | `max_feature_writes` |
| `maxContractTables` | `max_contract_tables` |
| `maxAcceptanceLines` | `max_acceptance_lines` |
| `importGraphDepth` | `import_graph_depth` |
| `maxListedImporters` | `max_listed_importers` |
| `maxRuleLength` | `max_rule_length` |
| `maxProjectRules` | `max_project_rules` |
| `cardOutputLines` | `card_output_lines` |
| `markerOutputLines` | `marker_output_lines` |
| `markerLineChars` | `marker_line_chars` |
| `maxListedLineEndings` | `max_listed_line_endings` |

#### Scenario: Each limit refuses zero
- **WHEN** `parse_config` reads `[limits]\n<key> = 0` for each key of the "One limit set" table
- **THEN** it returns `InvalidValue { key: "limits.<key>", reason: "must be a positive integer" }`, such as `limits.maxScopeFiles` for `maxScopeFiles`

#### Scenario: Limit errors
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the error in the table

| Text | Error |
|---|---|
| `limits = 5` | `WrongType { key: "limits", expected: "a table" }` |
| `[limits]\nmaxScopeFile = 9` | `UnknownKey { key: "limits.maxScopeFile" }` |
| `[limits]\nzzz = 1\nmaxScopeFiles = 0` | `UnknownKey { key: "limits.zzz" }` |
| `[limits]\nmaxScopeFiles = "8"` | `WrongType { key: "limits.maxScopeFiles", expected: "an integer" }` |
| `[limits]\nmarkerLineChars = 2.5` | `WrongType { key: "limits.markerLineChars", expected: "an integer" }` |
| `[limits]\nmaxRuleLength = -1` | `InvalidValue { key: "limits.maxRuleLength", reason: "must be a positive integer" }` |
| `[limits]\nmaxScopeFiles = 0\nmaxListedLineEndings = 0` | `InvalidValue { key: "limits.maxScopeFiles", reason: "must be a positive integer" }` |

### Requirement: Banned words
`bannedWords` SHALL be a list read into `Config.banned_words:
Vec<BannedWord>`, as TypeScript's `validateBannedWordsConfig` reads it.
`BannedWord` SHALL be a struct with the fields `word: String` and `paths:
Vec<String>`, deriving `Debug`, `Clone`, `PartialEq` and `Eq`. An absent
`bannedWords` gives an empty list. The list may be written as
`[[bannedWords]]` tables or as an inline array; both are a TOML array of
tables.

Each entry is a table whose keys are `word` and `paths`. The entries are
read in file order. For each entry, its keys SHALL be checked first, and an
unknown key SHALL be `UnknownKey` with `key` `bannedWords.<key>`. Then
`word` SHALL be a string that is not empty after trimming, and `paths` SHALL
be a list of at least one string, each not empty after trimming. The word
and every path are kept trimmed, and the paths keep their order.

Every other fault, whether `bannedWords` is not a list, an entry is not a
table, or `word` or `paths` is missing, of the wrong type or empty, SHALL be
`InvalidValue` with `key` `bannedWords` and reason `must be a list of {
word, paths } entries`, so its text is TypeScript's error text,
`bannedWords must be a list of { word, paths } entries`.

#### Scenario: Banned words read
- **WHEN** `parse_config` reads each row's text
- **THEN** `banned_words` is the row's list

| Text | `banned_words` |
|---|---|
| the empty text | empty |
| `bannedWords = []` | empty |
| `[[bannedWords]]\nword = " skipped "\npaths = [" src/** ", "crates/**"]` | word `skipped` with paths `src/**` and `crates/**` |
| `[[bannedWords]]\nword = "skipped"\npaths = ["src/**"]\n[[bannedWords]]\nword = "todo"\npaths = ["crates/**"]` | word `skipped` with path `src/**`, then word `todo` with path `crates/**` |
| `bannedWords = [{ word = "skipped", paths = ["src/**"] }]` | word `skipped` with path `src/**` |

#### Scenario: Banned word errors
- **WHEN** `parse_config` reads each row's text
- **THEN** it returns the row's error, where "list error" is `InvalidValue { key: "bannedWords", reason: "must be a list of { word, paths } entries" }`, whose text is `bannedWords must be a list of { word, paths } entries`

| Text | Error |
|---|---|
| `bannedWords = "skipped"` | list error |
| `bannedWords = ["skipped"]` | list error |
| `[[bannedWords]]\npaths = ["src/**"]` | list error |
| `[[bannedWords]]\nword = " "\npaths = ["src/**"]` | list error |
| `[[bannedWords]]\nword = 3\npaths = ["src/**"]` | list error |
| `[[bannedWords]]\nword = "skipped"` | list error |
| `[[bannedWords]]\nword = "skipped"\npaths = []` | list error |
| `[[bannedWords]]\nword = "skipped"\npaths = "src/**"` | list error |
| `[[bannedWords]]\nword = "skipped"\npaths = ["src/**", " "]` | list error |
| `[[bannedWords]]\nword = "skipped"\npaths = [1]` | list error |
| `[[bannedWords]]\nword = "skipped"\npaths = ["src/**"]\nnote = "x"` | `UnknownKey { key: "bannedWords.note" }` |
| `[[bannedWords]]\nword = ""\nnote = "x"` | `UnknownKey { key: "bannedWords.note" }` |
| `[[bannedWords]]\nword = "skipped"\npaths = ["src/**"]\n[[bannedWords]]\nword = ""\npaths = ["src/**"]` | list error |

### Requirement: Gate settings
`gates` SHALL be a table read into `Config.gates`, a `Gates` struct
deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, as TypeScript
merges `gates` over `DEFAULT_GATES_CONFIG`. Its keys, in reading order, are:

- `autoRetries`, read into `auto_retries: u64`, the automatic retries the
  retry feature may spend on a dead task since its approval or last manual
  retry, with TypeScript's default 1;
- `commitRetries`, read into `commit_retries: u64`, the catch-ups a run may
  try after a `commit_failed` halt, with TypeScript's default 2;
- `providerRetries`, read into `provider_retries: u64`, the automatic
  retries a `provider_unavailable` death may get, with TypeScript's
  default 3;
- `providerRetryDelaySeconds`, read into `provider_retry_delay: Duration`
  as that many seconds, the wait after such a death, with TypeScript's
  default 300.

Each default is a named constant in the config crate and applies when the
key is unset, so an absent `gates` table gives `Gates::default()`. Unlike
the shared integer rule, 0 is allowed for each key: a value that is not a
TOML integer is `WrongType` with `an integer`, and a negative one is
`InvalidValue` with reason `must be a non-negative integer`. Any other key
in `gates`, TypeScript's other gates included, is `UnknownKey`.

#### Scenario: Gate values
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's result, where a number is `Config.gates.commit_retries`:

| Text | Result |
|---|---|
| `` | 2 |
| `[gates]` | 2 |
| `[gates]\ncommitRetries = 0` | 0 |
| `[gates]\ncommitRetries = 5` | 5 |
| `[gates]\ncommitRetries = -1` | `InvalidValue { key: "gates.commitRetries", reason: "must be a non-negative integer" }` |
| `[gates]\ncommitRetries = "2"` | `WrongType { key: "gates.commitRetries", expected: "an integer" }` |
| `[gates]\ncommitRetries = 1.5` | `WrongType { key: "gates.commitRetries", expected: "an integer" }` |
| `[gates]\nbaselineVerify = "pnpm verify"` | `UnknownKey { key: "gates.baselineVerify" }` |
| `gates = 1` | `WrongType { key: "gates", expected: "a table" }` |

#### Scenario: Retry gate values
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's result, where three values are `Config.gates`' `auto_retries`, `provider_retries` and `provider_retry_delay` in seconds, and `commit_retries` is 2 in every such row:

| Text | Result |
|---|---|
| `` | 1, 3, 300 |
| `[gates]` | 1, 3, 300 |
| `[gates]\nautoRetries = 0\nproviderRetries = 0\nproviderRetryDelaySeconds = 0` | 0, 0, 0 |
| `[gates]\nautoRetries = 4` | 4, 3, 300 |
| `[gates]\nproviderRetries = 5` | 1, 5, 300 |
| `[gates]\nproviderRetryDelaySeconds = 120` | 1, 3, 120 |
| `[gates]\nautoRetries = -1` | `InvalidValue { key: "gates.autoRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetries = -1` | `InvalidValue { key: "gates.providerRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetryDelaySeconds = -1` | `InvalidValue { key: "gates.providerRetryDelaySeconds", reason: "must be a non-negative integer" }` |
| `[gates]\nautoRetries = "1"` | `WrongType { key: "gates.autoRetries", expected: "an integer" }` |
| `[gates]\nproviderRetries = 1.5` | `WrongType { key: "gates.providerRetries", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "300"` | `WrongType { key: "gates.providerRetryDelaySeconds", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\ncommitRetries = -1\nautoRetries = "x"` | `WrongType { key: "gates.autoRetries", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\nproviderRetries = -1\ncommitRetries = -1` | `InvalidValue { key: "gates.commitRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\nproviderRetries = -1` | `InvalidValue { key: "gates.providerRetries", reason: "must be a non-negative integer" }` |

### Requirement: Planning settings
`planning` SHALL be a table read into `Config.planning`, a `Planning`
struct deriving `Debug`, `Clone` and `PartialEq`, as TypeScript's
`validatePlanningConfig` reads the sizes of the plan prompt's report and
its prices. Its keys, in reading order, are `disclosures`, `history`,
`record` and `prices`. The first three are each a table read into the
field of the same name:

- `disclosures` into `PlanningDisclosures` with `recentChanges` and
  `maxCharacters`, read into `recent_changes` and `max_characters`,
  by default 3 and 4000;
- `history` into `PlanningHistory` with `minimumTasks`, `recentTasks` and
  `maxCharacters`, read into `minimum_tasks`, `recent_tasks` and
  `max_characters`, by default 30, 100 and 1500;
- `record` into `PlanningRecord` with `minimumTasks`, `recentChanges` and
  `deadOutcomes`, read into `minimum_tasks`, `recent_changes` and
  `dead_outcomes`, by default 5, 20 and 10.

Each of the three structs SHALL derive `Debug`, `Clone`, `Copy`,
`PartialEq` and `Eq`, hold `u64` fields, and take each default from a
named constant in the config crate. Every value follows the shared
positive integer rule, named by its dotted key such as
`planning.history.minimumTasks`; a partial table keeps the other
defaults, and an absent `planning` table gives `Planning::default()`.

`prices` is a table read into `prices: BTreeMap<String, PlanningPrice>`,
empty by default, that maps a model id to its USD prices per million
tokens. `PlanningPrice` derives `Debug`, `Clone`, `Copy` and `PartialEq`,
is exported from the crate root, and holds the `f64` fields `input`,
`output`, `cache_read` and `cache_write`, read from the keys `input`,
`output`, `cacheRead` and `cacheWrite` in that order. All four are
required. A `prices` value that is not a table is `WrongType` with key
`planning.prices` and `a table`, and an entry that is not a table is
`WrongType` with key `planning.prices.<model>` and `a table`. A price that
is missing, is not a TOML integer or float, or is negative, infinite or
NaN is `InvalidValue` with key `planning.prices.<model>.<kind>` and reason
`must be a finite non-negative number`. Any other key in an entry is
`UnknownKey` with key `planning.prices.<model>.<key>`.

Any other key in `planning`, `idleGapMinutes` included, and any other key
in its three size tables, is `UnknownKey`.

#### Scenario: Planning values
- **WHEN** `parse_config` reads the row's text
- **THEN** `Config.planning` holds the row's values, and every value the row does not name is its default

| Text | Values |
|---|---|
| `` | every default |
| `[planning]` | every default |
| `[planning.disclosures]\nrecentChanges = 1\nmaxCharacters = 20` | `disclosures.recent_changes` 1, `disclosures.max_characters` 20 |
| `[planning.history]\nminimumTasks = 3\nrecentTasks = 2\nmaxCharacters = 148` | `history.minimum_tasks` 3, `history.recent_tasks` 2, `history.max_characters` 148 |
| `[planning.record]\nminimumTasks = 6\nrecentChanges = 2\ndeadOutcomes = 1` | `record.minimum_tasks` 6, `record.recent_changes` 2, `record.dead_outcomes` 1 |
| `[planning.record]\ndeadOutcomes = 1` | `record.dead_outcomes` 1 |

#### Scenario: Planning errors
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's error

| Text | Error |
|---|---|
| `[planning.disclosures]\nrecentChanges = 0` | `InvalidValue { key: "planning.disclosures.recentChanges", reason: "must be a positive integer" }` |
| `[planning.disclosures]\nmaxCharacters = -1` | `InvalidValue { key: "planning.disclosures.maxCharacters", reason: "must be a positive integer" }` |
| `[planning.history]\nminimumTasks = 0` | `InvalidValue { key: "planning.history.minimumTasks", reason: "must be a positive integer" }` |
| `[planning.history]\nrecentTasks = "2"` | `WrongType { key: "planning.history.recentTasks", expected: "an integer" }` |
| `[planning.history]\nmaxCharacters = 1.5` | `WrongType { key: "planning.history.maxCharacters", expected: "an integer" }` |
| `[planning.record]\nminimumTasks = 0` | `InvalidValue { key: "planning.record.minimumTasks", reason: "must be a positive integer" }` |
| `[planning.record]\nrecentChanges = -3` | `InvalidValue { key: "planning.record.recentChanges", reason: "must be a positive integer" }` |
| `[planning.record]\ndeadOutcomes = "10"` | `WrongType { key: "planning.record.deadOutcomes", expected: "an integer" }` |
| `[planning]\nidleGapMinutes = 10` | `UnknownKey { key: "planning.idleGapMinutes" }` |
| `[planning.record]\nmaxDeadOutcomes = 1` | `UnknownKey { key: "planning.record.maxDeadOutcomes" }` |
| `[planning]\nhistory = 1` | `WrongType { key: "planning.history", expected: "a table" }` |
| `planning = 1` | `WrongType { key: "planning", expected: "a table" }` |

#### Scenario: Planning prices
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's result

| Text | Result |
|---|---|
| `` | `planning.prices` is empty |
| `[planning.prices."claude-opus-5-5"]\ninput = 5\noutput = 25.5\ncacheRead = 0.5\ncacheWrite = 0` | `planning.prices` holds only `claude-opus-5-5` with `input` 5.0, `output` 25.5, `cache_read` 0.5 and `cache_write` 0.0 |
| `[planning.prices.m]\ninput = 1\noutput = 1\ncacheRead = 1\ncacheWrite = 1\n[planning.history]\nminimumTasks = 3` | `planning.prices` holds only `m`, every price 1.0, and `history.minimum_tasks` is 3 |
| `[planning]\nprices = 1` | `WrongType { key: "planning.prices", expected: "a table" }` |
| `[planning.prices]\nm = 1` | `WrongType { key: "planning.prices.m", expected: "a table" }` |
| `[planning.prices.m]\ninput = 1\noutput = 1\ncacheRead = 1` | `InvalidValue { key: "planning.prices.m.cacheWrite", reason: "must be a finite non-negative number" }` |
| `[planning.prices.m]\ninput = -1\noutput = 1\ncacheRead = 1\ncacheWrite = 1` | `InvalidValue { key: "planning.prices.m.input", reason: "must be a finite non-negative number" }` |
| `[planning.prices.m]\ninput = 1\noutput = "1"\ncacheRead = 1\ncacheWrite = 1` | `InvalidValue { key: "planning.prices.m.output", reason: "must be a finite non-negative number" }` |
| `[planning.prices.m]\ninput = 1\noutput = 1\ncacheRead = inf\ncacheWrite = 1` | `InvalidValue { key: "planning.prices.m.cacheRead", reason: "must be a finite non-negative number" }` |
| `[planning.prices.m]\ninput = 1\noutput = 1\ncacheRead = 1\ncacheWrite = 1\nreasoning = 1` | `UnknownKey { key: "planning.prices.m.reasoning" }` |

### Requirement: Harness settings
`agy`, `opencode`, `codex` and `claude` SHALL be tables read into
`Config.agy`, `Config.opencode`, `Config.codex` and `Config.claude`, with
the keys Rust osq reads, as TypeScript's config reads them. The model of
every harness stays in `executor.model`, so none of these tables holds a
`model` key. Each struct derives `Debug`, `Clone`, `Default`, `PartialEq`
and `Eq`, and an absent table gives its `Default`:

| Table | Struct | Keys, in reading order | Fields and defaults |
|---|---|---|---|
| `agy` | `AgyConfig` | `dangerouslySkipPermissions` | `dangerously_skip_permissions: bool`, `false` |
| `opencode` | `OpencodeConfig` | `bin`, `agent`, `variant` | `bin: Option<String>`, `None`; `agent: String`, `osq-coder`; `variant: Option<String>`, `None` |
| `codex` | `CodexConfig` | `bin` | `bin: Option<String>`, `None` |
| `claude` | `ClaudeConfig` | `bin`, `sandbox` | `bin: Option<String>`, `None`; `sandbox: bool`, `false` |

Strings follow the shared string rule and booleans the shared boolean
rule, each named by its dotted key such as `opencode.agent`. `osq-coder`,
TypeScript's default opencode agent, is a named constant in the config
crate. `variant` is the model variant opencode runs, such as `high`. The
four structs are exported from the crate root.

#### Scenario: Harness settings read
- **WHEN** `parse_config` reads each row's text
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| empty | `agy`, `opencode`, `codex` and `claude` equal their `Default`, whose `opencode.agent` is `osq-coder` |
| `[agy]\ndangerouslySkipPermissions = true` | `agy.dangerously_skip_permissions` is `true` |
| `[opencode]\nbin = " /opt/opencode "\nagent = "mine"` | `opencode` holds `bin` `/opt/opencode` and `agent` `mine` |
| `[opencode]\nbin = "oc"` | `opencode` holds `bin` `oc`, `agent` `osq-coder` and no `variant` |
| `[opencode]\nvariant = " high "` | `opencode` holds `variant` `high`, `agent` `osq-coder` and no `bin` |
| `[codex]\nbin = "/opt/codex"` | `codex.bin` is `/opt/codex` |
| `[claude]\nbin = "/opt/claude"\nsandbox = true` | `claude` holds `bin` `/opt/claude` and `sandbox` `true` |
| `[agy]\ndangerouslySkipPermissions = "yes"` | `WrongType` with key `agy.dangerouslySkipPermissions` and expected `a boolean` |
| `[agy]\nmodel = "m"` | `UnknownKey` with key `agy.model` |
| `[opencode]\nagent = " "` | `InvalidValue` with key `opencode.agent` and reason `must be a non-empty string` |
| `[opencode]\nvariant = ""` | `InvalidValue` with key `opencode.variant` and reason `must be a non-empty string` |
| `[opencode]\nmodel = "m"` | `UnknownKey` with key `opencode.model` |
| `[opencode]\nbin = 1` | `WrongType` with key `opencode.bin` and expected `a string` |
| `[codex]\neffort = "high"` | `UnknownKey` with key `codex.effort` |
| `[claude]\nbin = ""` | `InvalidValue` with key `claude.bin` and reason `must be a non-empty string` |
| `[claude]\nsandbox = 1` | `WrongType` with key `claude.sandbox` and expected `a boolean` |
| `claude = "claude"` | `WrongType` with key `claude` and expected `a table` |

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

### Requirement: Land settings
`parse_config` SHALL read the `[land]` table. Its key `default` is the land
mode a change takes when its proposal names none: the string `auto` or
`manual`, read as rust-core's `LandMode`, `LandMode::Auto` when absent. Its
key `manualFor` lists the paths a person lands every change of, as scope
patterns, none when absent. `Config.land` SHALL be a `LandConfig` with the
fields `default` and `manual_for`, a `Vec<String>`, exported from the crate
root and deriving `Debug`, `Clone`, `PartialEq` and `Eq`. Another string for
`default` SHALL be `InvalidValue` with the key `land.default` and the reason
`must be "auto" or "manual"`. A `manualFor` that is not an array of strings
that are not blank SHALL be `InvalidValue` with the key `land.manualFor` and
the reason `must be a list of scope patterns, each not blank`. The table's
other errors are those every table gives.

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

#### Scenario: Paths a person lands
- **WHEN** `parse_config` reads `[land]` with each `manualFor` below
- **THEN** it returns the result in the table, and `land.default` stays `LandMode::Auto` when the text is valid

| `manualFor` | Result |
|---|---|
| `["packages/**", "docs/"]` | `land.manual_for` is `packages/**`, `docs/` |
| `"packages/**"` | `InvalidValue` for `land.manualFor` |
| `[1]` | `InvalidValue` for `land.manualFor` |
| `["packages/**", " "]` | `InvalidValue` for `land.manualFor` |

### Requirement: Config reading steps
`parse_config` SHALL read the top-level keys of "Config file" through a few
named steps called in that requirement's order, each step reading adjacent
keys and each table read through one shared helper that gives the table's
default when the key is missing, so a new table adds one line to one step.
No function in the config kernel SHALL exceed clippy's `too-many-lines`
limit, and the first problem in the listed order SHALL still be the one
returned, across step boundaries.

#### Scenario: First problem across steps
- **WHEN** `parse_config` reads each row's text, where both keys hold a value of the wrong type
- **THEN** it fails, and the error's `key` is the row's:

| Text | Key |
|---|---|
| `maxConcurrency = "x"` and `timeouts = 1` | `maxConcurrency` |
| `vcs = 1` and `executor = 1` | `vcs` |
| `validator = 1` and `pi = 1` | `validator` |
| `claude = 1` and `limits = 1` | `claude` |
| `planning = 1` and `bannedWords = 1` | `planning` |
| `traceability = 1` and `land = 1` | `traceability` |

### Requirement: Watch settings
`parse_config` SHALL read the `[watch]` table. Its key `pollSeconds` is how
long the Rust loop sleeps at most between passes, as ADR 032 section 4
decides: a positive integer of seconds, 30 when absent. It has no
TypeScript counterpart, since the TypeScript watcher polls every second.
The table's other keys are the watch service's, with ADR 012's names and
TypeScript's defaults, as ADR 032 section 6 says, each a positive integer:

| Key | Field | Default |
|---|---|---|
| `pollSeconds` | `poll`, a `Duration` | 30 seconds |
| `restartDelaySeconds` | `restart_delay`, a `Duration` | 5 seconds |
| `restartMaxDelaySeconds` | `restart_max_delay`, a `Duration` | 300 seconds |
| `stopWaitSeconds` | `stop_wait`, a `Duration` | 15 seconds |
| `logMaxBytes` | `log_max_bytes`, a `u64` | 10485760 |

`Config.watch` SHALL be a `WatchConfig` with those five fields, in the
table's order, exported from the crate root and deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`. The keys are read in the table's order. Zero
or a negative value SHALL be `InvalidValue` with the key, such as
`watch.pollSeconds`, and the reason `must be a positive integer`, and the
table's other errors are those every table gives. TypeScript's
`buildSettleSeconds` is not a key, since the Rust loop reads the installed
binary and waits for no build to settle.

#### Scenario: Watch poll
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `watch.poll` is `Duration::from_secs(30)` |
| `[watch]` | `watch.poll` is `Duration::from_secs(30)` |
| `[watch]\npollSeconds = 5` | `watch.poll` is `Duration::from_secs(5)` |
| `[watch]\npollSeconds = 0` | `InvalidValue { key: "watch.pollSeconds", reason: "must be a positive integer" }` |
| `[watch]\npollSeconds = "5"` | `WrongType { key: "watch.pollSeconds", expected: "an integer" }` |
| `[watch]\npoll = 5` | `UnknownKey { key: "watch.poll" }` |
| `watch = 5` | `WrongType { key: "watch", expected: "a table" }` |

#### Scenario: Watch service keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `watch` is `WatchConfig::default()`: `poll` 30 seconds, `restart_delay` 5 seconds, `restart_max_delay` 300 seconds, `stop_wait` 15 seconds, `log_max_bytes` 10485760 |
| `[watch]\nrestartDelaySeconds = 1\nrestartMaxDelaySeconds = 2\nstopWaitSeconds = 3\nlogMaxBytes = 4` | `poll` 30 seconds, `restart_delay` 1 second, `restart_max_delay` 2 seconds, `stop_wait` 3 seconds, `log_max_bytes` 4 |
| `[watch]\nrestartDelaySeconds = 0` | `InvalidValue { key: "watch.restartDelaySeconds", reason: "must be a positive integer" }` |
| `[watch]\nrestartMaxDelaySeconds = 0` | `InvalidValue { key: "watch.restartMaxDelaySeconds", reason: "must be a positive integer" }` |
| `[watch]\nstopWaitSeconds = -1` | `InvalidValue { key: "watch.stopWaitSeconds", reason: "must be a positive integer" }` |
| `[watch]\nlogMaxBytes = "big"` | `WrongType { key: "watch.logMaxBytes", expected: "an integer" }` |
| `[watch]\nbuildSettleSeconds = 10` | `UnknownKey { key: "watch.buildSettleSeconds" }` |

### Requirement: Own repository config
osq's own repository SHALL hold `osq.toml` at its root, written by hand as
ADR 025 says, so Rust osq runs here with the settings TypeScript osq reads
from `osq.config.ts`. The file SHALL hold every setting of `osq.config.ts`
that rust-config reads, with the same value, under the key the table gives,
and no other key but the two below the table:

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
| `notices.rulePaths` | `rulePaths` under `[notices]`, the last table |
| `gates.formatCommand` | `typescript` under `[format]` |

The `[format]` table, written after `[vcs]` and `[land]`, SHALL also hold
`rust` set to `rustfmt --edition 2024 {files}`, a Rust-only setting with no
`osq.config.ts` counterpart, since TypeScript's one `gates.formatCommand`
formats every file and biome leaves `crates/` alone. The `[land]` table,
written between `[vcs]` and `[format]`, SHALL hold only `default = "manual"`,
so a human lands each change of this repository. The longer `afterLand`
installs the landed build as the program that runs, which a running watcher
then restarts on.

Each setting of `osq.config.ts` that rust-config cannot read SHALL be one
`## - <setting>` line at the end of the file, under a note that says so:
the `OSQ_HARNESS` environment variable that overrides `harness`,
`gates.baselineVerify`,
`capabilities.requireGroups`, `queue.maxPlanningSessions` and
`queue.maxPlanningCost`.

`tests/osq-own-toml.test.ts` SHALL keep the two files equal while both
programs are in the repository. It reads the default export of `osq.config.ts`
with `OSQ_HARNESS` unset, builds the whole text of `osq.toml` from it, and
fails when the committed file differs by a byte. It SHALL also fail when
`osq.config.ts` holds a setting that is neither in the table nor in the list,
naming the setting by its dotted path, so a new setting is either given to
Rust or listed. The value of a listed setting is not compared. A `[state]`
table at the end of the file, where `osq import` says to add it, SHALL be left
out of the comparison, since TypeScript has no such setting.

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
| `notices.rulePaths` is `['a']` | the text differs from `osq.toml`, and holds the line `rulePaths = ["a"]` |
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

#### Scenario: A state table in the own config
- **WHEN** the built text is followed by a `[state]` table, by nothing, or by that table while another line is changed
- **THEN** the first two agree with the built text and the last does not

### Requirement: Named planner
`Config.planner_named: bool` SHALL be `true` exactly when `osq.toml` holds a
`[planner]` table, which "Role settings" reads with its `harness` and
`model` both required, and `false` when the planner follows the executor.
`Config::default()` holds `false`. ADR 033 decision 2 lets a headless
planner start only with a named planner.

#### Scenario: Planner named or following
- **WHEN** `parse_config` reads each row's text
- **THEN** `planner_named` is the row's:

| Text | Planner named |
|---|---|
| the empty text | `false` |
| `[executor]\nharness = "pi"\nmodel = "deepseek-flash"` | `false` |
| `[planner]\nharness = "pi"\nmodel = "deepseek-v4-pro"` | `true` |
| `[executor]\nharness = "pi"\n[planner]\nharness = "claude"\nmodel = "claude-opus-5-5"` | `true` |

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
2. "Startable harnesses" says osq cannot start the planner's harness:
   `osq cannot start the [planner] harness <name>; name pi, opencode or claude`,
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
| `[planner]\nharness = "codex"\nmodel = "m"\n[vcs]\nenabled = true` | `Some("osq cannot start the [planner] harness codex; name pi, opencode or claude")` |
| `[planner]\nharness = "pi"\nmodel = "m"` | `Some("vcs.enabled is off; autopilot plans in git worktrees")` |
| `[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` | `None` |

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

### Requirement: Serve settings
`parse_config` SHALL read the `[serve]` table into `Config.serve`, a
`ServeConfig` exported from the crate root and deriving `Debug`, `Clone`,
`PartialEq` and `Eq`. Its keys are read in the table's order:

| Key | Field | Default | Value |
|---|---|---|---|
| `port` | `port: u16` | 4173 | an integer from 0 through 65535; 0 asks the system for a free port |
| `allowedHosts` | `allowed_hosts: Vec<String>` | none | host names besides loopback, each `name` or `name:port` |
| `maxCalls` | `max_calls: u64` | 8 | how many calls run at once, a positive integer |
| `eventDebounceMs` | `event_debounce: Duration` | 100 ms | how long file changes are gathered into one event, in milliseconds, a non-negative integer |
| `server` | `server: ServerConfig` | "Server settings" | the table `[serve.server]` |

`port` and `allowedHosts` have TypeScript's names, defaults and rules, and
`eventDebounceMs` its name and default.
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
| empty | `port` 4173, no `allowed_hosts`, `max_calls` 8, `event_debounce` 100 ms |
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
| `[serve]\neventDebounceMs = 250` | `event_debounce` 250 ms |
| `[serve]\neventDebounceMs = 0` | `event_debounce` 0 ms |
| `[serve]\neventDebounceMs = -1` | `InvalidValue { key: "serve.eventDebounceMs", reason: "must be a non-negative integer" }` |
| `[serve]\neventDebounceMs = 1.5` | `WrongType { key: "serve.eventDebounceMs", expected: "an integer" }` |
| `[serve]\nhost = "0.0.0.0"` | `UnknownKey { key: "serve.host" }` |
| `serve = true` | `WrongType { key: "serve", expected: "a table" }` |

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

### Requirement: Server settings
`parse_config` SHALL read the `[serve.server]` table into
`Config.serve.server`, a `ServerConfig` exported from the crate root and
deriving `Debug`, `Clone`, `PartialEq` and `Eq`. `osq server start` runs with
it, and `osq serve` ignores it. Its keys are read in the table's order, with
TypeScript's names and defaults:

| Key | Field | Default | Value |
|---|---|---|---|
| `port` | `port: u16` | 4174 | an integer from 1 through 65535 |
| `name` | `name: Option<String>` | none, for the machine's name | a non-empty string |
| `project` | `project: Option<String>` | none, for the folder's name | letters, digits, `.`, `_` and `-`, and neither `.` nor `..` |

`project_name(root)` SHALL give the project's name in a server's paths: the
configured one, or the root's last part as rust-server "Projects" writes it.
There is no `buildCheckSeconds`, which TypeScript has, because the server asks
for a new build as often as for its record.

#### Scenario: Server keys
- **WHEN** `parse_config` reads `[serve.server]` with the row's lines
- **THEN** it returns the row's result, a row naming only what differs from the defaults:

| Lines | Result |
|---|---|
| none, and an empty config | `port` 4174 and nothing else |
| `port = 1`, `name = "Box one"`, `project = "a.b_c-1"` | all three |
| `port = 65535` | `port` 65535 |
| `port = 0`, or 65536 | `InvalidValue { key: "serve.server.port", reason: "must be an integer from 1 through 65535" }` |
| `port = "1"` | `WrongType` with `an integer` |
| `name = ""` | `InvalidValue` with `must be a non-empty string` |
| `project` with `a/b`, `.` or `..` | `InvalidValue` with `must hold only letters, digits, '.', '_' and '-'` |
| `buildCheckSeconds = 5` | `UnknownKey { key: "serve.server.buildCheckSeconds" }` |
| `[serve]` with `server = 1` | `WrongType { key: "serve.server", expected: "a table" }` |

#### Scenario: Project name in paths
- **WHEN** `project_name` gets the row's root with no `project`, and then `/work/osq` with the project `box`
- **THEN** it gives the row's name, and then `box`:

| Root | Name |
|---|---|
| `/work/osq` | `osq` |
| `/work/My appé/` | `My-app-` |
| `/work/a.b_c-1` | `a.b_c-1` |
| `/` | `project` |

### Requirement: State settings
The `[state]` table SHALL read into `Config.state`, a `StateConfig` with the
fields `database: Option<String>`, `keep_backups: usize` and
`backup_dir: Option<String>`. The key `database` is the id of the
database that keeps the project's state (ADR 035). Without the table or the key
it is `None`, and the state is in files. `keepBackups`, 5 when it is not set, is
the number of daily backups that stay, and `backupDir` is the folder for them,
or `None` for one next to the database. A value with anything but small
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

#### Scenario: Backup keys
- **WHEN** `parse_config` reads the row's text after `[state]`
- **THEN** `state` has the row's `keep_backups` and `backup_dir`, or the row's error is returned:

| Text | `keep_backups` | `backup_dir` |
|---|---|---|
| empty | 5 | `None` |
| `keepBackups = 1` | 1 | `None` |
| `backupDir = "~/backups"` | 5 | `~/backups` |
| `keepBackups = 0` | `InvalidValue` for `state.keepBackups`, reason `must be a positive integer` | |
| `backupDir = 1` | `WrongType` for `state.backupDir`, expected `a string` | |

### Requirement: Startable harnesses
`Harness::is_startable(self) -> bool` in `osq-kernel-config` SHALL say whether
osq can start the harness, for a task or for a plan. It is the one answer every
feature asks for, and rust-harnesses "Named harness" builds exactly these.

#### Scenario: Harnesses osq can start
- **WHEN** `is_startable` is asked for each harness
- **THEN** it is true for `Pi`, `Opencode` and `Claude`, and false for `Agy`, `Codex` and `Mock`
