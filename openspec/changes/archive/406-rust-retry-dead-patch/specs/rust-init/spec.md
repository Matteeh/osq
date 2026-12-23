## MODIFIED Requirements

### Requirement: Init config file
The `osq.toml` that `init` writes SHALL be the committed text
`crates/features/init/src/osq.toml`. Each of its lines is one of:

- a setting: TOML, active as written. The settings are `maxConcurrency = 1`
  at the top, and `harness = "pi"` under `[executor]`, the values
  TypeScript's `osq.config.ts` template sets;
- a commented setting: `# ` followed by a TOML line, a table header such as
  `# [timeouts]` or a key with its default value, such as
  `# gitSeconds = 10`;
- a note: empty, or starting with `## `.

The commented settings SHALL list, under their table headers, every key
rust-config reads whose default value TOML can write, each with that
default, and the keys whose default is none or that a table requires, such
as `validator.harness`, only in notes. A note before each table says in one
line what it sets, and the notes before `[validator]` carry TypeScript's
hint that a validator judges each change at archive with a model other than
the executor's.

`parse_config` of the text as written, and of the text with the leading
`# ` removed from every commented setting, SHALL each equal
`Config::default()` with `max_concurrency` 1 and `executor.harness`
`Harness::Pi`.

#### Scenario: Config template parses to the defaults
- **WHEN** a test reads `crates/features/init/src/osq.toml`, once as written and once with the leading `# ` removed from each line that starts with `# `
- **THEN** rust-config `parse_config` of each text equals `Config::default()` with `max_concurrency` 1 and `executor.harness` `Harness::Pi`, and every line of the file is a setting, a commented setting or a note

#### Scenario: Config template lists the gates
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [gates]` up to the next empty line
- **THEN** they are `# [gates]`, `# autoRetries = 1`, `# commitRetries = 2`, `# providerRetries = 3` and `# providerRetryDelaySeconds = 300`, in that order

#### Scenario: Config template lists autopilot
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [autopilot]` up to the next empty line or the end of the file
- **THEN** they are `# [autopilot]`, `# enabled = false` and `# maxPlanners = 1`, in that order

#### Scenario: Config template notes the format commands
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml`
- **THEN** exactly one of them starts with `## [format]`, it is the line `## [format] sets each language's format command, which osq runs on a task's changed files of that language before its verify, such as rust = "rustfmt --edition 2024 {files}"; none is set by default.`, and it comes after the line `# maxPlanners = 1`

#### Scenario: Config template lists the retry setting
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [retry]` up to the next empty line or the end of the file
- **THEN** they are `# [retry]` and `# fromDeadPatch = false`, in that order, the line just before `# [retry]` is `## [retry] fromDeadPatch lets a retry of a task that died only on its scope or test gate start from that attempt's saved patch, without the paths that broke the gate.`, and both come after the line that starts with `## [format]`
