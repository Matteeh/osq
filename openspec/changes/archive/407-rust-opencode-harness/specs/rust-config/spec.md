## MODIFIED Requirements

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
| `opencode.bin`, `opencode.agent`, `opencode.variant` | the same keys under `[opencode]` |
| `opencode.model` | `model` under `[executor]`, right after `harness`, only while `harness` is `opencode` |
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
`capabilities.requireGroups`, `notices.rulePaths`, `queue.maxPlanningSessions` and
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
| `opencode.model` is `a/b` | the text differs from `osq.toml`, and holds the line `model = "a/b"` |
| `opencode.variant` is `low` | the text differs from `osq.toml`, and holds the line `variant = "low"` |
| `harness` is `pi` and `opencode.model` is `a/b` | the text differs from `osq.toml`, and does not hold `a/b` |
| `queue.maxPlanningCost` is 30 | the text equals `osq.toml` |
| `limits` is `{ maxScopeFiles: 9 }` | building throws an error whose message holds `limits.maxScopeFiles` |
| `vcs.defaultBranch` is `trunk` | building throws an error whose message holds `vcs.defaultBranch` |

#### Scenario: Rust reads the repository's file
- **WHEN** a corpus test reads the repository root's `osq.toml` with `load_config`
- **THEN** the file exists, the result is `Ok`, and its `max_concurrency` is 3
