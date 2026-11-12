## ADDED Requirements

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

Each setting of `osq.config.ts` that rust-config cannot read SHALL be one
`## - <setting>` line at the end of the file, under a note that says so:
the `OSQ_HARNESS` environment variable that overrides `harness`,
`gates.baselineVerify`, `gates.formatCommand`,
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
| `queue.maxPlanningCost` is 30 | the text equals `osq.toml` |
| `limits` is `{ maxScopeFiles: 9 }` | building throws an error whose message holds `limits.maxScopeFiles` |
| `vcs.defaultBranch` is `trunk` | building throws an error whose message holds `vcs.defaultBranch` |

#### Scenario: Rust reads the repository's file
- **WHEN** a corpus test reads the repository root's `osq.toml` with `load_config`
- **THEN** the file exists, the result is `Ok`, and its `max_concurrency` is 3

## MODIFIED Requirements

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
