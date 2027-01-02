# Spec Delta: rust-config

## MODIFIED Requirements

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
