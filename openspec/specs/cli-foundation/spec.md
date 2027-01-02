# cli-foundation Specification

## Purpose

Provides command-line interface entrypoints, configuration loading, leveled logging with an interactive status sink, project scaffolding, and npm package distribution.

## Requirements

### Requirement: Configuration loading and schema validation
The system SHALL load operational configuration from `osq.config.ts` merged
over `DEFAULT_CONFIG` using the `defineConfig` helper. Public configuration
SHALL contain `gates.changeVerifyAfterTask`, a boolean defaulting to `true`,
`gates.preSpawnVerify`, one of `warn`, `fail`, or `off`, defaulting to `warn`,
and `gates.autoRetries`, a non-negative integer defaulting to 1. Partial gate
configuration SHALL merge over those defaults and invalid gate values SHALL be
rejected.

#### Scenario: Default configuration resolution
- **WHEN** no `osq.config.ts` exists in the project root
- **THEN** system defaults harness to `agy`, maxConcurrency to 1, maxScopeFiles to 8, timeouts to standard limits, `gates.changeVerifyAfterTask` to true, `gates.preSpawnVerify` to `warn`, and `gates.autoRetries` to 1

#### Scenario: Environment variable overrides
- **WHEN** `OSQ_HARNESS` or `OSQ_MODEL` is set in the process environment or `.env`
- **THEN** system overrides the corresponding configuration values

#### Scenario: Incremental verification opt-out
- **WHEN** configuration declares `gates.changeVerifyAfterTask: false`
- **THEN** resolved configuration retains false while preserving all unrelated gate defaults

#### Scenario: Invalid incremental verification toggle
- **WHEN** `gates.changeVerifyAfterTask` is present with a non-boolean value
- **THEN** configuration validation fails with a diagnostic naming the key

#### Scenario: Pre-spawn verify mode
- **WHEN** configuration declares `gates.preSpawnVerify: fail` or `off`
- **THEN** resolved configuration retains that mode while preserving `gates.changeVerifyAfterTask`

#### Scenario: Invalid pre-spawn verify mode
- **WHEN** `gates.preSpawnVerify` is present with a value other than `warn`, `fail`, or `off`
- **THEN** configuration validation fails with a diagnostic naming the key

#### Scenario: Automatic retry count
- **WHEN** configuration declares `gates.autoRetries: 0`
- **THEN** resolved configuration retains 0 while preserving the other gate defaults

#### Scenario: Invalid automatic retry count
- **WHEN** `gates.autoRetries` is negative, fractional, or not a number
- **THEN** configuration validation fails with a diagnostic naming the key

### Requirement: Scaffolding and project initialization
The system SHALL initialize repository structure and agent instructions via `osq init` idempotently.

#### Scenario: First initialization in clean directory
- **WHEN** user executes `osq init`
- **THEN** system creates `openspec/`, `specs/`, config files, templates, and injects managed block into `AGENTS.md`

#### Scenario: Re-running initialization on existing repository
- **WHEN** user executes `osq init` on an existing project
- **THEN** system preserves existing files outside managed markers and reports existing paths as skipped

### Requirement: Change specification creation
The system SHALL prepare new change specifications via `osq new <name>`.

#### Scenario: Numbering and slugification
- **WHEN** user executes `osq new <name>`
- **THEN** system calculates the next 3-digit padded identifier from active and archived changes, creates a slugified directory, copies templates, and writes the title

### Requirement: Interactive terminal status line and log leveling
The logger SHALL render a single-line live animated status row on interactive TTY terminals without corrupting permanent logs.

#### Scenario: Interactive TTY rendering
- **WHEN** stderr is an interactive TTY, quiet mode is unset, and CI is unset
- **THEN** status row animates an 80ms spinner, truncates text to terminal width minus spinner prefix, and never applies `[osq]` prefix to status text

#### Scenario: Non-TTY and CI fallback
- **WHEN** stderr is not a TTY or `CI` environment variable is set
- **THEN** logger disables dynamic status animation and status calls become no-ops

### Requirement: Package hygiene and release distribution
The system SHALL package exclusively compiled CLI artifacts, staged dashboard
assets, templates, and legal metadata for npm distribution. The private React
and Vite workspace SHALL build production files into package-root `ui/dist`
through the root build used by `prepublishOnly`, and root `package.json` SHALL
list that directory in `files`.

React, React DOM, their type declarations, and Vite SHALL remain build-time
dependencies of the private UI workspace. The published CLI's runtime
dependency set SHALL gain no frontend or server package. All regular files
below staged `ui/dist` SHALL total no more than 1,000,000 bytes, enforced by
`pnpm verify` after a production UI build.

The repository and published package SHALL use Node 24 as their supported
major-version floor. Package engines, CI setup, and the UI workspace SHALL
agree on that baseline; CI SHALL resolve the maintained Node 24
LTS line rather than a Current release. At planning time the verified current
LTS patch is 24.21.0.

#### Scenario: Runtime executable version resolution
- **WHEN** `osq --version` is executed from the compiled binary
- **THEN** system dynamically reads version from `package.json` matching release metadata

#### Scenario: Packed dashboard assets
- **WHEN** the root package is built and packed
- **THEN** the tarball contains `ui/dist/index.html` and production assets but excludes UI source, tests, and workspace build dependencies

#### Scenario: Installed dashboard server
- **WHEN** the tarball is installed into an isolated consumer project
- **THEN** `osq serve` can return the packaged index without React or Vite appearing in the installed package's runtime dependencies

#### Scenario: Dashboard exceeds its budget
- **WHEN** staged UI regular files total more than one million bytes
- **THEN** the ordinary verification gate fails and reports the measured total

#### Scenario: Node toolchain alignment
- **WHEN** package metadata, CI, and workspace manifests are inspected
- **THEN** each names the Node 24 LTS baseline without retaining a Node 22-only setup

### Requirement: Code ownership
<!-- source: src/core/foundation/**, src/cli/**, src/index.ts, osq.config.ts, templates/**, AGENTS.md, PLANNER.md -->
The CLI Foundation capability SHALL own CLI entrypoints, retry and rejection
commands, configuration and shared harness capability resolution, doctor
diagnostics, logger, initialization, public configuration exports, managed
agent and planner instructions, and templates.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for CLI, configuration, retry, scaffolding, or managed guidance files
- **THEN** system maps `src/core/foundation/**`, `src/cli/**`, `src/index.ts`, `osq.config.ts`, `templates/**`, `AGENTS.md`, and `PLANNER.md` to cli-foundation

### Requirement: Watch stale build and dev mode CLI options
The CLI watch command SHALL support options to bypass stale build detection and enable reactive dev execution.

#### Scenario: Stale build bypass flag
- **WHEN** user executes `osq watch --allow-stale`
- **THEN** CLI passes `allowStale: true` to the watch loop options

#### Scenario: Reactive dev mode flag
- **WHEN** user executes `osq watch --dev`
- **THEN** CLI passes `dev: true` to the watch loop options

### Requirement: Repository health diagnostics
The CLI SHALL provide a doctor command that validates configuration, harness binary availability, managed blocks, lock states, archive integrity, and the OpenSpec validator. A check MAY pass with a warning; doctor prints it as `[warn]` and it does not change the exit code.

#### Scenario: Doctor passes on healthy repository
- **WHEN** user executes `osq doctor` in a properly configured repository with the pinned validator
- **THEN** command prints one status line per check (`config`, `harness`, `managed-blocks`, `locks`, `archives`, `validator`) and exits with code 0

#### Scenario: Doctor fails on check violation
- **WHEN** any diagnostic check fails (invalid config, missing harness binary, drift in managed blocks, orphaned locks, invalid archives, or a validator outside the peer range)
- **THEN** command reports the failed check line and exits with code 1

#### Scenario: Doctor fails on validator drift
- **WHEN** the installed OpenSpec validator version lies outside the `peerDependencies` range declared in osq's `package.json`
- **THEN** command reports a failing `validator` line describing version drift and exits with code 1

#### Scenario: Doctor warns on a compatible validator
- **WHEN** the installed OpenSpec validator version differs from the pinned version but lies inside the declared peer range
- **THEN** command prints a `[warn] validator:` line naming the version and the range, and exits with code 0

#### Scenario: Doctor rejects an incomplete gate configuration
- **WHEN** the resolved configuration lacks a boolean `gates.changeVerifyAfterTask`
- **THEN** the doctor config check fails as invalid or incomplete

### Requirement: Planner instruction scaffolding
The project scaffolding SHALL initialize and maintain a managed instructions block in `PLANNER.md`.

#### Scenario: Scaffolding creates or updates PLANNER.md
- **WHEN** user executes `osq init` in a repository
- **THEN** system ensures `PLANNER.md` exists and contains the current managed osq planner protocol between `<!-- OSQ:START -->` and `<!-- OSQ:END -->`

### Requirement: Canonical OpenSpec path layout
The engine SHALL derive all change folder and run artifact locations through a canonical layout module anchored to `openspecRoot`, removing redundant spec and archive path configurations.

#### Scenario: Layout derivation from OpenSpec root
- **WHEN** change folders or `.run` artifact paths are resolved
- **THEN** paths derive deterministically from `openspecRoot` without referencing independent specs or archive path overrides

#### Scenario: Configuration schema excludes legacy paths
- **WHEN** configuration is validated or loaded
- **THEN** `paths.specs` and `paths.archive` are absent from `OsqPaths` and rejected by linting

### Requirement: Complete layout consumer cut-over
All CLI entrypoints and core workflow commands SHALL derive change and archive directory paths strictly through `src/core/layout.ts` without reading `config.paths.specs` or `config.paths.archive`.

#### Scenario: Status inspection resolves via layout
- **WHEN** user executes `osq status`
- **THEN** command resolves change folders from `getChangesDir(config.paths.openspecRoot, cwd)` and archive count from `getArchiveDir(config.paths.openspecRoot, cwd)`

#### Scenario: Show and report commands resolve via layout
- **WHEN** user executes `osq show` or `osq report`
- **THEN** commands locate spec folders and completed archives using canonical layout helpers

### Requirement: Managed block coexistence
The setup command and managed block updater SHALL preserve foreign OpenSpec managed blocks in `AGENTS.md` without corruption across repeated executions.

#### Scenario: Repeated setup preserves both managed blocks
- **WHEN** `osq setup` executes against an `AGENTS.md` containing `<!-- OPENSPEC:START -->`
- **THEN** both `<!-- OPENSPEC:START -->` and `<!-- OSQ:START -->` blocks survive unchanged across multiple runs

### Requirement: Canonical migration layout authority
The migration engine SHALL resolve target directory paths exclusively through `src/core/layout.ts`.

#### Scenario: Migration derives targets from layout module
- **WHEN** `osq migrate openspec` resolves target specs, changes, or archive folders
- **THEN** paths derive exclusively from `getSpecsDir`, `getChangesDir`, and `getArchiveDir`

### Requirement: OpenSpec layout initialization and template retirement
The project initialization command SHALL scaffold only `openspec/` directories and configuration files, and SHALL NOT create legacy `specs/` directories or `specs/_template/`.

#### Scenario: Scaffolding creates OpenSpec layout only
- **WHEN** user executes `osq init` in a clean directory
- **THEN** system creates `openspec/` directory structure and configuration, leaving `specs/` uncreated

#### Scenario: Legacy specs template absent
- **WHEN** repository scaffolding is inspected
- **THEN** `specs/_template/` does not exist

### Requirement: OpenSpec agent documentation and managed instructions block
The project documentation and managed `AGENTS.md` block SHALL describe the OpenSpec layout and execution protocol, SHALL NOT reference retired paths (`features/`, `specs/`, or `drift against features`), and SHALL preserve foreign OpenSpec blocks during setup.
The managed block SHALL be written for the executor. Its `## Executing a task`
section SHALL state the read order, the too-big exit, reading a prior result,
tests before code, the write boundary with the task's `scope` authoritative over
any injected ownership rule, that a preexisting test may change only with
`tests.modify: true` and the file inside `scope`, and that the executor runs the
task's `verify` and then the proposal's `verify` before exiting. The block
SHALL name the approval gate and the verification gate and SHALL carry no
planner rules beyond its `## Planning a change` section.

#### Scenario: Managed block contains no retired paths
- **WHEN** `AGENTS.md` or `MANAGED_AGENTS_MD_BODY` is inspected
- **THEN** neither contains references to `features/`, `specs/`, or `drift against features`

#### Scenario: Foreign OpenSpec block preserved during setup
- **WHEN** `osq setup` executes against an `AGENTS.md` containing an OpenSpec managed block
- **THEN** both `<!-- OPENSPEC:START -->` and `<!-- OSQ:START -->` blocks survive unchanged

#### Scenario: Executor protocol names the gates that kill a task
- **WHEN** `MANAGED_AGENTS_MD_BODY` is inspected
- **THEN** it contains `## Executing a task`, `tests.modify: true`, the instruction to run the proposal's `verify` after the task's, and the statement that the task's `scope` wins over any other ownership rule

### Requirement: Hand-placed done marker detection in doctor
The `osq doctor` command SHALL inspect all `.run/done/` markers across active change folders and fail if any marker lacks valid frontmatter.

#### Scenario: Hand-placed done marker reported as failure
- **WHEN** a done marker in an active change folder lacks valid automated (`scope_hash`) or manual (`manual: true`) frontmatter
- **THEN** `osq doctor` reports a failure identifying the invalid hand-placed marker

#### Scenario: Legitimate done markers pass
- **WHEN** all done markers possess valid automated or manual frontmatter
- **THEN** doctor done-markers check reports ok

### Requirement: Planner file tool protocol instruction
The managed planner block in `PLANNER.md`, `templates/PLANNER.md` and `src/core/foundation/init-blocks.ts` SHALL instruct planners to write file contents with the file tool, never through a shell echo or heredoc, and SHALL allow a script to make mechanical edits whose result `osq lint` checks.

#### Scenario: Managed block includes file tool instruction
- **WHEN** `PLANNER.md` or `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** the text contains `Write file contents with the file tool, never through a shell echo or heredoc.` and `A script may make mechanical edits, such as one scope change across several task files;`

### Requirement: Planner protocol rules in documentation and templates
The managed planner block in `PLANNER.md`, `templates/PLANNER.md`, and
`src/core/foundation/init-blocks.ts` SHALL encode slicing, detail, file tool,
change-level verify, final-tree verification, and task file-ownership rules.
Every task verify SHALL exercise its complete slice through a real entrypoint
and remain safely re-runnable against the final tree of the completed change.
A file SHALL belong to one task unless a later task must extend it; that later
task SHALL be ordered after the first owner, SHALL have the file in its own
`scope`, and the proposal SHALL identify the shared file.
The block SHALL state interactive planning and the `osq plan` handoff as
separate modes sharing the write-boundary, lint, and no-approval rules. It SHALL
state that the watcher runs the change-level `verify` after every task, so tasks
that pass only together are one task; that when a later task whose `scope`
covers an earlier done task's file changed it, and nothing else touched the
file, the watcher recertifies the earlier task itself if its `verify` still
passes, while any other change to an earlier done task's resolved `scope`
halts the change until a human runs `osq retry`; that globs resolve again at
every audit; that a preexisting test changes only with `tests.modify: true` and
the file in `scope`; and that `osq lint` enforces the configured limits on
scope patterns and acceptance lines. The block SHALL NOT tell planners to list
an expected `osq retry` for a shared file.
The block SHALL give the ownership of files as three rules, each its own
bullet: the default, how a later task extends an earlier task's file, and what
halts the change. It SHALL tell a planner whose task reads an outside program's
output to run that program first and make its real output the test's fixture,
and one that modifies a requirement an unlanded change already modifies to
depend on that change and start from its text.

#### Scenario: Managed block encodes planner discipline
- **WHEN** `PLANNER.md` or `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it requires complete real-entrypoint and final-tree verifies, forbids out-of-scope executor excuses, mandates acceptance lines and reuse names without signatures or numbered steps, requires single-task file ownership with ordered documented extensions, requires file tool usage, and places change-level verify immediately after the goal

#### Scenario: Managed block encodes between-task watcher rules
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** its task rules state the change-level verify after every task, automatic recertification of a file extended by a later task that has it in scope, the scope-overlap halt resolved by `osq retry` for any other change, glob re-resolution, and the `tests.modify` rule

#### Scenario: Byte-equality test for planner templates
- **WHEN** `tests/init-planner.test.ts` executes
- **THEN** it asserts byte-for-byte equality between the `PLANNER.md` managed block, `templates/PLANNER.md`, and `MANAGED_PLANNER_BLOCK` in `src/core/foundation/init-blocks.ts`

#### Scenario: No expected retry for a shared file
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it doesn't contain `list the expected \`osq retry\``

#### Scenario: Managed block holds the plan mistakes rules
- **WHEN** `MANAGED_PLANNER_BLOCK`, `PLANNER.md` and `templates/PLANNER.md` are inspected with their line wrapping collapsed
- **THEN** each holds a bullet starting with every text below:

| Bullet |
|---|
| `- A file belongs to one task.` |
| `- When a later task must extend another task's file,` |
| `- Any other change to a done task's files halts the change` |
| `- When a task reads what an outside program prints,` |
| `- When an unlanded change already modifies a requirement this change modifies,` |

### Requirement: Planner configuration validation
The configuration subsystem SHALL support and validate an optional `planner` block defining `harness`, `model`, and optional `agent`.

#### Scenario: Rejection of invalid planner configuration
- **WHEN** `planner` is configured with an empty string or unrecognized harness
- **THEN** `defineConfig` throws a descriptive validation error

### Requirement: Opencode planner agent configuration
The setup command for the opencode harness SHALL generate `.opencode/agent/osq-planner.md` with restricted planning tool permissions.
The file SHALL use only OpenCode permission keys. Its `bash` permission SHALL be
an ordered pattern map that denies `*`, then allows `osq lint*`,
`pnpm osq lint*`, `npx osq lint*`, `osq spec*`, `pnpm osq spec*`, and
`npx osq spec*`, then denies any command containing a shell operator, so that
under OpenCode's last-match-wins rule the planner can run `osq lint` and
`osq spec` and no other shell command. Its body SHALL end with
`The only shell commands you may run are osq lint <slug> and osq spec.`, with
`osq lint <slug>` and `osq spec` in backticks. Setup SHALL NOT overwrite an
existing planner agent file, and the repository's own
`.opencode/agent/osq-planner.md` SHALL equal the generated file.

#### Scenario: Planner agent permissions and idempotence
- **WHEN** `osq setup` executes with `opencode` harness configured
- **THEN** system generates `.opencode/agent/osq-planner.md` permitting `read`, `edit`, `glob`, `grep`, denying `webfetch` and `websearch`, giving `bash` the lint and spec pattern map, and repeated runs remain byte-identical

#### Scenario: Chained lint command
- **WHEN** the planner's `bash` rules are evaluated against `osq lint 048 && rm -rf x`
- **THEN** the last matching rule denies it

#### Scenario: Spec command allowed
- **WHEN** the planner's `bash` rules are evaluated against `osq spec cli-foundation "Spec command"`, `pnpm osq spec cli-foundation`, and `osq spec cli-foundation; rm -rf x`
- **THEN** the first two are allowed and the last is denied

### Requirement: Interactive planning command
The CLI SHALL provide `osq plan <name> [--brief <file> | -] [--session | --print]`
and `osq plan --next [--session | --print]` to prepare an ordinary or
queue-selected change. Every mode SHALL build the same five ordered prompt
sections: complete `PLANNER.md`, change identity, capability spec paths,
complete brief, and `This repository's record` derived from the 20 most recent
archived changes under the established bounded rules. When the archive holds
enough task history, as metrics-and-reporting "What history says in the plan
prompt" defines, every mode SHALL add `## What history says` after the record.
When the recent archived changes hold any executor disclosure, every mode
SHALL add `## Recent executor disclosures` after those, as the last section.

Without `--session` or `--print`, planning SHALL create `plan-prompt.md` from
those exact prompt bytes, record `planner: null` in brief frontmatter, avoid
constructing or spawning a harness adapter, and print the handoff that "Plan
handoff with the paste block" defines, which starts with one line containing the folder path
and `ask your planning tool to plan change <slug>`. Queue item
selection, dependency projection, hashes, replanning, and halt rules SHALL stay
unchanged.

`--session` SHALL preserve the existing planner selection, brief attribution,
interactive process, and owned telemetry behavior. `--print` SHALL emit the
same prompt exclusively to stdout without writing `plan-prompt.md`, launching a
process, or recording telemetry.

#### Scenario: New change interactive planning session
- **WHEN** a user executes `osq plan <name> --session` with a usable brief
- **THEN** the system creates the change and brief, builds the five ordered prompt sections, and spawns the selected interactive planner

#### Scenario: Resuming existing change planning session
- **WHEN** a user executes `osq plan <id> --session` on an existing change with `brief.md`
- **THEN** the system reuses the folder and launches a fresh interactive session with the same five-section prompt contract

#### Scenario: Small repository record
- **WHEN** fewer than five measured tasks exist in the recent archive window
- **THEN** every planning mode keeps the established record-too-small fifth section and contains no partial repository record

#### Scenario: Ordinary prompt handoff
- **WHEN** a user executes `osq plan <name> --brief <file>` in the default mode
- **THEN** the change contains a null-attributed brief and complete prompt file, stdout gives the handoff with its paste block, and no harness or planning record is created

#### Scenario: Queue prompt handoff
- **WHEN** a user executes `osq plan --next` with an eligible item
- **THEN** exactly that item becomes planned through the existing queue semantics and receives the same prompt-file handoff

#### Scenario: Explicit osq-owned session
- **WHEN** either planning form includes `--session`
- **THEN** the configured interactive planner, model-attributed brief, and lifecycle telemetry behave as before

#### Scenario: Print mode outputs prompt to stdout
- **WHEN** either planning form includes `--print`
- **THEN** the complete five-section prompt is written exclusively to stdout without a prompt file, interactive process, or telemetry

#### Scenario: Disclosures section
- **WHEN** a recent archived change's result file holds a real disclosure section
- **THEN** every planning mode's prompt ends with `## Recent executor disclosures` after the repository record, and a prompt without disclosures is unchanged

### Requirement: Codex configuration and resolution
The configuration subsystem SHALL support harness codex and publicly exported CodexConfig with optional non-empty bin, model, and effort strings, preserving existing harness defaults. Codex binary resolution SHALL use explicit codex.bin, then CODEX_PATH, then codex. Executor model resolution SHALL use explicit codex.model, then OSQ_MODEL only for a Codex executor, then native Codex defaults. Effort SHALL use explicit codex.effort or native defaults.

#### Scenario: Explicit configuration wins
- **WHEN** explicit Codex settings and environment fallbacks both exist
- **THEN** osq uses explicit settings without borrowing another harness's model

#### Scenario: Native defaults
- **WHEN** Codex model and effort have no applicable configuration
- **THEN** osq omits their CLI overrides and does not invent a resolved model

### Requirement: Codex setup and diagnostics
The system SHALL support Codex setup through the shared managed AGENTS procedure without generating harness-specific configuration or credentials. Doctor SHALL probe the configured Codex execution binary with --version, resolving it identically to the adapter. Optional harnessPreflightSeconds and harnessKillGracePeriodMs timeout fields SHALL preserve existing timeout-object compatibility and use centrally configured defaults.

#### Scenario: Idempotent mixed-harness setup
- **WHEN** Codex is the executor, planner, or both and setup runs repeatedly
- **THEN** shared instructions and foreign managed blocks coexist, consumer Codex files remain intact, no Codex files are created, and the other selected adapter is also set up where applicable

#### Scenario: Failed binary probe
- **WHEN** the resolved Codex executable is missing, returns nonzero, or exceeds its configured preflight deadline
- **THEN** doctor reports an actionable failing harness check and exits unsuccessfully

### Requirement: Codex planning selection
Planner configuration SHALL accept codex with the existing required non-empty planner.model and SHALL reject planner.agent for Codex. The planning command SHALL use the selected planner harness's model consistently in brief metadata and process arguments, including when falling back to a Codex executor. Explicit Codex planners SHALL use native effort defaults rather than executor-specific effort.

#### Scenario: Independent planner model
- **WHEN** executor and planner use different harnesses and the planner is Codex
- **THEN** the brief and invocation use planner.model and do not inherit the executor's model, OSQ_MODEL fallback, or effort

#### Scenario: Implicit Codex planner
- **WHEN** no planner block exists and the execution harness is Codex
- **THEN** planning uses the Codex executor's selected model, or writes default in brief metadata and omits the CLI model flag when native selection is used

#### Scenario: Unsupported planner agent
- **WHEN** planner.harness is codex and planner.agent is supplied
- **THEN** configuration fails with a clear unsupported-setting error rather than silently ignoring the agent

#### Scenario: Existing-change and print paths
- **WHEN** planning reopens an existing change with a brief or uses the existing print option
- **THEN** the existing change is reused for a fresh file-seeded session, while print mode emits the ordered opening prompt without launching Codex

### Requirement: Canonical harness capability catalog
The configuration subsystem SHALL maintain one immutable catalog of supported harness names and shared capabilities for executable resolution, execution identity, effort attribution, and planner-agent support. Supported-name validation, available-name diagnostics, and shared harness resolution SHALL derive from this catalog without independent harness-name sets. Adapter factories SHALL be statically exhaustive over the catalog-derived harness name type.

#### Scenario: Consistent registered harness lookup
- **WHEN** a registered executor or planner harness is resolved with supported casing
- **THEN** configuration validation, adapter lookup, available names, and shared metadata identify the same catalog entry

#### Scenario: Catalog and adapter factory parity
- **WHEN** a catalog entry lacks an adapter factory or a factory lacks a catalog entry
- **THEN** type checking or registry contract tests fail

### Requirement: Capability-driven planner validation
Planner configuration SHALL remain optional and SHALL be resolved, validated,
and required only for an explicit `--session` planning path. Session selection
SHALL use explicit planner configuration when present and otherwise the
selected executor's catalog entry without borrowing another harness's model,
effort, or agent. Default prompt handoff and print mode SHALL not resolve a
planner or use configuration to attribute a brief or manifest.

The `osq.config.ts` that `osq init` generates SHALL hold no planner
configuration, so model choice for planning belongs to the tool in which the
author plans unless osq is explicitly asked to launch the session.

#### Scenario: Supported planner configuration
- **WHEN** `--session` uses planner settings supported by the selected catalog entry
- **THEN** validation returns normalized configuration and the session uses that harness's model and agent selection

#### Scenario: Unsupported planner setting
- **WHEN** `--session` supplies an optional setting unsupported by its selected harness
- **THEN** validation fails with an error naming the harness and unsupported setting

#### Scenario: Implicit planner selection
- **WHEN** `--session` is requested without a planner block
- **THEN** planning uses the selected executor's planner capabilities without borrowing settings from another harness

#### Scenario: Default handoff has no planner configuration
- **WHEN** an author prepares or prints a prompt without a planner block
- **THEN** planning succeeds without model selection and the default brief attribution is null

#### Scenario: Session uses planner configuration
- **WHEN** an author requests `--session`
- **THEN** supported planner settings are validated and selected through the canonical harness catalog before launch

### Requirement: Catalog-driven harness diagnostics
Repository health diagnostics SHALL resolve the selected executor's external executable through the canonical harness catalog and probe it with the configured deadline. A catalogued harness that declares no external executable SHALL pass the harness diagnostic without spawning a process.

#### Scenario: External harness diagnostic
- **WHEN** doctor checks a registered harness with an external executable
- **THEN** it probes the catalog-resolved command and reports its version or an actionable missing, nonzero, or timeout failure

#### Scenario: No-binary harness diagnostic
- **WHEN** doctor checks a registered harness declaring no external executable
- **THEN** the harness check succeeds without a process probe

### Requirement: Generic harness consumer guardrails
Generic configuration, diagnostics, planning, manifest, and watcher consumers SHALL NOT select behavior through comparisons or fallback expressions naming individual first-party harnesses. Architecture validation SHALL derive forbidden generic-consumer name branches from the canonical catalog rather than a separately maintained harness list.

#### Scenario: Harness-specific generic branch
- **WHEN** a generic consumer introduces a semantic branch or cross-harness fallback naming a catalogued harness
- **THEN** architecture validation fails

#### Scenario: Future first-party harness
- **WHEN** a future first-party harness is added
- **THEN** generic consumers require no harness-specific branch changes

### Requirement: Append-only planning session lifecycle
Every non-print `osq plan` invocation SHALL append one `plan_started` and one
`plan_exited` record to `<change>/.run/plan.jsonl`, including invocations that
open an existing change. Both records SHALL carry a generated planning-session
identifier so pairs remain unambiguous in an append-only log.

`plan_started` SHALL be written before the interactive process is spawned and
contain the selected harness and model, selected agent when one exists, the osq
package version, and a SHA-256 hash of the exact `brief.md` bytes. `plan_exited`
SHALL contain the process exit code, non-negative wall seconds, and nullable
input, output, cached, and reasoning token counts plus nullable cost.

#### Scenario: New and resumed planning sessions
- **WHEN** interactive planning starts for a new or existing change and the process later exits
- **THEN** the change's append-only planning log contains one correlated lifecycle pair with exact identity, timing, outcome, and observed usage fields

#### Scenario: Failed planning process
- **WHEN** the interactive process cannot spawn or exits unsuccessfully
- **THEN** `plan_exited` records the non-zero outcome and elapsed wall time before existing failure propagation continues

#### Scenario: Print mode
- **WHEN** `osq plan -print` builds and emits an opening prompt without launching a process
- **THEN** no planning lifecycle record is appended

### Requirement: Explicit retry command
The CLI SHALL provide `osq retry <id> <target>` for an active change, where the
target is a numeric task or literal `change`. Retry SHALL require matching
approval, an active dead or regressed marker, and no running marker for the
target. It SHALL refuse invalid states without mutation and direct missing or
stale approval to `osq approve <id>` without approving for the caller.

A numeric task carrying `reason: scope_regression` and an automated done marker
SHALL be recertified by running its verify command without spawning an agent.
A pass SHALL refresh canonical done and report recertification without advancing
execution attempts. A failure SHALL requeue the task and report that agent work
is pending. Dead tasks, other regression reasons, and change-level regressions
SHALL retain their established retry behavior. No new retry flag SHALL exist.

When no active change matches the id, retry SHALL look for an archived change
that an osq worktree holds, the first in `changeTrees` order whose folder
matches the id as `matchesFolder` does. For such a change, `osq retry <id>
change` SHALL check its approval and its `.run/regressed/change.md` as for an
active change. It SHALL then retain the marker and append the `retry` event
through the same preserving transition. Then it SHALL commit the retained
marker, the removed `change.md` and `.run/events/change.jsonl` on the
change's branch `osq/<folder>` with the message `osq: <id> land retry`,
authored by `vcs.author`. That leaves the worktree's status empty, so the
next `osq land <id>` runs its sync again. When that commit fails, retry SHALL
put the marker and the event file back as they were and fail with `osq could
not record the retry: <git output>`. A numeric target on such a change SHALL
fail without mutation with `<folder> has archived; osq retry clears only its
land stop: osq retry <id> change`.

#### Scenario: Retrying a failed task
- **WHEN** a user retries an approved dead or non-scope-regressed numeric task that is not running
- **THEN** the CLI performs the existing preserving retry transition and reports its next execution attempt

#### Scenario: Recertifying a scope-regressed task
- **WHEN** a user retries an approved numeric task with an active scope regression and automated done marker
- **THEN** the CLI reports either successful human recertification or requeue after running verification under the configured timeout

#### Scenario: Retrying another task regression
- **WHEN** a user retries an approved numeric task with a non-scope regression
- **THEN** the CLI performs the existing preserving retry transition without recertification verification

#### Scenario: Retrying a change-level regression
- **WHEN** a user runs `osq retry <id> change` for an approved change with `.run/regressed/change.md` and nothing running
- **THEN** the CLI clears the active regression through the preserving retry transition

#### Scenario: Approval remediation
- **WHEN** the approval marker is missing or its hash differs from the authored change folder
- **THEN** retry exits non-zero without mutation and names `osq approve <id>` as the next step

#### Scenario: Retrying a land stop on an archived change
- **WHEN** an archived one-task change's `osq land <id>` stopped with `sync_verify_red` because the default branch added `src/two.txt` holding `bad`, the default branch then changed `src/two.txt` to `good`, and a human runs `osq retry <id> change` in the checkout
- **THEN** retry prints `Retried <id> change`, and the worktree's archive folder holds `.run/regressed/change.1.md` and no `.run/regressed/change.md`. Its `.run/events/change.jsonl` ends with a `retry` event whose target is `change`, the branch tip of `osq/<folder>` has the message `osq: <id> land retry`, and the worktree's status is empty. The next `osq land <id>` exits 0

#### Scenario: Retrying a task of an archived change
- **WHEN** the same stopped land holds `.run/regressed/change.md`, and a human runs `osq retry <id> 1` in the checkout
- **THEN** retry exits non-zero with `<folder> has archived; osq retry clears only its land stop: osq retry <id> change`, and the branch tip and the archive folder's files are unchanged

### Requirement: Explicit rejection command
The CLI SHALL provide `osq reject <id> --reason <text>` for moving an eligible
active change intact to
`openspec/changes/rejected/<original-folder-name>/`. A non-empty reason is
required. An unapproved change is eligible; an approved change is eligible only
with an active dead or regressed target and no running task. The command SHALL
refuse healthy approved, complete, running, archived, already rejected, missing,
or destination-colliding changes.

#### Scenario: Rejecting an unapproved change
- **WHEN** a user rejects an unapproved active change with a non-empty reason
- **THEN** its complete folder moves to the canonical rejected directory

#### Scenario: Rejecting an approved failed change
- **WHEN** a user rejects an approved change with an active dead or regressed target and nothing running
- **THEN** its complete folder moves without applying deltas or changing task checkboxes

#### Scenario: Rejecting an ineligible change
- **WHEN** a user targets a healthy approved, complete, running, archived, already rejected, missing, or colliding change
- **THEN** rejection exits non-zero and does not move or overwrite a folder

### Requirement: Bare command inbox entrypoint
The root CLI SHALL execute the human attention inbox when invoked without a
subcommand instead of printing Commander help. The root SHALL accept `--json`
to select the inbox JSON representation. Help, version, named subcommands, and
subcommand-local options including `report --json` SHALL retain their existing
dispatch and behavior.

#### Scenario: Bare text invocation
- **WHEN** a user executes `osq` with no subcommand or root options
- **THEN** the root action prints the text inbox and does not print Commander help

#### Scenario: Bare JSON invocation
- **WHEN** a user executes `osq --json`
- **THEN** the root action prints only the stable inbox JSON object

#### Scenario: Explicit command invocation
- **WHEN** a user executes `osq status`, `osq report --json`, help, version, or another registered subcommand
- **THEN** Commander dispatches the existing command without running or advancing the inbox

### Requirement: Brief queue command and configuration
The CLI SHALL provide `osq queue`, reading the queue only from
`openspec/queue.md` and printing every item in file order with its derived
state, associated change, rejection count, unmet dependencies, and section
drift. The command SHALL NOT write the queue file.

Public configuration SHALL accept an optional `queue` block containing both
`maxPlanningSessions` and `maxPlanningCost` as finite non-negative numbers. A
partial or invalid block SHALL be rejected. Configuration SHALL NOT provide a
queue path override.

#### Scenario: Queue command
- **WHEN** a repository contains a valid queue and associated change history
- **THEN** `osq queue` prints its complete deterministic filesystem-derived projection without modifying the queue

#### Scenario: Queue limit configuration
- **WHEN** queue planning limits are configured
- **THEN** both finite non-negative ceilings are available to planning through the public typed configuration

### Requirement: Next queue item planning
The planning command SHALL accept either ordinary `osq plan <name>` behavior or
`osq plan --next [slug] [--replan] [--print]`. Next mode SHALL select exactly the first
unplanned queue item in file order whose queue dependencies and fixed items are
landed, create one numerically identified folder using the queue slug, seed its
proposal title, numeric archived dependency ids, and the numeric archived ids of
the items it fixes as `fixes`, and write the item body to `brief.md` with
`queue_item` and `queue_hash` metadata before entering the existing planning
flow. A proposal seeded without fixes SHALL carry no `fixes` key.

With a slug, next mode SHALL select the queue item with that slug instead of
the first eligible one, after the same active-failure check, and plan it as
it plans the first: the same seeding, brief, `queue_hash`, `--replan` rule,
spend gates and handoff. Before any write it SHALL refuse, in this order,
with `Queue item "<slug>" is not in the queue.` when no item has the slug,
`Queue item "<slug>" already has change <id> (<state>).` when the item's
queue state is neither `unplanned` nor `rejected`, and `Queue item "<slug>"
is waiting on <slugs>.` when it has unmet dependencies or fixed items, the
slugs as `osq queue` lists them, joined with `, `. Without a slug next mode
behaves as above.

Numeric allocation SHALL consider active, archived, and rejected folders.
Print mode SHALL create the change and emit the prompt without launching a
planner or recording a planning session. The planner context SHALL identify
the selected item and landed dependency archive paths without exposing later
queue items or the complete queue file.

#### Scenario: One eligible item
- **WHEN** `plan --next` finds an unplanned item whose dependencies are landed
- **THEN** exactly one correctly named and seeded change enters the same print or interactive flow as ordinary planning

#### Scenario: No eligible item
- **WHEN** every queue item is active, landed, rejected without replan permission, or waiting on an unlanded dependency
- **THEN** planning explains why nothing is eligible and creates no change

#### Scenario: Item that fixes a landed item
- **WHEN** the selected item carries `Fixes: first-item` and `first-item` landed as change 007
- **THEN** the new proposal's frontmatter carries `fixes: ["007"]`

#### Scenario: Fixed item not landed
- **WHEN** an item's `Fixes:` names an item that has not landed
- **THEN** the item waits as it would on an unlanded dependency and the queue lists the fixed slug among its unmet dependencies

#### Scenario: Named queue item
- **WHEN** the queue holds the unplanned items `first` and `second`, neither with dependencies, and `osq plan --next second --print` runs
- **THEN** it creates exactly one change folder, `001-second`, whose `brief.md` carries `queue_item: second` and the `queue_hash` of `second`'s section, prints that change's opening prompt with `second`'s brief, and the queue still lists `first` as unplanned

#### Scenario: Named queue item refused
- **WHEN** `osq plan --next <slug> --print` runs with the row's queue and slug
- **THEN** it fails with the row's text and creates no change folder:

| Queue | Slug | Text |
|---|---|---|
| `first` unplanned | `missing` | `Queue item "missing" is not in the queue.` |
| `first` planned as change `001-first` | `first` | `Queue item "first" already has change 001 (planned).` |
| `first` unplanned, `second` depending on `first` | `second` | `Queue item "second" is waiting on first.` |

### Requirement: Queue planning safety and spend gates
Before mutating state, next-item planning SHALL refuse while any active
queue-associated change has a dead or regressed task or change target, naming
the target and its exact retry command. A rejected first eligible item SHALL
require `--replan`; replanning SHALL preserve all rejected history.

A non-print `plan --next` SHALL require configured queue ceilings. It SHALL
refuse when another session would exceed `maxPlanningSessions`, counting valid
planning starts across active, archived, and rejected queue changes. It SHALL
sum only finite cost from correlated exits and enforce `maxPlanningCost` only
when every counted session has recorded cost. Incomplete cost coverage SHALL
print a note and disable only the cost gate. All refusals SHALL occur before
folder creation, planning-log append, or harness spawn.

#### Scenario: Failed queue change
- **WHEN** an active queue change has an active dead or regressed target
- **THEN** next-item planning refuses before mutation and prints `osq retry <id> <task|change>`

#### Scenario: Rejected queue item
- **WHEN** the first otherwise eligible item has rejected history
- **THEN** next-item planning requires `--replan` and preserves every rejected attempt

#### Scenario: Planning ceiling
- **WHEN** the next session would exceed the session ceiling or complete recorded cost has reached the cost ceiling
- **THEN** next-item planning refuses before mutation

#### Scenario: Incomplete cost coverage
- **WHEN** any counted planning session lacks finite recorded cost
- **THEN** planning prints that the cost ceiling is not enforced while retaining the session gate

### Requirement: Verification placeholder guidance
Consumer guidance SHALL identify the generated
`node -e "process.exit(0)"` verify value as a planning sentinel that must be
replaced before approval. Checked-in executable fixtures SHALL use deterministic
local verification commands backed by their own fixture files rather than the
sentinel, network access, a TTY, or the repository's full verification suite.

#### Scenario: Generated placeholder is documented
- **WHEN** a planner or consumer reads repository guidance after creating a change
- **THEN** the guidance states that placeholder verification is rejected by lint and must be replaced with a final-tree command

#### Scenario: Checked-in fixture verification
- **WHEN** fixture change artifacts are inspected or executed from their fixture root
- **THEN** every verify command invokes real deterministic local behavior available within that fixture

### Requirement: Managed tool-native planning entry points
`osq init` SHALL manage `.claude/commands/osq-plan.md`, taking the change slug
as its argument, and a `Planning a change` section inside the existing osq block
in `AGENTS.md`. The Claude command SHALL use the existing osq start/end markers.
The Claude command SHALL direct the tool to read and follow `plan-prompt.md` in
the change folder. The `AGENTS.md` planning section SHALL direct planners to
`PLANNER.md` and SHALL name `plan-prompt.md` in the change folder as the
complete prompt when `osq plan` started the session. Both entry points SHALL
direct the tool to write only inside that folder, run `osq lint <slug>` and fix
every finding, and never run `osq approve`.
The managed `PLANNER.md` template SHALL state the same read, write-boundary,
lint, and no-approval rules in its own wording. Repeated initialization SHALL
refresh stale osq-managed bytes while preserving all content outside osq
markers and all unrelated existing files. AGY SHALL use the shared AGENTS block
unless a separate project-instruction contract is confirmed.
`osq doctor` SHALL require both the Claude command and AGENTS planning section
to be present and current, reporting an actionable managed-instructions failure
for missing, malformed, or stale content.

#### Scenario: Existing repository gains planning entry points
- **WHEN** `osq init` runs in an existing repository without the managed planning entry points
- **THEN** it installs current Claude and Codex instructions without changing unrelated files or content outside osq markers

#### Scenario: Managed planning content drifts
- **WHEN** either entry point is missing or differs from the installed osq content
- **THEN** doctor fails its managed-instructions check and a repeated init repairs the drift

#### Scenario: Planner reaches AGENTS.md without a handoff
- **WHEN** a planner reads the `AGENTS.md` planning section in an interactive session
- **THEN** it is sent to `PLANNER.md`, and `plan-prompt.md` is named only for sessions `osq plan` started

### Requirement: Proposal seed template
`osq new` SHALL seed `proposal.md` with the planning sentinel `verify` in
frontmatter and the body sections `## Goal`, `## Verify`, `## Non-goals`,
`## Contract`, `## Human steps`, and `## Delta`, in that order. The contract
placeholder SHALL be a `### Requirement:` block with a `#### Scenario:`, not a
table. The seeded `## Human steps` SHALL read `None`, and the osq schema's
instruction SHALL say the section never includes `osq approve`. The seed SHALL
NOT mention retired `features.writes`. The built-in fallback used when the
template file is unreadable SHALL carry the same sections.

#### Scenario: New change proposal
- **WHEN** `osq new <name>` creates a change
- **THEN** its `proposal.md` has the six sections in order, a requirement-and-scenario contract placeholder, `## Human steps` reading `None`, and `verify: node -e "process.exit(0)"` in frontmatter

#### Scenario: Template unreadable
- **WHEN** the packaged `templates/proposal.md` cannot be read
- **THEN** the fallback proposal has the same six sections in the same order

### Requirement: Executor protocol constants and result headings
The step lines of the managed `## Executing a task` section and the body lines
of `## Exiting` SHALL be exported constants in
`src/core/foundation/init-blocks.ts`, and `MANAGED_AGENTS_MD_BODY` SHALL be
assembled from them. `## Exiting` SHALL name the result headings `## Changed`,
`## Deviated`, `## Missing context`, `## Outside scope`, `## Blocked`, and
`## Next` in that order, tell the executor to leave out empty ones, and require
a final `Touched:` line listing every changed file other than the result file.
Each disclosure heading's purpose SHALL name who reads it: `## Deviated` is what
the executor did differently from the task, for the reviewer; `## Missing
context` is what the task lacked, for the planner; `## Outside scope` is what
the executor found broken outside its scope and left alone, for the human.
`## Blocked` is what the executor needs before the task can be finished within
its scope, for the human.

Step 2 SHALL read exactly: `2. Can't finish within your task's scope, or too big
for one pass? Write what you need under ## Blocked in .run/results/<n>.md, and
exit without code.`, with `scope`, `## Blocked`, and `.run/results/<n>.md` in
backticks.

#### Scenario: Result headings defined once
- **WHEN** `MANAGED_AGENTS_MD_BODY` is inspected
- **THEN** it contains every exported executor step line and every exported exit line verbatim, and the exit lines name `## Changed`, `## Deviated`, `## Missing context`, `## Outside scope`, `## Blocked`, `## Next`, and `Touched:`

#### Scenario: Repository copies stay current
- **WHEN** the managed block in the repository's `AGENTS.md` or `.opencode/agent/osq-coder.md` is inspected
- **THEN** it equals `MANAGED_AGENTS_MD_BODY`

#### Scenario: Disclosure headings name their reader
- **WHEN** the exit lines are inspected
- **THEN** `## Deviated` names the reviewer, `## Missing context` names the planner, and `## Outside scope` names the human

#### Scenario: Blocked stop
- **WHEN** step 2 and the exit lines are inspected
- **THEN** step 2 tells an executor that can't finish within its scope to write `## Blocked` and exit without code, and `## Blocked` names the human

### Requirement: Harness agent file diagnostics
When the configured execution harness or planner harness is `opencode`, the
doctor `managed-blocks` check SHALL also inspect
`.opencode/agent/<opencode.agent>.md`, the executor agent file `osq setup`
writes, against the managed `AGENTS.md` block. A missing file, or a missing,
partial, reversed, duplicated, or stale block, SHALL fail the check with a
message that names the file and names `osq setup` as the fix. Other harnesses
SHALL NOT require the file.

#### Scenario: Stale opencode agent file
- **WHEN** the harness is `opencode` and the agent file's managed block differs from the managed `AGENTS.md` block
- **THEN** the `managed-blocks` check fails with a message naming the agent file and `run osq setup`

#### Scenario: Current opencode agent file
- **WHEN** the harness is `opencode` and the agent file holds the current managed block
- **THEN** the agent file does not fail the `managed-blocks` check

#### Scenario: Other harness
- **WHEN** neither the execution harness nor the planner harness is `opencode` and no agent file exists
- **THEN** the agent file does not affect the `managed-blocks` check

### Requirement: One proposal format
The osq schema's proposal template SHALL be byte-identical to
`templates/proposal.md`, the template `osq new` writes. The schema's proposal
instruction and the proposal rules in `templates/openspec/config.yaml` SHALL
name the sections Goal, Verify, Non-goals, Surface, Decisions, Assumptions,
Contract, Human steps, and Delta in that order, the frontmatter `verify`
command, and `features.reads`, and SHALL NOT ask for Why, What Changes,
Capabilities, or Impact sections. The template's `## Surface` section SHALL
hold an HTML comment naming the categories commands, flags, config keys,
frontmatter fields, document sections, dead reasons, and event types, followed
by the line `None`. The template's `## Decisions` section SHALL hold an HTML
comment describing decision lines and departure lines, followed by the line
`None`. The template's `## Assumptions` section SHALL hold an HTML comment
asking for one line per assumption the plan rests on that the human should
check before approving, followed by the line `None`. The managed `PLANNER.md`
block SHALL tell the planner to fill `## Surface` after `## Non-goals`, list
the same categories, and allow a single `None`, and to write `## Assumptions`
after `## Decisions` as `None` or one line per assumption.

#### Scenario: Both proposal entry points agree
- **WHEN** the schema's proposal template and `templates/proposal.md` are compared
- **THEN** they are byte-identical

#### Scenario: Instruction matches the planner
- **WHEN** the schema's proposal instruction and the managed `PLANNER.md` block are inspected
- **THEN** both name `## Goal`, `## Non-goals`, `## Surface`, and `## Human steps`, and the instruction contains no `What Changes` or `Capabilities` section

#### Scenario: Seeded surface section
- **WHEN** `osq new` seeds a proposal
- **THEN** its `## Surface` section follows `## Non-goals`, precedes `## Contract`, and holds the categories comment followed by `None`

#### Scenario: Seeded decisions section
- **WHEN** `osq new` seeds a proposal
- **THEN** its `## Decisions` section follows `## Surface`, precedes `## Contract`, and holds a comment followed by `None`

#### Scenario: Seeded assumptions section
- **WHEN** `osq new` seeds a proposal, or the template file is unreadable and the fallback seeds it
- **THEN** its `## Assumptions` section follows `## Decisions`, precedes `## Contract`, and holds a comment followed by `None`

### Requirement: Repository runs the scaffolded OpenSpec schema
The osq repository SHALL carry `openspec/config.yaml` and
`openspec/schemas/osq/**` byte-identical to the files under
`templates/openspec/` that `osq init` scaffolds, so the repository's own
changes and living specs validate under the schema users get.

#### Scenario: Dogfood copy stays current
- **WHEN** the repository's `openspec/config.yaml` and `openspec/schemas/osq/` files are compared with `templates/openspec/`
- **THEN** both sides hold the same file set and every file is byte-identical

### Requirement: Scaffolded schema refresh
`osq init --refresh-schema` SHALL overwrite `openspec/config.yaml`,
`openspec/schemas/osq/schema.yaml`, `openspec/schemas/osq/README.md`, and
`openspec/schemas/osq/templates/{proposal,spec,tasks}.md` from the installed
templates when their bytes differ, and SHALL print each replaced file as
`refreshed`. Files that already match SHALL stay untouched and print as
`current`, and missing files SHALL be created as usual. Everything else init
does SHALL stay the same. Without the flag, `osq init` SHALL behave and print
exactly as before.

#### Scenario: Stale consumer schema
- **WHEN** a scaffolded schema file differs from the installed template and the consumer runs `osq init --refresh-schema`
- **THEN** the file equals the installed template and init prints it as `refreshed`

#### Scenario: Current schema
- **WHEN** every scaffolded schema file already matches the installed templates
- **THEN** `osq init --refresh-schema` rewrites none of them and prints each as `current`

#### Scenario: Plain init leaves the schema alone
- **WHEN** `osq init` runs without the flag on an initialized project
- **THEN** it reports the schema files as `exists` and leaves them unchanged

### Requirement: Tests read the verified build
No test under `tests/` SHALL run `npm run build`, `pnpm build`, `tsc`,
`vite build`, or `scripts/stage-ui.mjs`, or any other command that writes
`dist/` or `ui/dist/`. A test that needs the build SHALL read the output that
`pnpm verify` built before running tests. When that output is missing, it SHALL
fail with a message that names the missing path and says to run `pnpm build`
before verifying. `tests/package-hygiene.test.ts` SHALL enforce the rule by
scanning test sources.

#### Scenario: Missing build
- **WHEN** `dist/cli/bin.js` is missing and the bin or smoke test runs
- **THEN** it fails naming the path and `pnpm build`, without building

#### Scenario: A test adds a rebuild
- **WHEN** a test source spawns `npm` with `run build`
- **THEN** the package hygiene scan fails, naming the file and line

### Requirement: Serve export flag
`osq serve --export <dir>` SHALL call the dashboard export for the current
project, print the written directory and a reminder that only the project root
and home directory paths were scrubbed, and exit 0 without binding a port or
opening a browser. A refused or failed export SHALL print its reason and exit
1. Without `--export`, `osq serve` SHALL behave as before.

#### Scenario: Export and exit
- **WHEN** a user runs `osq serve --export ./demo` in a project
- **THEN** the snapshot is written to `./demo`, the output names it and the scrub reminder, and no server starts

#### Scenario: Refused target
- **WHEN** `./demo` already contains files
- **THEN** the command prints the refusal and exits 1

### Requirement: Pi configuration and resolution
Configuration SHALL accept harness `pi` and a publicly exported `PiConfig` with
optional non-empty `bin`, `provider`, `model`, and `thinking` strings, and SHALL
reject blank or non-string values naming the key. The binary SHALL resolve from
`pi.bin`, then `OSQ_PI_PATH`, then `pi`. The model SHALL resolve from
`pi.model`, then `OSQ_MODEL` only when Pi is the executor, then Pi's native
default. Effort SHALL be `pi.thinking` or null. The catalog entry SHALL declare
`planner.agent` unsupported.

#### Scenario: Explicit settings win
- **WHEN** `pi.bin` and `pi.model` are set and `OSQ_PI_PATH` and `OSQ_MODEL` are also set
- **THEN** osq uses `pi.bin` and `pi.model`

#### Scenario: Blank setting
- **WHEN** `pi.provider` is an empty string
- **THEN** configuration fails with a message naming `pi.provider`

### Requirement: Pi diagnostics
A catalog entry MAY declare an optional `diagnose` hook, and doctor SHALL run
it after a passing `harness` check without naming any harness. For Pi it SHALL
add a `harness-version` check that warns, without failing, outside
`>=0.87.0 <0.88.0`, and, when `pi.provider` is set, a `harness-auth` check that
runs `pi auth check --provider <name> --json` and fails unless the status is
`ready`, printing the provider and reason.

#### Scenario: Not ready
- **WHEN** doctor runs with `pi.provider: 'deepseek'` and the auth check prints `not_ready` with reason `credentials_not_configured`
- **THEN** the `harness-auth` check fails naming `deepseek` and `credentials_not_configured`

#### Scenario: Untested version
- **WHEN** `pi --version` prints `0.88.0`
- **THEN** the `harness-version` check passes with a warning naming `0.88.0` and the tested range

#### Scenario: No provider
- **WHEN** `pi.provider` is not set
- **THEN** doctor runs no auth check

### Requirement: Planning measurement configuration
Configuration SHALL contain a `planning` block with `idleGapMinutes`, a
positive finite number defaulting to 10, and optional `prices`, a map from model
id to non-negative finite USD prices per million `input`, `output`,
`cacheRead`, and `cacheWrite` tokens. A partial block SHALL keep the defaults,
and an invalid value SHALL be rejected with a diagnostic naming its key.

#### Scenario: Default planning configuration
- **WHEN** no `planning` block is configured
- **THEN** resolved configuration has `planning.idleGapMinutes` 10 and no prices

#### Scenario: Price table
- **WHEN** `planning.prices` names a model with all four prices
- **THEN** resolved configuration keeps that entry and the default idle gap

#### Scenario: Invalid planning value
- **WHEN** `planning.idleGapMinutes` is zero or negative, or a price is negative, missing, or not a number
- **THEN** configuration validation fails naming the offending key

### Requirement: Claude configuration and resolution
Configuration SHALL accept harness `claude` and a publicly exported
`ClaudeConfig` with optional non-empty `bin` and `model` strings and an
optional boolean `sandbox`, and SHALL reject any other value naming the key.
The binary SHALL resolve from `claude.bin`, then `claude`. The model SHALL
resolve from `claude.model`, then `OSQ_MODEL` only when Claude is the executor,
then Claude Code's native default. Effort SHALL be null. The catalog entry
SHALL declare `planner.agent` unsupported.

#### Scenario: Explicit settings win
- **WHEN** `claude.model` is set and `OSQ_MODEL` is also set
- **THEN** osq uses `claude.model`

#### Scenario: Invalid setting
- **WHEN** `claude.sandbox` is the string `"yes"` or `claude.bin` is an empty string
- **THEN** configuration fails with a message naming that key

### Requirement: Claude diagnostics
The `claude` catalog entry SHALL declare a `diagnose` hook that adds a
`harness-version` check failing when `claude --version` is below 2.1.278,
naming the version and the minimum. Its `containment` SHALL pass and say that
file tools are confined to the project and `git` is denied, and that Bash is
sandboxed with no network when `claude.sandbox` is true or unconfined with
open network otherwise; doctor reports it as the `harness-containment` check.
Claude preflight SHALL fail before any task spawns on the same version
condition.

#### Scenario: Old version
- **WHEN** `claude --version` prints `2.1.200 (Claude Code)`
- **THEN** doctor's `harness-version` check fails naming `2.1.200` and `2.1.278`, and preflight fails before any task spawns

#### Scenario: Containment report
- **WHEN** doctor runs with `claude.sandbox: true`
- **THEN** the `harness-containment` check says that Bash is sandboxed without network, that file tools are confined to the project, and that `git` is denied

### Requirement: Active change folder entries
`isActiveChangeFolderName` in `src/core/status/layout.ts` SHALL decide which
changes directory entries are active change folders: every name except those
starting with `_` or `.` and the archive and rejected folders. The watcher cycle
and bare `osq lint` SHALL list change folders through it.

#### Scenario: Watcher skips the rejected folder
- **WHEN** the watcher runs a cycle and the changes directory holds `archive` and `rejected` beside an approved change
- **THEN** it logs no watcher error for either folder and runs the approved change's task

#### Scenario: Bare lint skips the rejected folder
- **WHEN** `osq lint` runs without ids and the changes directory holds `rejected` beside a valid change
- **THEN** it lints only the valid change, reports no finding that names `rejected`, and exits 0

### Requirement: Planner finish and approval handoff
The managed planner block SHALL tell an interactive planner to read what it
needs and then write the change folder, stopping after the task list only when
the human asks to review it first and then saying the folder is not written
yet. It SHALL tell every planner to finish by telling the human, in chat, the
task titles, that the change folder is written and `osq lint` passes, and the
exact `osq approve <id>` to run, and SHALL say the human should not approve
before that message. It SHALL say `## Human steps` never includes
`osq approve`.

#### Scenario: Planner block states the handoff
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it contains no instruction to stop after the task list by default, contains the finishing message with the exact `osq approve <id>`, and says `## Human steps` never includes `osq approve`

### Requirement: Planner delta guidance
The managed planner block SHALL say that guidance a task needs about another
capability's code, such as how to test against it, goes into that capability's
spec through a delta, not only into the task. It SHALL say that replacing a
requirement's behavior is a REMOVED requirement plus an ADDED one, because a
MODIFIED requirement must keep every scenario it already has and `osq lint` and
archive refuse one that drops any.

#### Scenario: Planner block states delta guidance
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it names the other-capability delta rule and the REMOVED plus ADDED rule with its reason

### Requirement: Executor start and ownership wording
Executor step 3 SHALL say that a `verify` naming a file the task creates fails
until that file exists, so starting red is expected. The managed `AGENTS.md`
line about `tasks.md` and `.run/` SHALL be addressed to executors and SHALL say
planners write `tasks.md` and the task files.

#### Scenario: Executor block states the start and ownership rules
- **WHEN** `MANAGED_AGENTS_MD_BODY` or an executor prompt is inspected
- **THEN** step 3 explains the expected red start and the ownership line names executors as the ones who never edit those files and planners as the writers of the task files

#### Scenario: Old blocks refreshed
- **WHEN** `osq init` runs on a project whose `AGENTS.md` and `PLANNER.md` hold the previous managed blocks
- **THEN** both blocks are replaced with the current ones and `osq doctor` reports no managed-block drift

### Requirement: Plan prompt spec list label
The plan prompt's `## Capability Specs` section SHALL start with the sentence
`All living specs. Read the requirements this change writes or whose code it
uses, not whole specs: osq spec <capability> lists them and osq spec
<capability> <requirement> prints one.`, with both `osq spec` commands in
backticks, and SHALL still list every living spec.

#### Scenario: Labeled spec list
- **WHEN** a plan prompt is built for a project with living specs
- **THEN** its `## Capability Specs` section starts with that sentence and lists every `openspec/specs/<capability>/spec.md`

### Requirement: Planning price diagnostics
`osq doctor` SHALL add a `planning-prices` check only when a model named by the
`plan_started` record of a planning session with recorded tokens, in any active
or archived change, has no `planning.prices` entry. The check SHALL pass with a
warning and name each missing key exactly, such as
`planning.prices["claude-opus-5-5"]`, in sorted model order. With no such model
the check list SHALL be unchanged.

#### Scenario: Missing price entry
- **WHEN** an archived change recorded planning tokens from `claude-opus-5-5` and `planning.prices` has no entry for it
- **THEN** doctor prints a `[warn]` `planning-prices` line naming `planning.prices["claude-opus-5-5"]` and still exits zero

#### Scenario: Every model priced
- **WHEN** every model with recorded planning tokens has a price entry, or none recorded tokens
- **THEN** doctor prints no `planning-prices` line

### Requirement: Plan handoff next step
The handoff line, the first line the `osq plan` prompt handoff prints, SHALL
end with ` — next: <next step>` for the change it hands off.

#### Scenario: Fresh handoff
- **WHEN** `osq plan <name>` hands off a new change 021
- **THEN** its handoff line ends with ` — next: unplanned — osq plan 021`

### Requirement: Approve refusal next step
When `osq approve <id>` fails for a change whose folder exists, the
`CommandError` it throws SHALL carry that change's next step as `next`, so
`runCli` prints `Next: <next step>` to stdout after the error. When the folder
does not exist, `next` SHALL be unset and no `Next:` line SHALL print.

#### Scenario: Approving a template
- **WHEN** `osq approve 021` runs on a change that still has the placeholder verify
- **THEN** it fails and prints `Next: unplanned — osq plan 021`

#### Scenario: Error before the next step
- **WHEN** `osq approve 021` fails that way
- **THEN** its `Error approving 021:` line on stderr is printed before its `Next:` line on stdout

### Requirement: Planner human steps guidance
The planner block and osq schema SHALL tell planners to split `## Human steps`
into `### Before approval` and `### After landing`, with steps during the run
under Before approval. They SHALL say that after-landing steps are notes that
nothing waits on, and that a check osq can run goes in `check: <command>` in
the proposal frontmatter, which osq runs after the change-level verify at
archive and again when `osq land` merges a newer default branch. Neither
SHALL name `osq verified`.

#### Scenario: Planner block names the subsections
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it names `### Before approval`, `### After landing`, and `check: <command>`, and does not contain `osq verified`

### Requirement: Import graph lint limits
`limits` SHALL carry `importGraphDepth`, default 2, the import levels the
frozen-test warning follows, and `maxListedImporters`, default 8, the most tests
or files one import-graph warning lists. Both SHALL merge from `osq.config.ts`
like the other limits.

#### Scenario: Deeper reach
- **WHEN** `limits.importGraphDepth` is 3 and a test imports a scoped file three levels away
- **THEN** the frozen-test warning names that test

### Requirement: Architecture decision records
osq SHALL read ADRs from the markdown files directly under `paths.decisions`,
leaving out `README.md`, through one module, `src/core/foundation/decisions.ts`,
that every other part of osq uses. A file whose YAML frontmatter has a `status`
key SHALL be an ADR. Any other markdown file SHALL be ignored and listed as
ignored. An ADR's number SHALL be the leading digits of its file name, as
written, such as `007`, and ADR numbers SHALL compare by numeric value, so
`ADR 7` names `007`. Its title SHALL be its first `# ` heading without a
leading `<number>.`. Its date SHALL be the first `YYYY-MM-DD` on the first
body line that starts with `Date:`, or null when no such line or date exists.
Frontmatter SHALL carry `status`, one of `proposed`,
`accepted`, or `superseded`; `applies_to`, either `all` or a list whose
entries are capability names or `group:<name>`; `rule`, one sentence saying
what a spec must do; and, on a superseded ADR, `superseded_by`, the number of
its replacement. An entry `group:<name>` SHALL name every capability whose
sidecar group is `<name>`: each living capability's `osq.yml`, and each
`specs/<capability>/osq.yml` of an active change folder for a capability with
no living sidecar. An ADR's `appliesTo` SHALL keep the entries as written,
and its `governs` SHALL be `all`, or the capabilities its entries name,
sorted and without repeats. Only accepted ADRs SHALL take effect. An accepted
ADR SHALL govern a change when it applies to `all` or names a capability the
change writes. A missing decisions folder SHALL read as no ADRs.

#### Scenario: Frontmatter ADR
- **WHEN** `decisions/007-ui-framework.md` has frontmatter `status: accepted`, `applies_to: all`, `rule: UI components use React.` and the heading `# 007. UI framework`
- **THEN** osq reads ADR `007` titled `UI framework`, applying to all, with that rule

#### Scenario: Plain markdown ADR
- **WHEN** a file under the decisions folder has no frontmatter
- **THEN** it is listed as ignored and takes no effect

#### Scenario: ADR date
- **WHEN** an ADR's body has the line `Date: 2026-09-18. Revised: 2026-09-26.` under its heading
- **THEN** osq reads its date as `2026-09-18`

#### Scenario: ADR without a date
- **WHEN** an ADR's body has no line starting with `Date:`, or that line holds no `YYYY-MM-DD`
- **THEN** its date reads as null and the ADR is otherwise read as before

#### Scenario: ADR applying to a group
- **WHEN** living `pricing` and `invoices` have sidecar group `sales`, living `ledger` has group `books`, an active change folder holds `specs/quotes/osq.yml` with group `sales`, and ADR 009 has `applies_to` as below
- **THEN** ADR 009's `appliesTo` and `governs` are as below:

| `applies_to` | `appliesTo` | `governs` |
|---|---|---|
| `[group:sales]` | `["group:sales"]` | `["invoices", "pricing", "quotes"]` |
| `[group:sales, ledger]` | `["group:sales", "ledger"]` | `["invoices", "ledger", "pricing", "quotes"]` |
| `[group:sales, pricing]` | `["group:sales", "pricing"]` | `["invoices", "pricing", "quotes"]` |
| `[group:empty]` | `["group:empty"]` | `[]` |
| `all` | `all` | `all` |

#### Scenario: Group ADR governs a change
- **WHEN** accepted ADR 009 applies to `[group:sales]` and a change writes `quotes`, whose sidecar in the change folder names `sales`
- **THEN** `governingAdrs` for that change's written capabilities lists ADR 009

### Requirement: Architecture decision validation
Validation SHALL report an error for an ADR whose `status` is not one of the
three values, an accepted ADR without a valid `applies_to`, an accepted ADR
whose `rule` is missing, spans more than one line, or is longer than
`limits.maxRuleLength` characters, and a superseded ADR whose `superseded_by`
is missing or names no existing ADR. It SHALL report a warning for each
ignored file, for each capability name in `applies_to` that has no living
spec, since the capability may not exist yet, and for each `group:<name>`
entry that no living capability's sidecar names, as
`<path>: applies_to group "<name>" has no living capability`.

#### Scenario: Rule too long
- **WHEN** an accepted ADR's rule is one character longer than `limits.maxRuleLength`
- **THEN** validation reports an error naming the ADR and the limit

#### Scenario: Future capability
- **WHEN** an accepted ADR applies to `ingress` and no living spec named `ingress` exists
- **THEN** validation reports a warning, not an error

#### Scenario: Group validation
- **WHEN** an accepted ADR `decisions/009-sales.md` applies to the group below, living `pricing` has sidecar group `sales`, and only an active change folder's sidecar names group `drafts`
- **THEN** validation reports the warnings below and no error:

| `applies_to` | Warnings |
|---|---|
| `[group:sales]` | none |
| `[group:drafts]` | `decisions/009-sales.md: applies_to group "drafts" has no living capability` |
| `[group:empty]` | `decisions/009-sales.md: applies_to group "empty" has no living capability` |

### Requirement: Project rules block
`osq init` SHALL write a project rules block into AGENTS.md between
`<!-- OSQ:RULES:START -->` and `<!-- OSQ:RULES:END -->`, directly before the
`<!-- OSQ:START -->` managed block and separated from it by one blank line.
The block SHALL hold the heading `## Project rules`, a blank line, and one line
per accepted ADR that applies to all, in number order, each reading
`- <rule> ADR <number>`, such as `- UI components use React. ADR 007`. With no
such ADR the block SHALL be absent, and `osq init` SHALL remove one that
exists. Writing the block SHALL never change AGENTS.md content outside its
markers, including the osq managed block, and a second run SHALL change
nothing.

#### Scenario: Two system-wide rules
- **WHEN** ADRs 003 and 007 are accepted and apply to all, and `osq init` runs twice
- **THEN** AGENTS.md holds one rules block with the 003 line before the 007 line, directly before the managed block, and the second run leaves the file byte-identical

#### Scenario: Superseded rule
- **WHEN** ADR 003 becomes superseded by accepted system-wide ADR 008 and `osq init` runs
- **THEN** the 003 line is gone and the 008 line is present

### Requirement: Decisions doctor check
`osq doctor` SHALL add a `decisions` check, after `managed-blocks`, when the
decisions folder holds a markdown file other than `README.md` or AGENTS.md
holds a rules marker. The check SHALL fail on any validation error, on a rules
block that doesn't match the accepted ADRs, saying to run `osq init`, and on
more system-wide rules than `limits.maxProjectRules`, naming the limit. With no
failure, it SHALL pass with a warning when at least one validation warning
exists or no accepted ADR applies to `all`. The warning SHALL list each
ignored file and unknown capability, then, when no accepted ADR applies to
`all`, `no accepted ADR applies to all; write the architecture and style ADRs
first`, joined with `; `. Without ADR files or a rules marker, the check list
SHALL be unchanged.

#### Scenario: Stale block
- **WHEN** a new accepted system-wide ADR is added and `osq init` has not run
- **THEN** doctor prints `[fail] decisions:` with a message naming `osq init`, and passes after `osq init`

#### Scenario: Ignored file
- **WHEN** the decisions folder holds one ADR with frontmatter and one without
- **THEN** doctor prints a `[warn] decisions:` line naming the file without frontmatter and exits zero

#### Scenario: No system-wide ADR
- **WHEN** a project's only ADR is the proposed starter from `osq init`
- **THEN** doctor prints `[warn] decisions: no accepted ADR applies to all; write the architecture and style ADRs first` and exits zero

#### Scenario: System-wide ADR accepted
- **WHEN** the starter is accepted with a `rule` and `osq init` has written the rules block
- **THEN** the `decisions` check passes with no warning

### Requirement: Plan prompt architecture decisions
When the project has at least one accepted ADR, the plan prompt SHALL carry an
`## Architecture Decisions` section after `## Capability Specs` and before
`## Brief`. It SHALL start with the sentence
`Read in full every ADR that applies to all, and every ADR that applies to a capability this change writes. Name each governing capability ADR in the proposal's ## Decisions section.`
and list each accepted ADR in number order as
`- ADR <number>: <title>. Applies to: <all, or capability names joined by ", ">. Rule: <rule> Path: <repository-relative path>`.
Proposed and superseded ADRs SHALL NOT appear. Without an accepted ADR the
section SHALL be absent.

#### Scenario: Accepted and superseded ADRs
- **WHEN** ADR 003 is superseded and ADRs 007 and 009 are accepted
- **THEN** the section lists 007 and 009 with their scopes, rules, and paths, and does not mention 003

### Requirement: Planner decisions guidance
The managed `PLANNER.md` block SHALL tell the planner to write `## Decisions`
after `## Surface`, with one line per accepted ADR that governs a capability
the change writes saying what the decision means for this change, to name a
system-wide ADR only to depart from it, to start a departure line with
`Departs from ADR <n>:` and give the reason, to treat a needed departure as a
reason for a new ADR, to write `None` when no ADR governs the change, and to
repeat a rule in a task only when that task touches the area.

#### Scenario: Planner block names the section
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it names `## Decisions`, `Departs from ADR <n>:`, and `None`

### Requirement: Decision limits
`limits` SHALL carry `maxRuleLength`, default 160, the most characters an
accepted ADR's rule may have, and `maxProjectRules`, default 10, the most
system-wide rules the AGENTS.md block may hold. Both SHALL merge from
`osq.config.ts` like the other limits.

#### Scenario: Configured rule length
- **WHEN** `osq.config.ts` sets `limits.maxRuleLength` to 40
- **THEN** an accepted ADR with a 41-character rule fails validation naming 40

### Requirement: Decision checks and denied packages
ADR frontmatter MAY carry `checks`, a list of repository-relative test files
that enforce the decision, and `denies`, a list of package names the decision
forbids. Each ADR SHALL read both as lists, empty when the field is missing,
with each check path trimmed, using forward slashes, and without a leading
`./`. Validation SHALL report an error for a field that is not a list of
non-empty strings. Only accepted ADRs' checks and denied packages SHALL take
effect.

#### Scenario: Checks and denies read
- **WHEN** an accepted ADR has `checks: [./tests/adapter-imports.test.ts]` and `denies: [vue, "@vue/runtime-core"]`
- **THEN** it reads checks `tests/adapter-imports.test.ts` and denies `vue` and `@vue/runtime-core`

#### Scenario: Malformed denies
- **WHEN** an ADR has `denies: vue`
- **THEN** validation reports an error naming the ADR and `denies`

### Requirement: Decision check files in doctor
The `decisions` doctor check SHALL fail when a check file named by an accepted
ADR doesn't exist, naming the ADR and the file. A missing check file on a
proposed or superseded ADR SHALL NOT fail it.

#### Scenario: Missing check file
- **WHEN** accepted ADR 009 names `tests/adapter-imports.test.ts` and the file doesn't exist
- **THEN** doctor prints `[fail] decisions:` naming ADR 009's path and `tests/adapter-imports.test.ts`

### Requirement: Traceability configuration
`osq.config.ts` MAY set `traceability.capabilities` to `'all'` or a list of
capability names, and `traceability.mode` to `warn` or `require`. The resolved
config SHALL always hold `traceability`, defaulting to
`{ capabilities: [], mode: 'warn' }`, with a partial block keeping each
missing default. `defineConfig` SHALL throw
`traceability.capabilities must be 'all' or a list of capability names` or
`traceability.mode must be one of warn, require` for any other value.

#### Scenario: Default opts nothing in
- **WHEN** `osq.config.ts` has no `traceability` block
- **THEN** the resolved config holds `{ capabilities: [], mode: 'warn' }`

#### Scenario: Invalid mode
- **WHEN** `traceability.mode` is `strict`
- **THEN** `defineConfig` throws `traceability.mode must be one of warn, require`

### Requirement: Testing package subpath
`package.json` SHALL export `./testing`, with `types` at
`./dist/testing/index.d.ts` and `import` at `./dist/testing/index.js`, beside
the existing `.` export. It SHALL add no runtime dependency.

#### Scenario: Subpath resolves after build
- **WHEN** `pnpm build` has run
- **THEN** both files the `./testing` export names exist

### Requirement: Traceability instruction blocks
When at least one capability is opted in, `osq init` SHALL write a block
between `<!-- OSQ:TRACEABILITY:START -->` and `<!-- OSQ:TRACEABILITY:END -->`
directly after the managed block's `<!-- OSQ:END -->` line. It goes in
PLANNER.md and in AGENTS.md, or at the end of a file without a managed block.
With none opted in, `osq init` SHALL remove any such block and leave both files
otherwise unchanged. `<scope>` below is `every capability` for `'all'` and
otherwise the opted-in names joined by `, `.

The PLANNER.md block SHALL read:

```
## Traceability

Traceability covers <scope>.

- Under `## Scenarios` in each task, list the scenarios its tests prove as `- <capability>: <scenario name>`, and scope their test files.
- Give a scenario with more than one case a table of exact inputs and outputs directly under its THEN.
- Put every test that names a modified scenario in its task's scope with `tests.modify: true`; `osq lint` lists them.
- Have exported functions tagged with `@scenario` and `@adr`.
```

The AGENTS.md block SHALL read:

```
## Traceability

For <scope>:

- Prove each scenario with `import { scenario } from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', { covers: fn }, ({ run, then, each }) => ...)`, with literal names. Call `fn` only through `run`.
- Take expected values from the scenario's THEN lines and tables, never from running the code.
- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.
- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.
```

`osq doctor` SHALL fail with
`` <file> traceability block is missing; run `osq init` ``,
`` <file> traceability block is out of date; run `osq init` ``, or
`` <file> has an unexpected traceability block; run `osq init` ``
when either file's block differs from the canonical one.

#### Scenario: Opted in
- **WHEN** `traceability.capabilities` is `['pricing']` and `osq init` runs
- **THEN** AGENTS.md and PLANNER.md each hold their block naming `pricing`, directly after `<!-- OSQ:END -->`

#### Scenario: Not opted in
- **WHEN** no capability is opted in and `osq init` runs
- **THEN** AGENTS.md and PLANNER.md are byte for byte what they were before this change, and `osq doctor` reports no traceability problem

### Requirement: Focused test command
`traceability.focusedTests` in `osq.config.ts` MAY hold a command containing
`{files}`. It is unset by default, and the resolved `traceability` block SHALL
leave it out when unset. Any other value SHALL make `defineConfig` throw
`traceability.focusedTests must be a command containing {files}`. osq documents
`node --test --test-reporter=tap {files}` as the reference command.

#### Scenario: Unset by default
- **WHEN** `osq.config.ts` sets `traceability.capabilities` but not `focusedTests`
- **THEN** the resolved `traceability` block has no `focusedTests`

#### Scenario: Missing placeholder
- **WHEN** `traceability.focusedTests` is `node --test`
- **THEN** `defineConfig` throws `traceability.focusedTests must be a command containing {files}`

### Requirement: Mutation configuration
`traceability.mutation` in `osq.config.ts` MAY hold `command`, a non-empty
string, and `budgetSeconds`, a positive number that defaults to 300. Setting
the block turns the mutation check on for opted-in capabilities. The resolved
`traceability` block SHALL leave `mutation` out when it is unset. `defineConfig`
SHALL throw `traceability.mutation.command must be a non-empty command` or
`traceability.mutation.budgetSeconds must be a positive number` for any other
value.

#### Scenario: Off by default
- **WHEN** `osq.config.ts` sets `traceability.capabilities` but no `mutation`
- **THEN** the resolved `traceability` block has no `mutation`

#### Scenario: Budget defaults
- **WHEN** `traceability.mutation` is `{ command: 'npx stryker run' }`
- **THEN** the resolved block holds that command and `budgetSeconds: 300`

### Requirement: Git read timeout
`timeouts.gitSeconds` in `osq.config.ts` SHALL bound each git read osq makes,
and SHALL default to 10 seconds when unset.

#### Scenario: Timeout unset
- **WHEN** `osq.config.ts` sets no `timeouts.gitSeconds`
- **THEN** each git read is bounded by 10 seconds

### Requirement: Doctor git check
`osq doctor` SHALL print a `git` line after the `validator` line. It SHALL pass
with git's version when `GitVcs` is selected, and SHALL pass with a warning
that names the reason git checks are off otherwise. When any of `GIT_DIR`,
`GIT_INDEX_FILE` or `GIT_WORK_TREE` is set in osq's environment, doctor SHALL
add a `git-env` line that passes with a warning naming each variable set, and
saying that osq's own git reads ignore them while verify commands and hooks
do not. Neither line SHALL change doctor's exit code.

#### Scenario: Repository root
- **WHEN** doctor runs at the top level of a git repository
- **THEN** it prints `[ok] git:` followed by git's version

#### Scenario: Git absent
- **WHEN** doctor runs and the git binary cannot be found
- **THEN** it prints `[warn] git: git not found; git checks off` and its exit code is unchanged

#### Scenario: GIT_DIR set
- **WHEN** doctor runs with `GIT_DIR` set
- **THEN** it prints a `[warn] git-env:` line naming `GIT_DIR`

### Requirement: osq's own decision records validate
Every ADR in osq's `decisions/` SHALL carry osq frontmatter. Reading the folder
and validating it against osq's living specs SHALL yield no ignored file, no
error, and no warning, and `checkProjectRules` SHALL report no error for osq's
AGENTS.md. `decisions/README.md` SHALL describe the frontmatter format. The
test of these records SHALL NOT pin ADR numbers, statuses, or which ADRs apply
to all.

#### Scenario: Own ADRs validate
- **WHEN** osq's own decisions folder is read and validated against its living specs
- **THEN** it yields at least one ADR, no ignored file, no error, and no warning, and the rules block check reports no error

#### Scenario: One more ADR
- **WHEN** a copy of osq's decisions folder and AGENTS.md gains a valid accepted ADR that applies to all, and `writeRulesBlock` refreshes the copy's rules block
- **THEN** the same checks report no error and no warning

### Requirement: Baseline verify configuration
`gates.baselineVerify` in `osq.config.ts` MAY name the command the watcher
runs as a change's baseline. When set, it SHALL be a non-empty string after
trimming, and validation SHALL keep it trimmed. When it is unset,
`validateGatesConfig` SHALL leave the key out of its result, and no baseline
SHALL run.

#### Scenario: Command set
- **WHEN** `osq.config.ts` sets `gates: { baselineVerify: ' pnpm verify ' }`
- **THEN** the loaded gates carry `baselineVerify: 'pnpm verify'`

#### Scenario: Empty command
- **WHEN** `osq.config.ts` sets `gates: { baselineVerify: '  ' }`
- **THEN** loading fails with `gates.baselineVerify must be a non-empty command`

### Requirement: Version control configuration
`osq.config.ts` MAY carry a `vcs` block. `enabled` SHALL be a boolean and
default to false. `author`, when set, SHALL have the form `Name <email>`, and
SHALL be required when `enabled` is true. `worktreeRoot`, `prepare`, and
`defaultBranch`, when set, SHALL be non-empty strings after trimming, kept
trimmed. A loaded config SHALL always carry `vcs`. `timeouts.gitCommitSeconds`
MAY bound each commit osq makes, and SHALL default to 120 when unset.
`timeouts.gitWorktreeRemoveSeconds` MAY bound each `git worktree remove` osq
runs, and SHALL default to 1800 from `DEFAULT_GIT_WORKTREE_REMOVE_SECONDS` in
`src/core/foundation/config-vcs.ts` when unset, long enough to delete a
worktree holding a multi-gigabyte build folder.

#### Scenario: Block unset
- **WHEN** `osq.config.ts` has no `vcs` block
- **THEN** the loaded config carries `vcs: { enabled: false }`

#### Scenario: Enabled without an author
- **WHEN** `osq.config.ts` sets `vcs: { enabled: true }`
- **THEN** loading fails with `vcs.author is required when vcs.enabled is true`

#### Scenario: Malformed author
- **WHEN** `osq.config.ts` sets `vcs: { author: 'osq' }`
- **THEN** loading fails with `vcs.author must look like "Name <email>"`

#### Scenario: Default branch trimmed
- **WHEN** `osq.config.ts` sets `vcs: { defaultBranch: ' trunk ' }`
- **THEN** the loaded config carries `defaultBranch: 'trunk'`, and a blank `defaultBranch` fails with `vcs.defaultBranch must be a non-empty string if provided`

### Requirement: Doctor version control warnings
With `vcs.enabled` and `GitVcs` selected, `osq doctor` SHALL add a passing
warning line after the `git` line for each of these that holds: `vcs-prepare`
when the project root has `pnpm-lock.yaml`, `package-lock.json`, `yarn.lock`,
`bun.lock`, or `bun.lockb` and `vcs.prepare` is unset; `git-hooks` naming each
active commit hook; and `git-signing` when `commit.gpgsign` is true. With
`vcs.enabled` off, none of them SHALL appear, and none SHALL change doctor's
exit code.

#### Scenario: Lockfile without prepare
- **WHEN** doctor runs with `vcs.enabled`, a `pnpm-lock.yaml`, and no `vcs.prepare`
- **THEN** it prints a `[warn] vcs-prepare:` line naming `pnpm-lock.yaml`

#### Scenario: Pre-commit hook
- **WHEN** doctor runs with `vcs.enabled` in a repository with an executable `pre-commit` hook
- **THEN** it prints a `[warn] git-hooks:` line naming `pre-commit`

#### Scenario: Flag off
- **WHEN** doctor runs with `vcs.enabled` off in that same repository
- **THEN** it prints no `vcs-prepare`, `git-hooks`, or `git-signing` line

### Requirement: Config file errors
When `osq.config.ts`, `osq.config.js`, or `osq.config.mjs` exists and fails to
import or validate, `loadConfig` SHALL reject with a `ConfigLoadError` whose
message is `Failed to load <absolute path>: <original message>`. It SHALL
import the file with jiti aliasing `@matteeh/osq` to the running osq's own
entry, `src/index` under `tsx` and `dist/index` once built. A project with no
config file SHALL load the defaults as before.

#### Scenario: Validation error
- **WHEN** `osq.config.ts` calls `defineConfig({ vcs: { author: 'osq' } })`
- **THEN** `loadConfig` rejects with a `ConfigLoadError` naming the file and `vcs.author must look like "Name <email>"`

#### Scenario: Import error
- **WHEN** `osq.config.ts` has a syntax error
- **THEN** `loadConfig` rejects with a `ConfigLoadError` naming the file

#### Scenario: Scaffolded config without node_modules
- **WHEN** a temporary project has only the `osq.config.ts` that `osq init` writes, with its `'pi'` replaced by `'codex'`, `OSQ_HARNESS` unset, and no `node_modules`
- **THEN** `loadConfig` resolves with harness `codex` from that file

#### Scenario: Doctor
- **WHEN** `osq doctor` runs with a config file that fails to validate
- **THEN** its `config` check fails with `failed to load: ` followed by the `ConfigLoadError` message

### Requirement: Config error exit
When any command rejects with a `ConfigLoadError` or a version-control
`NestedRootError`, the command line SHALL print `Error: <message>` to stderr,
without a stack trace, and set the exit code to 1 without ending the process.
`osq init` SHALL load config like every other command and SHALL NOT fall back
to the defaults. Any other error that is not a `CommandError` SHALL propagate
as before.

#### Scenario: Status with a broken config
- **WHEN** `osq status` runs in a project whose config fails to validate
- **THEN** stderr holds `Error: Failed to load ` and the file, and the exit code is 1

#### Scenario: Init with a broken config
- **WHEN** `osq init` runs in that project
- **THEN** it prints the same error, exits 1, and scaffolds nothing

#### Scenario: Doctor below the repository root with git on
- **WHEN** `osq doctor` runs through `runCli` in the folder `<outer>/sub` of version-control "Commands below the root with git on"
- **THEN** stderr is exactly `Error: ` followed by the message of version-control "Folder below the root with git on" and a newline, and the exit code is 1

### Requirement: OpenCode diagnostics
The opencode catalog entry SHALL declare a `diagnose` hook adding a
`harness-version` check. It SHALL read the first `major.minor.patch` in the
`--version` output, so `opencode v2.0.18` reads as `2.0.18`. Inside
`>=2.0.0 <3.0.0` the check SHALL pass with `opencode <version> (tested >=2.0.0 <3.0.0)`.
Below 2.0.0 it SHALL fail with
`opencode <version> is not supported; the opencode adapter needs opencode 2 (tested >=2.0.0 <3.0.0)`.
At 3.0.0 or above, or when no version can be read, it SHALL pass with a
warning, `opencode <version> is outside the tested range >=2.0.0 <3.0.0`.

#### Scenario: Version 2
- **WHEN** `opencode --version` prints `opencode v2.0.18`
- **THEN** the `harness-version` check passes naming `2.0.18` and the tested range

#### Scenario: Version 1
- **WHEN** `opencode --version` prints `1.14.3`
- **THEN** the `harness-version` check fails naming `1.14.3`, and doctor exits 1

#### Scenario: Version 3
- **WHEN** `opencode --version` prints `opencode v3.0.0`
- **THEN** the `harness-version` check passes with a warning naming `3.0.0`

### Requirement: Inbox dispatch command
`osq inbox` SHALL read the dispatch items, order them, and read the first
item's card, writing nothing. It SHALL print `Needs you (<n>):`, then one line
per item in order,
`  <position>. <kind> <id> <title>[ task <n>: <task title>] (<reason>)`,
then a blank line and the first item's card. The card SHALL start with
`<kind>: <folder>`, then `  why: <reason>`, then the card data for its kind,
then `Actions:` with one `  <command>` line per command. An empty inbox SHALL
print `Nothing needs you.` With `--json`, it SHALL print
`{ "watcherIdle": <bool>, "items": [...] }`, where each item holds its
kind, change, task, weight, reason, commands, and card. It SHALL exit zero.
Bare `osq` and `osq --json` SHALL be unchanged. `limits.cardOutputLines`
SHALL default to 20. When stdin and stdout are both terminals and neither
`--json` nor `--follow` is given, `osq inbox` SHALL run the card session
instead of printing, as "Inbox cards on a terminal" says.

#### Scenario: Ordered list and first card
- **WHEN** a project has a halt item and an approval item whose change two others depend on, and the watcher has no runnable change
- **THEN** `osq inbox` lists the approval first, then the halt, and prints the approval's card with its goal and `osq approve <id>` under `Actions:`

#### Scenario: JSON
- **WHEN** `osq inbox --json` runs on the same project
- **THEN** the output parses as JSON with `watcherIdle` true and two items that each carry a card

#### Scenario: Empty
- **WHEN** nothing needs a human
- **THEN** `osq inbox` prints `Nothing needs you.`

#### Scenario: Registered
- **WHEN** `createProgram` builds the CLI
- **THEN** it has an `inbox` command with a `--json` option, and bare `osq` still runs the attention inbox

### Requirement: Inbox configuration
`defineConfig` SHALL validate an optional `inbox` block over these defaults
and put the result on `OsqConfig.inbox`:

- `sound`: `default`. One of `default`, `bell`, `off`, or any other
  non-empty string, which is a sound file path relative to the project root.
- `quietHours`: `null`, or a string `HH:MM-HH:MM` in local time, where each
  hour is `00` to `23`, each minute `00` to `59`, and the two times differ.
- `soundWindowSeconds`: 5. A finite number zero or greater.
- `eventDebounceMs`: 200. A finite number zero or greater.
- `pollSeconds`: 300. A finite number greater than zero. It is the slow
  backstop for `osq inbox --follow` and the dashboard server; osq's own git
  writes reach both through the tree record.

A partial block SHALL keep each missing value's default. Any other value
SHALL throw an error that names the key, such as `inbox.quietHours must be
HH:MM-HH:MM with two different times`. `parseQuietHours` SHALL return the
start and end as minutes after midnight. `src/index.ts` SHALL export the
`InboxConfig` type.

#### Scenario: Defaults
- **WHEN** `defineConfig({})` runs
- **THEN** `inbox` is `{ sound: 'default', quietHours: null, soundWindowSeconds: 5, eventDebounceMs: 200, pollSeconds: 300 }`

#### Scenario: Partial block
- **WHEN** `defineConfig({ inbox: { quietHours: '22:00-07:00' } })` runs
- **THEN** `inbox.quietHours` is `22:00-07:00` and the other four values are the defaults

#### Scenario: Invalid quiet hours
- **WHEN** `inbox.quietHours` is `25:00-07:00`, `22:00-22:00`, or `10pm-7am`
- **THEN** `defineConfig` throws an error naming `inbox.quietHours`

#### Scenario: Invalid poll interval
- **WHEN** `inbox.pollSeconds` is 0
- **THEN** `defineConfig` throws an error naming `inbox.pollSeconds`

#### Scenario: Invalid sound
- **WHEN** `inbox.sound` is an empty string or a number
- **THEN** `defineConfig` throws an error naming `inbox.sound`

#### Scenario: Loaded from the config file
- **WHEN** `osq.config.ts` sets `inbox: { sound: 'bell' }`
- **THEN** `loadConfig` returns `inbox.sound` as `bell`

### Requirement: Inbox follow flag
`osq inbox --follow` SHALL run the dispatch follow loop until interrupted,
with the inbox sound built from the config, and SHALL stop cleanly on
SIGINT. `inboxDispatchCommand` SHALL take `follow`, `signal`, `sound`,
`watch`, `schedule`, `every`, and `now` options so tests drive the loop
without a terminal, a real watcher, a real timer, or a real sound. With `--json`, `--follow` SHALL print
`osq inbox: --follow prints text; drop --json` to stderr and exit with
code 1. Without `--follow`, `osq inbox` and `osq inbox --json` SHALL print
what they printed before. `formatDispatchItemSummary` SHALL return
`<kind> <id> <title>[ task <n>: <task title>] (<reason>)`, the text that
follows the position on each line of `osq inbox`'s list.

#### Scenario: Follow through the command
- **WHEN** `inboxDispatchCommand({ follow: true })` runs with a fake watcher, a recording sound, and a signal that aborts after one event
- **THEN** it prints `osq inbox`'s text, the waiting line, one line per new item, and resolves after the abort

#### Scenario: JSON refused
- **WHEN** `osq inbox --follow --json` runs
- **THEN** stderr holds `osq inbox: --follow prints text; drop --json` and the exit code is 1

### Requirement: Inbox wait log wiring
`inboxDispatchCommand` SHALL take `home`, defaulting to `os.homedir()`.
The card session SHALL run with a recorder from
`createWaitRecorder(cwd, 'cards', { home, stderr })` and `--follow` with one
from `createWaitRecorder(cwd, 'follow', { home, stderr })`, and both SHALL
get `home` in their watch options. The printed and `--json` output SHALL
read through `readDispatch` and `readDispatchQueue` with `home`, and SHALL
write nothing.

#### Scenario: Session writes the log
- **WHEN** `inboxDispatchCommand` runs with `isTerminal` true, scripted key `q`, a temporary home, and a project with one approval item
- **THEN** the wait log under the temporary home holds `start`, a `seen` for the approval with `unobserved: true`, `top`, `opened`, and `stop`

#### Scenario: Follow writes the log
- **WHEN** it runs with `follow` and a temporary home, and the signal aborts after the first derivation
- **THEN** the wait log under the temporary home holds a `start` with mode `follow` and a `stop`

#### Scenario: Printing writes nothing
- **WHEN** it runs with `isTerminal` false, and again with `json`, under a temporary home
- **THEN** nothing exists under the temporary home's `.osq`

#### Scenario: Printed order uses first seen
- **WHEN** the wait log under the temporary home has the higher of two equal approval items first seen earlier
- **THEN** the printed list shows the higher change id first

### Requirement: Traceability capability names
When `traceability.capabilities` is a list and the project holds at least
one living capability spec, `loadConfig` SHALL check every name in it after
the config is defined. A name SHALL pass when it has a living spec or when
a proposal under `<openspecRoot>/changes/<folder>/proposal.md`, outside the
archive, lists it in `creates`. Otherwise `loadConfig` SHALL throw
`traceability.capabilities names unknown capability <name>; did you mean <nearest>?`,
with `nearestCapability` giving the nearest name and the suffix left out
when there is none, wrapped as a `ConfigLoadError` naming the config file.
`'all'`, and a project with no living capability spec, SHALL pass
unchecked.

#### Scenario: Misspelled name
- **WHEN** a project with a living `pricing` spec sets `traceability.capabilities: ['pricng']`
- **THEN** `loadConfig` throws a `ConfigLoadError` whose message ends with `traceability.capabilities names unknown capability pricng; did you mean pricing?`

#### Scenario: Real name
- **WHEN** it sets `traceability.capabilities: ['pricing']`
- **THEN** `loadConfig` returns the config

#### Scenario: Created by an active change
- **WHEN** it sets `traceability.capabilities: ['gadgets']` and an active change's proposal lists `creates: [gadgets]`
- **THEN** `loadConfig` returns the config

#### Scenario: No living specs
- **WHEN** a project with no living capability spec sets `traceability.capabilities: ['pricing']`
- **THEN** `loadConfig` returns the config

### Requirement: Capability groups configuration
`osq.config.ts` MAY set `capabilities.requireGroups` to a boolean. The
resolved config SHALL always hold `capabilities`, defaulting to
`{ requireGroups: false }`, and a value that is not a boolean SHALL fail
with `capabilities.requireGroups must be a boolean`.

#### Scenario: Default
- **WHEN** a project's config sets no `capabilities`
- **THEN** the resolved `capabilities.requireGroups` is false

#### Scenario: Opt in
- **WHEN** it sets `capabilities: { requireGroups: true }`
- **THEN** the resolved `capabilities.requireGroups` is true

#### Scenario: Invalid
- **WHEN** it sets `capabilities: { requireGroups: 'yes' }`
- **THEN** defining the config fails with `capabilities.requireGroups must be a boolean`

### Requirement: Graph command
`osq graph --json` SHALL print `serializeWebJson` of `getSystemGraph` for the
current project, followed by a newline, to stdout. `osq graph` without
`--json` SHALL print three lines:

```
Nodes: <kind> <count>, ...
Edges: <kind> <count>, ...
Gaps: untested <n>, unclaimed <n>, unowned <n>
```

`Nodes` and `Edges` SHALL list only kinds with a count above zero, in the
order "System graph document" and "System graph links" list the kinds, with
`owns`, `proves`, `covers`, `serves`, and `follows` after `imports` in that
order. A failure, such as a config error, SHALL print its message to stderr
and exit one. The command SHALL write no file.

#### Scenario: JSON output
- **WHEN** `osq graph --json` runs in a fixture project
- **THEN** stdout parses to the same document `getSystemGraph` returns for that project

#### Scenario: Summary output
- **WHEN** `osq graph` runs in a project with two capabilities without sidecars, three requirements, and one unowned file
- **THEN** stdout starts with `Nodes: capability 2, requirement 3,` and its last line is `Gaps: untested 0, unclaimed 0, unowned 1`

### Requirement: Land command
`osq land <id>` SHALL run `landChange` for the id in the current directory,
print each of its lines to stdout, and exit with its code. It SHALL pass
`landChange` a progress callback that prints each progress line to stderr, so
stdout holds only the land's result. On a refusal or a stop it SHALL print
only the message to stderr and exit one. `landCommand` SHALL take the command
inputs, as `messageCommand` does, and SHALL load `osq.config.ts` inside its
error handling, so a configuration error prints its message and exits one. `createProgram` SHALL register it through
`registerLandCommand`, and the `doctor` command through
`registerDoctorCommand` in `src/cli/doctor.ts`, with its description and
behaviour unchanged.

#### Scenario: Land prints its lines
- **WHEN** `osq land <id>` lands an archived change
- **THEN** stdout holds `Landed <folder> as <commit>`, `Removed worktree <path>`, and `Kept branch osq/<folder>`, in that order and nothing else, and the exit code is zero

#### Scenario: Refusal on stderr
- **WHEN** `osq land <id>` refuses
- **THEN** stdout is empty, stderr holds the refusal, and the exit code is one

#### Scenario: Registered commands
- **WHEN** `osq --help` runs
- **THEN** it lists `land <id>` and `doctor`

#### Scenario: Progress on stderr
- **WHEN** `osq land <id>` syncs because the default branch moved
- **THEN** the sync's progress line is on stderr, and stdout holds only the land's result lines

### Requirement: osq's decisions index is complete
The index in osq's `decisions/README.md` SHALL link every ADR file in
`decisions/` exactly once, and no index link SHALL name a file that doesn't
exist. The test of the index SHALL NOT name an ADR number.

#### Scenario: Index lists every ADR
- **WHEN** the index in osq's `decisions/README.md` is read next to the ADR files in `decisions/`
- **THEN** every ADR file is linked exactly once, and every link names an ADR file that exists

### Requirement: Land message command
`osq message <id>` SHALL print the commit message that "Squash commit
message" builds to stdout, exactly and with nothing else. It is the message
`osq land <id>` commits. It SHALL then print `Branch: osq/<folder>` to stderr,
and nothing else there, and exit zero. On a refusal it SHALL print only the
refusal to stderr and exit one. It SHALL write no file and run no git command
that writes.

#### Scenario: Message is the land commit's message
- **WHEN** a change has archived in its worktree, `osq message <id>` prints its message, and `osq land <id>` then lands the change
- **THEN** the land commit's message equals that stdout, and `git interpret-trailers --parse` over it prints every trailer of "Squash commit message"

#### Scenario: Branch on stderr
- **WHEN** `osq message <id>` succeeds
- **THEN** stderr is exactly `Branch: osq/<folder>` and a newline, and stdout holds only the message

#### Scenario: Refusal
- **WHEN** `osq message <id>` refuses
- **THEN** stdout is empty, stderr holds the refusal, and the exit code is one

### Requirement: Sync command
`osq sync <id>` SHALL run `syncChange` for the id in the current directory,
print its line to stdout, and exit zero. It SHALL pass `syncChange` a progress
callback that prints each progress line to stderr, so stdout holds only the
result. On a refusal or a stop it SHALL print only the message to stderr and
exit one. `syncCommand` in `src/cli/sync.ts` SHALL take the command inputs,
as `landCommand` does, and SHALL load `osq.config.ts` inside its error
handling, so a configuration error prints its message and exits one. `createProgram` SHALL register it through
`registerSyncCommand` with the description `merge the default branch into a
change's branch`.

#### Scenario: Sync prints its line
- **WHEN** `osq sync <id>` merges the default branch into an active change's branch
- **THEN** stdout holds only `Synced osq/<folder> with main`, stderr holds the progress line, and the exit code is zero

#### Scenario: Sync refusal on stderr
- **WHEN** `osq sync <id>` runs with `vcs.enabled` off
- **THEN** stdout is empty, stderr holds `osq sync needs vcs.enabled and git`, and the exit code is one

#### Scenario: Sync is registered
- **WHEN** `osq --help` runs
- **THEN** it lists `sync <id>`

### Requirement: Command errors
`src/cli/command-error.ts` SHALL export `CommandError`, an `Error` named
`CommandError` with a readonly `exitCode`, default 1, and a readonly `next`
step or `undefined`. No file under `src/cli/` SHALL call `process.exit`, no
file under `src/cli/` other than `run.ts` SHALL set `process.exitCode`, and no
command SHALL take an `exit` option. Where a command fails, it SHALL throw a
`CommandError` with the exit code it fails with. When it printed a plain error
line to stderr, the message SHALL be exactly that line; when it printed its
failure through the logger or as a report, or printed none, the message SHALL
be empty and the command SHALL keep printing as before. The command SHALL NOT
print the message or the next step itself.

#### Scenario: Caller carries on
- **WHEN** a caller awaits `showCommand('999')` in a project without change 999
- **THEN** it rejects with a `CommandError` whose message is `Show error: Spec "999" not found in specs or archive` and whose exit code is 1, nothing is printed, and the caller keeps running

#### Scenario: Several ids stop at the first failure
- **WHEN** `osq approve A B` runs and approving A fails
- **THEN** the command fails with A's error and B is not approved

#### Scenario: No command ends the process
- **WHEN** every file under `src/cli/` is read
- **THEN** none contains `process.exit(`

#### Scenario: No command sets the exit code
- **WHEN** every file under `src/cli/` other than `run.ts` is read
- **THEN** none assigns `process.exitCode`, and none declares an `exit` option

#### Scenario: Failing lint leaves the caller running
- **WHEN** a caller awaits `lintCommand` on a change with an error finding
- **THEN** the findings print as before, it rejects with a `CommandError` with an empty message and exit code 1, and `process.exitCode` is unchanged

#### Scenario: Land refusal
- **WHEN** a caller awaits `landCommand` for an id with no archived change
- **THEN** it rejects with a `CommandError` whose message is the refusal line `osq land` printed to stderr before, and nothing is printed

#### Scenario: Planner exit code
- **WHEN** the planner session `planCommand` launched exits 3
- **THEN** `planCommand` rejects with a `CommandError` with an empty message and exit code 3, and `osq plan` exits 3

### Requirement: Traceability opt-in check
`src/core/foundation/config-traceability.ts` SHALL export
`isCapabilityOptedIn(capabilities, capability)`, true when `capabilities` is
`'all'` or lists `capability`, and `hasOptedInCapability(capabilities)`, true
when `capabilities` is `'all'` or a non-empty list. The mutation pick, the
focused test collection, the watcher's mutation check, and the report's
mutation scores SHALL use them and define none of their own.

#### Scenario: Opt-in answers
- **WHEN** `isCapabilityOptedIn` is asked about `pricing`, and `hasOptedInCapability` is called, for each `capabilities` value
- **THEN** they return:

| capabilities | isCapabilityOptedIn pricing | hasOptedInCapability |
| --- | --- | --- |
| `'all'` | true | true |
| `['pricing', 'billing']` | true | true |
| `['billing']` | false | true |
| `[]` | false | false |

#### Scenario: One opt-in definition
- **WHEN** the sources of `src/core/trace/mutation-pick.ts`, `src/core/run/focused-tests.ts`, `src/watcher/mutation-check.ts`, and `src/core/report/report-mutation.ts` are read
- **THEN** none compares `capabilities` with `'all'` itself or defines `isOptedIn` or `hasOptedInCapability`, and each imports from `src/core/foundation/config-traceability.ts`

### Requirement: Land checks the osq build
Before it loads configuration or runs `landChange`, `osq land <id>` SHALL run
`findStaleBuild` for osq's own package root. When that returns the stale line,
it SHALL print only that line to stderr, exit one, and touch no file or git
ref. `osq land <id> --allow-stale` SHALL skip the check. After a land that
exits zero, it SHALL print `osq's own source changed; run the build and
restart the watcher` to stdout, after the land's lines, when a path in the
land's changed paths lies under `<package root>/src/`, with the package root
and the repository root resolved through real paths, unless the land ran the
after-land command and it passed, as version-control "Land runs the after-land
command" says. Otherwise it SHALL print
nothing new. `landCommand` SHALL take injectable `allowStale` and
`packageRoot`, the root defaulting to `osqPackageRoot()` from
`src/watcher/build.ts`.

#### Scenario: Stale land
- **WHEN** `osq land 001` runs with a package root whose `src/` is newer than its `dist/`
- **THEN** stderr is exactly the stale line and a newline, stdout is empty, the exit code is one, and the default branch has not moved

#### Scenario: Stale land allowed
- **WHEN** the same land runs with `allowStale`
- **THEN** it lands `001` and exits zero

#### Scenario: Land into osq itself
- **WHEN** the land commit adds `src/one.txt` and the package root is the repository root
- **THEN** the last stdout line is `osq's own source changed; run the build and restart the watcher`

#### Scenario: Linked package root
- **WHEN** the package root is a symbolic link to the repository root and the land commit adds `src/one.txt`
- **THEN** the last stdout line is `osq's own source changed; run the build and restart the watcher`

#### Scenario: Consumer project
- **WHEN** the package root is a separate directory with fresh `src/` and `dist/`, and the land commit adds `src/one.txt` in the project
- **THEN** stdout holds only the land's lines

#### Scenario: Allow stale flag
- **WHEN** `osq land --help` runs
- **THEN** it lists `--allow-stale`

#### Scenario: Land into osq itself with a passing after-land command
- **WHEN** `vcs.afterLand` is `node build.cjs`, the land commit adds `src/one.txt`, the package root is the repository root, and `node build.cjs` exits 0
- **THEN** stdout holds no `osq's own source changed` line, and its last line is `After-land command passed: node build.cjs`

### Requirement: Lint repository flag
`osq lint [ids...]` SHALL accept `--repository`, described as `list every
repository finding`, and pass it to `lintCommand` as `repository: true`.
Without it, `lintCommand` SHALL print the repository count line that
"Repository lint output" describes.

#### Scenario: Flag listed
- **WHEN** `osq lint --help` runs
- **THEN** it lists `--repository`

#### Scenario: Flag reaches the command
- **WHEN** `osq lint 001 --repository` runs through `createProgram` next to a living spec with one long requirement
- **THEN** it prints the repository header line and one line starting `repository: warning `

### Requirement: Marker output limits
`limits` SHALL carry `markerOutputLines`, default 40, the most output lines a
`.run/` marker keeps when the output has no `✖ failing tests:` section and
the most lines an event's output tail keeps, and `markerLineChars`, default
400, the most characters a marker or an event's output tail keeps of any one
output line. Both SHALL merge from `osq.config.ts` like the other limits.

#### Scenario: Default marker limits
- **WHEN** `DEFAULT_CONFIG.limits` is inspected
- **THEN** `markerOutputLines` is 40 and `markerLineChars` is 400

#### Scenario: Configured marker lines
- **WHEN** `osq.config.ts` sets `limits.markerOutputLines` to 5 and archive-time verification fails with 100 lines of output and no failing-tests section
- **THEN** `.run/regressed/change.md` holds the last 5 output lines and the `Full output:` line

### Requirement: Spec command
`osq spec [capability] [requirement]`, registered by `registerSpecCommand` in
`src/cli/spec.ts`, SHALL print what "Living requirement lookup" returns: one
capability name per line with no argument, one requirement name per line with a
capability, and the requirement's block and a newline with both. A failed
lookup SHALL throw a `CommandError` with the lookup's message, so `runCli`
prints it to stderr and exits 1.

#### Scenario: Command listed
- **WHEN** `createProgram()` is inspected
- **THEN** it has a `spec` command with optional `capability` and `requirement` arguments, described as `list living capabilities and their requirements, or print one requirement`

#### Scenario: Requirement printed
- **WHEN** `specCommand('alpha', 'First rule')` runs in a project whose `alpha` spec has that requirement
- **THEN** stdout receives the requirement's block followed by one newline

#### Scenario: Names printed one per line
- **WHEN** `specCommand('alpha')` runs in a project whose `alpha` spec holds "Second rule" and "First rule"
- **THEN** stdout receives `Second rule\nFirst rule\n`

#### Scenario: Unknown capability fails
- **WHEN** `specCommand('missing')` runs in a project whose only living capability is `alpha`
- **THEN** it rejects with a `CommandError` whose message is `No living capability "missing". Capabilities: alpha` and whose exit code is 1, and stdout receives nothing

### Requirement: Executor requirement reading
Executor step 1 in `EXECUTOR_STEPS` SHALL read exactly: `1. Read your task
file, its parent proposal.md, and the delta specs it names. From living
capability specs, read only the requirements the task or proposal names; osq
spec <capability> <requirement> prints one. Nothing else.`, with `proposal.md`
and `osq spec <capability> <requirement>` in backticks. The repository's
`AGENTS.md` and `.opencode/agent/osq-coder.md` SHALL carry the same block.

#### Scenario: Executor asks for named requirements
- **WHEN** `EXECUTOR_STEPS`, `MANAGED_AGENTS_MD_BODY`, and a prompt from `buildExecutorPrompt` are inspected
- **THEN** each holds the new step 1 and none holds `then only the delta specs and capability specs it names`

#### Scenario: Executor copies current
- **WHEN** `AGENTS.md` and `.opencode/agent/osq-coder.md` are inspected
- **THEN** each managed block holds the new executor step 1

### Requirement: Planner requirement reading
Step 1 of the managed planner block's `### Interactive planning` SHALL read exactly:

```
1. Read `AGENTS.md`, the requirements this change touches, and one recent
   archived change end to end. `osq spec <capability>` lists a living spec's
   requirements and `osq spec <capability> <requirement>` prints one; read
   those, not whole capability specs.
```

The repository's `PLANNER.md` and `templates/PLANNER.md` SHALL carry the same block.

#### Scenario: Planner asks for requirements
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it holds the new step 1 and doesn't hold `the capability specs this change touches`

#### Scenario: Planner copies current
- **WHEN** `PLANNER.md` and `templates/PLANNER.md` are inspected
- **THEN** each managed block holds the new planner step 1

### Requirement: Confinement configuration
`osq.config.ts` MAY set `confinement`, an object whose only key is `roles`.
`roles` MAY set `prepare`, `agent`, and `verify`, each an object whose only
key is `env`, a list of environment variable names. The resolved config SHALL
always hold `confinement.roles` with all three roles, and a role the config
leaves out SHALL default to `{ env: [] }`. Validation SHALL fail with:

- `confinement must be an object` when `confinement` is not an object
- `confinement.<key> is not supported` for any key other than `roles`
- `confinement.roles must be an object` when `roles` is not an object
- `confinement.roles.<key> is not a role; use prepare, agent, or verify` for
  any other role key
- `confinement.roles.<role>.<key> is not supported` for any key other than
  `env`
- `confinement.roles.<role>.env must be a list of environment variable names`
  when `env` is not an array of strings each matching
  `^[A-Za-z_][A-Za-z0-9_]*$`

The block lives in `src/core/foundation/config-confinement.ts`, which exports
the `ConfinementRole` type, `CONFINEMENT_ROLES`, `ConfinementConfig`,
`DEFAULT_CONFINEMENT_CONFIG`, and `validateConfinementConfig`.
`OsqUserConfig` SHALL accept a partial `confinement` block.

#### Scenario: Default
- **WHEN** a project's config sets no `confinement`
- **THEN** the resolved `confinement.roles` is `{ prepare: { env: [] }, agent: { env: [] }, verify: { env: [] } }`

#### Scenario: One role
- **WHEN** it sets `confinement: { roles: { verify: { env: ['DATABASE_URL'] } } }`
- **THEN** the resolved verify role's `env` is `['DATABASE_URL']`, and prepare's and agent's are empty

#### Scenario: Unknown role
- **WHEN** it sets `confinement: { roles: { planner: { env: [] } } }`
- **THEN** defining the config fails with `confinement.roles.planner is not a role; use prepare, agent, or verify`

#### Scenario: Flat key
- **WHEN** it sets `confinement: { verifyEnv: ['X'] }`
- **THEN** defining the config fails with `confinement.verifyEnv is not supported`

#### Scenario: Bad name
- **WHEN** it sets `confinement: { roles: { verify: { env: ['NOT A NAME'] } } }`
- **THEN** defining the config fails with `confinement.roles.verify.env must be a list of environment variable names`

### Requirement: Harness agent environment names
Every harness catalog entry SHALL declare `agentEnv`, the environment
variable names its harness reads for its model provider and its own
configuration:

- `agy`: `GEMINI_API_KEY`, `GOOGLE_API_KEY`, `GOOGLE_APPLICATION_CREDENTIALS`, `GOOGLE_CLOUD_PROJECT`
- `opencode`: `OPENCODE_CONFIG`, `OPENCODE_CONFIG_DIR`, `OPENCODE_API_KEY`, `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`, `GEMINI_API_KEY`, `GOOGLE_GENERATIVE_AI_API_KEY`, `GROQ_API_KEY`, `XAI_API_KEY`, `MISTRAL_API_KEY`
- `mock`: none
- `codex`: `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `CODEX_HOME`
- `pi`: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_OAUTH_TOKEN`, `OPENAI_API_KEY`, `AZURE_OPENAI_API_KEY`, `AZURE_OPENAI_BASE_URL`, `AZURE_OPENAI_RESOURCE_NAME`, `AZURE_OPENAI_API_VERSION`, `AZURE_OPENAI_DEPLOYMENT_NAME_MAP`, `DEEPSEEK_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY`, `CEREBRAS_API_KEY`, `XAI_API_KEY`, `FIREWORKS_API_KEY`, `TOGETHER_API_KEY`, `OPENROUTER_API_KEY`, `AI_GATEWAY_API_KEY`, `ZAI_API_KEY`, `MISTRAL_API_KEY`, `MINIMAX_API_KEY`, `MOONSHOT_API_KEY`, `OPENCODE_API_KEY`, `KIMI_API_KEY`, `PI_CODING_AGENT_DIR`
- `claude`: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`

A variable a harness needs beyond these, such as cloud credentials for a
hosted model, is listed by the project in `confinement.roles.agent.env`.

#### Scenario: Every entry declares names
- **WHEN** the catalog is read
- **THEN** every entry has an `agentEnv` array, `mock`'s is empty, and `claude`'s holds `ANTHROPIC_API_KEY`

### Requirement: Change numbers across trees
`src/core/foundation/change-number.ts` SHALL export `getNextSpecNumber`,
unchanged from `new.ts`, which still re-exports it, and
`knownChangeFolders(projectRoot, config)`. `knownChangeFolders` SHALL return
the folder name of every change `listChanges` returns, active, archived, and
rejected, and, with `vcs.enabled` and `GitVcs` selected, the name of every
branch `listBranches('osq/')` lists, without its `osq/` prefix and without a
trailing `-rejected-<n>`. `createNewSpec` SHALL take an optional `config`.
With it, the new change's number SHALL be one more than the highest numeric
prefix among the folders `getNextSpecNumber` scans and the folders
`knownChangeFolders` returns, zero-padded to three digits. Without it, the
number SHALL be what `getNextSpecNumber` returns. `osq new` SHALL load the
project's config and pass it, and `osq plan` SHALL pass the config it loaded,
for a queue item and for a named change alike.

#### Scenario: Running change keeps its number
- **WHEN** `vcs.enabled` is on, the checkout holds only archived `001-a` and `002-b`, and `003-c` runs in its worktree
- **THEN** `osq new next` creates `004-next`

#### Scenario: Stacked change keeps its number
- **WHEN** the checkout holds no `004-d` and the stacked approval directory holds `004-d`
- **THEN** the next change created is `005-<slug>`

#### Scenario: Rejected branch keeps its number
- **WHEN** no tree holds `006-f`, and branches `osq/006-f` and `osq/006-f-rejected-1` exist
- **THEN** the next change created is `007-<slug>`, and `knownChangeFolders` lists `006-f` for both branches

#### Scenario: Version control off
- **WHEN** `vcs.enabled` is off and the checkout holds active `001-a` and archived `002-b`
- **THEN** the next change created is `003-<slug>`, and no git command runs

### Requirement: Tests start no background git work
Every git process started during `pnpm test` SHALL run with
`maintenance.auto=false`, so no detached `git maintenance run --auto` is still
writing when a test removes its temp root. The preload `tests/git-test-env.ts`
adds the setting once, after any `GIT_CONFIG_*` entries already in
`process.env`. Both `node --test` invocations in the `test` script SHALL import
it. `tests/git-background-work.test.ts` SHALL enforce the rule.

#### Scenario: A test commits
- **WHEN** a test commits in its temp repository under the test run's environment
- **THEN** git's trace2 event log records no `git maintenance` child

#### Scenario: A commit outside the test environment
- **WHEN** the same commit runs with `maintenance.auto=true` and none of the preload's variables
- **THEN** git's trace2 event log records a `git maintenance run --auto` child

#### Scenario: Existing git configuration in the environment
- **WHEN** the environment already sets `GIT_CONFIG_COUNT=1` with one key and value
- **THEN** the preload keeps that entry, adds `maintenance.auto=false` as entry 1, and sets `GIT_CONFIG_COUNT=2`

#### Scenario: The preload runs twice
- **WHEN** the preload applies to an environment it already changed
- **THEN** the environment is unchanged

#### Scenario: A test script drops the preload
- **WHEN** a `node --test` invocation in the `test` script of `package.json` does not import `./tests/git-test-env.ts`
- **THEN** `tests/git-background-work.test.ts` fails, naming the invocation

### Requirement: Command error streams
`runCli` SHALL catch a `CommandError`, print a non-empty message to stderr,
then print `Next: <next>` to stdout when `next` is set, and set
`process.exitCode` to its `exitCode` without ending the process. Any error
that is neither a `CommandError` nor a `ConfigLoadError` SHALL propagate from
`runCli` as before. Every command SHALL print the same text on the same
streams, in the same order, and exit with the same code as before.

#### Scenario: Refusal on the command line
- **WHEN** `osq show 999` runs in a project without change 999
- **THEN** stderr holds exactly `Show error: Spec "999" not found in specs or archive`, stdout is empty, the exit code is 1, and `process.exit` is never called

### Requirement: No command records a verification
osq SHALL register no `check` and no `verified` command. A check osq can run
is a proposal's `check:` command, which the watcher runs at archive and
`osq land` runs in its sync. A step osq cannot run is an after-landing note,
and no command records that a human did it.

#### Scenario: Removed commands
- **WHEN** `createProgram` builds the CLI
- **THEN** it has no `check` and no `verified` command

### Requirement: No inert stand-ins
No `.ts` or `.tsx` file under `src/` or `tests/` SHALL consist only of
comments, blank lines, and `export {};`. A change that removes a module SHALL
delete its file. `tests/no-inert-modules.test.ts` SHALL enforce the rule and
name each file that breaks it.

#### Scenario: Stand-in left behind
- **WHEN** a file under `src/` holds only a comment and `export {};`
- **THEN** `tests/no-inert-modules.test.ts` fails naming that file

#### Scenario: Removed modules deleted
- **WHEN** the files 123 left as stand-ins are deleted
- **THEN** `tests/no-inert-modules.test.ts` passes

### Requirement: Planning a change that needs steering
`osq plan <id>` SHALL first look the change up with `findSteeringChange`,
which knows every tree and finds an archived change in a worktree that needs
steering. When the change's derived state has `steering`, as the
status-inspection requirement "Steering triggers" defines it, planning SHALL
reopen that change's own folder, wherever it is, and build the usual prompt
sections for it, then append a `## Steering` section. When an approved
change in an osq worktree has no `steering` but `humanSteering`, as the
status-inspection requirement "Dead task steering" defines it, returns
`dead` triggers, planning SHALL reopen it the same way, with those triggers
in its `## Steering` section. When an approved change outside the checkout,
in a worktree or a stacked approval, has neither, `osq plan <id>` SHALL fail
with
`<folder> is approved and needs no steering; osq plan <id> reopens an approved change only when it needs steering`
and write nothing. When no active change matches the name and an archived
change in any tree does, as `matchesFolder` matches it, `osq plan <id>`
SHALL write nothing, create no change folder, and fail with
`<folder> has <state>, so osq plan <id> has nothing to reopen. Start new work with an item in <queue> and osq plan --next, or with osq plan <name> --brief <file>.`
There `<state>` is `landed` when `readDependencyState` reads the folder as
`landed` and `archived` otherwise, and `<queue>` is the queue file's path
relative to the project root, such as `openspec/queue.md`. Any other change
in the checkout without `steering`, or one neither lookup finds, SHALL be
planned exactly as before.

The `## Steering` section SHALL hold, in order: the line
`osq halted this change and asks you to revise its plan.`, or
`A task of this change died, and a human asked to revise its plan.` when
every trigger is `dead`; for each trigger in `humanSteering` order, a
`### <describeTrigger>` heading, the line
`Evidence: <absolute path of the trigger's marker>`, and the marker's body
without its frontmatter inside a fenced block. Under a `requirement_changed`
trigger, for each requirement `changedRequirements` reports between the
requirements base and the default branch's tip, it SHALL add a
`#### <capability>: <requirement> on <default branch>` heading and that
requirement's full text on the default branch inside a fenced block, or the
line `Removed on <default branch>.` when the default branch lacks it. Then come
these three lines, with
the tree root, folder path, done task numbers comma-separated or `none`, and
id filled in:

- `The change runs in <tree root>; read its code there. Edit only <folder path>.`
- `Done tasks stay done: <tasks>. Add a task for new work instead of rewriting a done one.`

When a trigger is a default-branch trigger, a fourth line SHALL follow the
first: `Approval merges <default branch> into osq/<folder>, keeps each done task whose files did not conflict, and reopens the tasks that own a conflicted file and every task after them.` when any trigger is `conflict`, and otherwise `Approval merges
<default branch> into osq/<folder> without running verify; add a task that
makes the merged tree pass.` After a `conflict` trigger, the done-tasks line
SHALL read `Approval stops the change for planning when a conflicted file lies in the change folder or no task's scope holds it, so give each conflicted file an owning task. Revise any task the conflict shows is wrong.`
- ``Run `osq lint <id>` and fix every finding. A human runs `osq approve <id>`, and the run continues from the first task that is not done.``

The default handoff SHALL write `plan-prompt.md` into the change's own folder
and print its one line as before. `--print` SHALL print the same prompt.
`--session` SHALL start the planner with the change's tree root as its working
directory, and read planning usage from that directory.

#### Scenario: Plan a blocked change in its worktree
- **WHEN** task 2 of a change that runs in a worktree died with `blocked` and the stated need `Needs src/three.txt`, and a human runs `osq plan <id>` in the checkout
- **THEN** the worktree's change folder holds `plan-prompt.md` ending in the `## Steering` section with `### task 2 blocked (blocked)`, the dead marker's path, `Needs src/three.txt`, and `Done tasks stay done: 1.`, the checkout holds no copy of the change, and no new change folder was created

#### Scenario: Plan a dead task in its worktree
- **WHEN** task 1 of a change that runs in a worktree is done, task 2 died with `reason: timeout` and the body `Agent timed out`, without `stuck`, and a human runs `osq plan <id>` in the checkout
- **THEN** the worktree's change folder holds `plan-prompt.md` ending in the `## Steering` section with `A task of this change died, and a human asked to revise its plan.`, `### task 2 dead (timeout)`, the dead marker's path, `Agent timed out`, and `Done tasks stay done: 1.`, the checkout holds no copy of the change, and no new change folder was created

#### Scenario: Session in the worktree
- **WHEN** `osq plan <id> --session` runs for a change in a worktree that needs steering, with a fake interactive adapter
- **THEN** the adapter is started with the worktree root as `cwd` and a prompt that holds the `## Steering` section

#### Scenario: Approved change needs no steering
- **WHEN** a change runs in a worktree with a pending task and no trigger, and a human runs `osq plan <id>`
- **THEN** the command fails with `needs no steering` and no file changes in the worktree or the checkout

#### Scenario: Plan an archived change after a land conflict
- **WHEN** `osq land <id>` recorded a `sync_conflict` stop on `src/one.txt` for an archived change, and a human runs `osq plan <id>` in the checkout
- **THEN** the worktree's archive folder holds `plan-prompt.md` ending in the `## Steering` section with `### change conflict (sync_conflict)`, `src/one.txt`, `Approval merges main into osq/<folder>, keeps each done task whose files did not conflict, and reopens the tasks that own a conflicted file and every task after them.`, and `Approval stops the change for planning when a conflicted file lies in the change folder`, and no new change folder was created

#### Scenario: Changed requirement text in the prompt
- **WHEN** an active change in a worktree halted with `requirement_changed` on `orders: Order totals`, which the default branch rewrote to hold `rounded to cents`
- **THEN** its `## Steering` section holds `#### orders: Order totals on main` and a fenced block holding `rounded to cents`

#### Scenario: Plan a finished change
- **WHEN** a human runs `osq plan 1` in the checkout, with the row's state for change `001-order-flow` and no active change folder
- **THEN** the command fails with the row's message, the changes directory holds the same folders as before, and no file changes in the checkout:

| State | Message |
|---|---|
| landed: the default branch holds `openspec/changes/archive/001-order-flow`, and its worktree is gone | `001-order-flow has landed, so osq plan 1 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |
| archived in the checkout with `vcs.enabled` off | `001-order-flow has archived, so osq plan 1 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |

### Requirement: History lookup in managed blocks
The managed `PLANNER.md` block SHALL tell planners to look up osq's own
history with `osq query "<select>"`, that `osq query` alone lists its tables,
to add `LIMIT`, and not to open event files for it. The executor protocol's
"Where things live" section SHALL say the same for archived changes.

#### Scenario: Fresh init
- **WHEN** `osq init` writes the managed blocks into a new project
- **THEN** `PLANNER.md` and the executor protocol in `AGENTS.md` each name `osq query` and `LIMIT`

### Requirement: Provider outage gate keys
Public configuration SHALL contain `gates.providerStallSeconds`, defaulting to
300, `gates.providerRetries`, defaulting to 3, and
`gates.providerRetryDelaySeconds`, defaulting to 300. Each SHALL be a
non-negative integer, a partial gates block SHALL keep each missing key's
default, and any other value SHALL be rejected with an error naming the key.

#### Scenario: Defaults
- **WHEN** configuration declares no `gates` block, or one without these keys
- **THEN** `gates.providerStallSeconds` is 300, `gates.providerRetries` is 3, and `gates.providerRetryDelaySeconds` is 300

#### Scenario: Invalid value
- **WHEN** `gates.providerRetries` is negative, fractional, or not a number
- **THEN** loading the configuration fails with `gates.providerRetries must be a non-negative integer`

### Requirement: Harness containment report
Every harness catalog entry SHALL declare `containment`, a function from
configuration to `{ ok, warning?, message }` that says what confines that
harness's agent. When the `config` check passes, doctor SHALL add one
`harness-containment` check for the selected harness from its catalog entry,
right after `harness` and any checks its `diagnose` hook adds, whether or not
the harness probe passed, and without naming any harness. The messages SHALL
be:

- `agy` with `agy.dangerouslySkipPermissions: true`: a passing warning,
  `agy.dangerouslySkipPermissions is true: agy approves every tool call, so nothing stops git, network tools, or sudo`.
- `agy` otherwise: a failure,
  `agy asks before every tool call and a headless task cannot answer; set agy.dangerouslySkipPermissions: true to accept that, or choose another harness`.
- `claude`: passing, as "Claude diagnostics" describes.
- `codex`: passing,
  `workspace-write sandbox: writes confined to the project, .git read-only, no network`.
- `opencode` with `opencode.agent` set to `osq-coder`: passing,
  `osq-coder agent denies git, curl, wget, ssh, scp, sudo, and web tools; shell unconfined with open network`.
- `opencode` with any other agent: a passing warning,
  `opencode.agent is <agent>, not osq-coder: that agent's own permissions apply, not osq's denials`.
- `pi`: passing,
  `nothing confines the agent: no permission prompts, no sandbox, open network`.
- `mock`: passing, `no agent process`.

#### Scenario: Codex containment
- **WHEN** doctor runs with harness `codex`
- **THEN** the check after `harness` is a passing `harness-containment` check naming the workspace-write sandbox

#### Scenario: agy without the bypass
- **WHEN** doctor runs with harness `agy` and `agy.dangerouslySkipPermissions` unset
- **THEN** the `harness-containment` check fails naming `agy.dangerouslySkipPermissions`, and doctor exits 1

#### Scenario: agy with the bypass
- **WHEN** doctor runs with harness `agy` and `agy.dangerouslySkipPermissions: true`
- **THEN** the `harness-containment` check passes with a warning saying agy approves every tool call

#### Scenario: opencode with another agent
- **WHEN** doctor runs with harness `opencode` and `opencode.agent: 'build'`
- **THEN** the `harness-containment` check passes with a warning naming `build`

#### Scenario: Containment follows diagnoses
- **WHEN** doctor runs with harness `pi` and `pi.provider` set
- **THEN** the checks run `config`, `harness`, `harness-version`, `harness-auth`, `harness-containment`, then `managed-blocks`

### Requirement: Scaffolded harness default
`osq init` SHALL write `harness: process.env.OSQ_HARNESS || 'pi'` in
`osq.config.ts`, and the environment example it scaffolds SHALL start with
`OSQ_HARNESS=pi` and equal `templates/.env.example` byte for byte.

#### Scenario: Pi is the scaffolded default
- **WHEN** `osq init` runs in an empty directory
- **THEN** `osq.config.ts` contains `harness: process.env.OSQ_HARNESS || 'pi'` and the first line of the scaffolded environment example is `OSQ_HARNESS=pi`

#### Scenario: Scaffold copies match
- **WHEN** `osq init` runs in an empty directory
- **THEN** its scaffolded environment example equals `templates/.env.example`

### Requirement: Command inputs
`src/cli/command-inputs.ts` SHALL export `Writer`, a function that receives
exactly the text a command prints, newlines included; `CommandInputs`, with
optional `cwd`, `config`, `stdout` and `stderr`; `processStdout` and
`processStderr`, the writers to the process streams; `resolveInputs`, which
fills `cwd` with `process.cwd()` and each missing writer with its process
writer, and gives `config()`, the passed config or `loadConfig(cwd)`; and
`commandLogger`, the `osq` logger at a level, writing to the process stderr
when no `stderr` is passed and to the passed `stderr` otherwise. Every
exported command function under `src/cli/` SHALL accept `CommandInputs` in
its options, with those names and meaning.

#### Scenario: Captured in-process
- **WHEN** a caller awaits `statusCommand({ cwd, config, stdout, stderr })`
- **THEN** `stdout` receives the text `osq status` prints in `cwd`, ending in a newline, and nothing reaches the process streams

#### Scenario: Same bytes by default
- **WHEN** `osq status`, `osq report` or `osq doctor` runs through `runCli`
- **THEN** stdout, stderr and the exit code are the same as when the command is called directly with writers that append to strings

### Requirement: Commands print through their inputs
A command SHALL print only through its `stdout` and `stderr`, or through a
logger from `commandLogger`, and SHALL pass its writers to every helper and
core seam that prints for it. When a caller passes none of the inputs, the
command SHALL print the same bytes, on the same streams, in the same order,
and exit with the same code as before. No file under `src/cli/` other than
`command-inputs.ts` SHALL call `console.*`, `process.stdout.write` or
`process.stderr.write`; `runCli` prints through `processStdout` and
`processStderr`.

#### Scenario: Logger output captured
- **WHEN** a caller awaits `lintCommand([id], { cwd, config, stderr })` on a change with an error finding
- **THEN** `stderr` receives the finding lines, and the command rejects with a `CommandError` with an empty message

#### Scenario: No direct output
- **WHEN** every file under `src/cli/` other than `command-inputs.ts` is read
- **THEN** none contains `console.`, `process.stdout.write` or `process.stderr.write`

### Requirement: Inbox card actions run in-process
`inboxDispatchCommand` SHALL take `isTerminal`, `input`, and `launch`
options, defaulting to both stdio streams being TTYs, the terminal input, and
`createActionLauncher` from `src/cli/inbox-actions.ts` built with the
command's `cwd`, loaded config, `stdout`, and `stderr`. When `isTerminal()`
is true and neither `json` nor `follow` is set, it SHALL run
`runCardSession` with the inbox sound built by `createInboxSound`.

`createTerminalInput(stream)` SHALL read one key at a time with raw mode on
while a key is awaited and off otherwise, and `line(question)` SHALL write
the question and read one line with raw mode off. A stream without
`setRawMode` SHALL still work. Each read SHALL resume the stream when it
starts, and when it ends remove its listeners and pause the stream, so
between reads the stream is paused, out of raw mode, and has no listener
of its own.

`createActionLauncher(inputs, actions?)` SHALL return a `Launcher` that runs
a card key's command in the same process, never through a child process,
calling the command function with `inputs` (`cwd`, `config`, `stdout`,
`stderr`):

- `approve <id>`: `approveCommand([id], inputs)`.
- `plan <id>`: `planCommand(id, inputs)`.
- `retry <id> <target>`: `retryCommand(id, target, inputs)`.
- `reject <id> --reason <text>`: `rejectCommand(id, { ...inputs, reason: text })`.
- `show <id>`: `showCommand(id, inputs)`.

It SHALL resolve 0 when the command resolves. When the command throws a
`CommandError`, it SHALL write the message and `\n` to `stderr` when the
message is not empty, then `Next: <next>\n` to `stdout` when `next` is set,
and resolve with the error's `exitCode`. Any other thrown value SHALL write
`Error: <message>\n` to `stderr` and resolve 1. Arguments that match no
entry, by verb or by count, SHALL write
`osq inbox: no action for <arguments joined by spaces>\n` to `stderr` and
resolve 1 without calling a command. The launcher SHALL never set
`process.exitCode`, end the process, or reject. `actions` SHALL default to
the table above; a test may pass its own table of the same shape.

#### Scenario: Terminal runs the session
- **WHEN** `inboxDispatchCommand` runs with `isTerminal` true, scripted keys `q`, and a project with one approval item
- **THEN** the approval card with its `Keys:` block prints and the command resolves without launching

#### Scenario: No terminal prints
- **WHEN** `inboxDispatchCommand` runs with `isTerminal` false
- **THEN** it prints what `osq inbox` printed before

#### Scenario: Raw mode around a key
- **WHEN** `createTerminalInput` reads a key from a fake stream with `setRawMode`
- **THEN** raw mode is turned on before the read and off after it

#### Scenario: Show in the same process
- **WHEN** `inboxDispatchCommand` runs with `isTerminal` true, the default launcher, scripted keys `s` then `q`, and a project with one approval item for change 001
- **THEN** stdout holds `── osq show 001 ──`, then `osq show`'s `Spec: 001-` line, then `── exit 0 ──`

#### Scenario: Failed approve carries on
- **WHEN** the same session gets keys `a` then `q`, and approving change 001 fails
- **THEN** stderr starts with `Error approving 001:`, stdout holds a `Next: ` line before `── exit 1 ──` and then the approval card again, and `process.exitCode` is what it was before

#### Scenario: Each verb reaches its command
- **WHEN** the default launcher runs `retry 999 1`, `reject 999 --reason r`, and `show 999` in a project with no change 999, and `plan 001` for a change with a brief
- **THEN** stderr starts with `Error retrying 999 1:`, `Error rejecting 999:`, and `Show error:` and each resolves 1, and `plan 001` prints the prompt handoff line and resolves 0

#### Scenario: Failures without a command error
- **WHEN** a launcher built with a test table runs an action that throws `new Error('boom')`, one that throws a `CommandError` with an empty message and exit code 3, and the arguments `land 001`
- **THEN** they resolve 1 with `Error: boom\n` on stderr, 3 with nothing on stderr, and 1 with `osq inbox: no action for land 001\n` on stderr without calling any action

#### Scenario: Terminal between reads
- **WHEN** `inboxDispatchCommand` runs with `createTerminalInput` over a fake stream holding `sq` and a recording launcher
- **THEN** while the launcher runs, the stream is paused, has no `data` listener, and the last raw mode set was off

### Requirement: Grouped root help
`osq --help` SHALL print, after the description, the line `Run osq with no
command first: it shows what needs you.`, then the options, then the commands
in four groups in this order, each headed `<title> commands:`:

- Everyday: `inbox`, `plan`, `approve`, `land`, `retry`, `reject`, `manual`
- Setup and running: `init`, `setup`, `watch`, `server`, `mcp`
- Inspection: `status`, `show`, `report`, `digest`, `query`, `label`, `spec`, `graph`, `serve`, `doctor`, then each slice command of the group
- Plumbing: `new`, `lint`, `queue`, `sync`, `message`, `migrate`, `capability`

Each row SHALL keep commander's term and description.

#### Scenario: Root help groups
- **WHEN** a user runs `osq --help`
- **THEN** the output holds the bare-`osq` line, then `Everyday commands:` listing `inbox`, `plan`, `approve`, `land`, `retry`, `reject` and `manual` in that order, then the other three groups in order, and no `Commands:` or `Other commands:` heading

### Requirement: Help groups cover every command
`COMMAND_GROUPS` in `src/cli/help-groups.ts` SHALL hold the groups of the
commands `createProgram` registers itself, and `commandGroups(slices)` there
SHALL return them with each slice command added: a command `COMMAND_GROUPS`
already names keeps its place and SHALL declare that group, and any other is
appended to its declared group, in registry order.
`configureGroupedHelp(program, groups)` there SHALL install the root help in
`createProgram`, with `commandGroups` of its slices. Every registered command
SHALL appear exactly once in the root help. A registered command no group
names SHALL print under `Other commands:`, and `commandGroups(SLICES)` SHALL
name every registered command, so that heading never prints; a new built-in
command SHALL be added to `COMMAND_GROUPS`, and a slice command names its
group. A subcommand's `--help` SHALL print commander's default help,
unchanged.

#### Scenario: Every command once
- **WHEN** the root help is printed for the program `createProgram` builds
- **THEN** each of its registered commands starts exactly one row, and `commandGroups(SLICES)` names exactly the registered commands

#### Scenario: Subcommand help unchanged
- **WHEN** a user runs `osq land --help`
- **THEN** the output is commander's default help for `land`, with no group heading and no bare-`osq` line

### Requirement: Dashboard command and configuration
The CLI SHALL provide `osq serve [--port <n>] [--open]`. It SHALL bind a Node
`http` server only to `127.0.0.1`, print the actual listening URL, optionally
launch that URL in the platform default browser after listening, and close its
HTTP and filesystem-watch resources on SIGINT or SIGTERM. It SHALL never start
the execution watcher. It SHALL write a project, cursor, change, or marker
file only by running an action a request to `/api/actions/<id>` asked for,
through `createWebActionRunner`.

Public configuration SHALL contain
`serve: { port: number, eventDebounceMs: number }`, defaulting to port `4173`
and a 100 millisecond debounce interval. Both values SHALL be validated, with
the debounce required to be finite and non-negative. `--port` SHALL take precedence
over configuration and accept only integer ports from 0 through 65535; zero
SHALL request an operating-system-assigned port. Browser launch SHALL use
platform facilities without a new runtime dependency. Startup failure,
including `EADDRINUSE`, SHALL report an actionable error and exit nonzero
without launching a browser or retaining a watcher.

#### Scenario: Configured loopback server
- **WHEN** a user runs `osq serve` without a CLI port
- **THEN** the server listens on `127.0.0.1` at `serve.port` and prints its exact URL after listening

#### Scenario: CLI port precedence
- **WHEN** `--port 0` or another valid port is supplied
- **THEN** it overrides configuration and the command reports the actual bound loopback port

#### Scenario: Invalid or unavailable port
- **WHEN** a port is outside the valid integer range or cannot be bound
- **THEN** the command exits nonzero without opening a browser or leaving server resources running

#### Scenario: Open in default browser
- **WHEN** `--open` is supplied and the server begins listening
- **THEN** the command launches the printed loopback URL once through the current platform's default-browser command

### Requirement: Dashboard actions run in-process
`serveCommand` SHALL pass `startWebServer` a `runAction` built by
`createWebActionRunner({ cwd, config }, commands?)` from
`src/cli/serve-actions.ts`, with the command's `cwd` and loaded config. The
runner SHALL call, in the same process and never through a child process, the
command function for the request's verb, with `cwd`, `config`, and a
`stdout` and `stderr` writer that each collect that request's text:

- `approve`: `approveCommand([change], inputs)`.
- `land`: `landCommand(change, inputs)`.
- `reject`: `rejectCommand(change, { ...inputs, reason })`.
- `retry`: `retryCommand(change, target, inputs)`.

It SHALL resolve a `WebActionResult` with exit code 0 and `error` null when
the command resolves. When the command throws a `CommandError`, the result
SHALL carry its `exitCode` and `error` with its message and its `next` or
null. Any other thrown value SHALL give exit code 1 and `error` with message
`Error: <message>` and next null. The result SHALL always carry the collected
stdout and stderr. The runner SHALL never reject, set `process.exitCode`,
end the process, or write to a process stream. `commands` SHALL default to
the table above; a test may pass its own table of the same shape.

An action run this way SHALL write exactly the files and events the same
CLI command writes, so `osq show` and `osq report` read a browser action as
they read the command.

#### Scenario: Each verb reaches its command
- **WHEN** a runner built with a recording table runs `approve`, `land`, `reject` with reason `r`, and `retry` with target `2` for change `001`
- **THEN** each table entry is called once with change `001`, its reason or target, and the runner's `cwd` and config

#### Scenario: Failure carries the error and next step
- **WHEN** a command throws a `CommandError` with message `Error approving 001:`, exit code 1, and next `osq lint 001`, and another throws `new Error('boom')`
- **THEN** the results are exit code 1 with that message and next, and exit code 1 with `Error: boom` and next null

#### Scenario: Browser approve records like the CLI
- **WHEN** one ready change is approved through `osq serve`'s `POST /api/actions/<id>` and a twin project's change through `approveCommand`
- **THEN** both changes have `.run/approved` and the same sequence of event types

### Requirement: Validator configuration
`osq.config.ts` MAY hold a `validator` block with `enabled`, `harness`,
`model`, and `timeoutSeconds`. `validateValidatorConfig` in
`src/core/foundation/config-validator.ts` SHALL resolve it. `enabled` is a
boolean that defaults to true. `timeoutSeconds` is a positive number that
defaults to `DEFAULT_VALIDATOR_TIMEOUT_SECONDS`, 900. `harness` and `model`
are trimmed strings. While enabled, `harness` SHALL be a name in the harness
catalog and `model` SHALL be non-empty. The model SHALL never fall back to the
executor's model or to `OSQ_MODEL`. While disabled, a missing `harness` or
`model` resolves to an empty string, and a given one is checked as when
enabled. The resolved config SHALL leave `validator` out when the block is
unset. `defineConfig` SHALL throw `validator must be an object`,
`validator.<key> is not supported`, `validator.enabled must be a boolean`,
`validator.harness must be one of: <catalog names joined by ", ">`,
`validator.model must be a non-empty string`, or
`validator.timeoutSeconds must be a positive number` for any other value.

`validatorRunConfig(config, validator)` SHALL return the config the
validator's adapter runs with: `harness` set to the validator's harness and,
when that harness's catalog entry has a `configKey`, that section's `model`
set to the validator's model. Every other field SHALL be unchanged.

#### Scenario: Validator unset
- **WHEN** `defineConfig` gets no `validator` block
- **THEN** the resolved config has no `validator` key

#### Scenario: Validator defaults
- **WHEN** `defineConfig` gets `validator: { harness: 'claude', model: 'claude-opus-5-5' }`
- **THEN** the resolved `validator` is `{ enabled: true, harness: 'claude', model: 'claude-opus-5-5', timeoutSeconds: 900 }`

#### Scenario: Model never borrowed
- **WHEN** `defineConfig` gets `harness: 'claude'`, `claude: { model: 'claude-sonnet-5-5' }`, and `validator: { harness: 'claude' }`
- **THEN** it throws `validator.model must be a non-empty string`

#### Scenario: Validator off
- **WHEN** `defineConfig` gets `validator: { enabled: false }`
- **THEN** the resolved `validator` is `{ enabled: false, harness: '', model: '', timeoutSeconds: 900 }`

#### Scenario: Unknown validator harness
- **WHEN** `defineConfig` gets `validator: { harness: 'nope', model: 'm' }`
- **THEN** it throws `validator.harness must be one of: ` followed by the catalog names

#### Scenario: Run config
- **WHEN** `validatorRunConfig` gets a config with harness `pi` and `pi.model` `deepseek-flash`, and the validator `claude` with model `claude-opus-5-5`
- **THEN** the result has harness `claude` and `claude.model` `claude-opus-5-5`, and its `pi.model` is still `deepseek-flash`

### Requirement: Validator model doctor check
When the resolved config's `validator` is enabled, `osq doctor` SHALL add a
`validator-model` check after every other check. It passes with the message
`validator <harness>/<model>, executor <harness>/<model>`, where the
executor's harness and model are those `resolveExecutorIdentity` returns.
When the validator's harness and model both equal the executor's, the check
SHALL be a warning with the message
`validator uses the executor's harness and model (<harness>/<model>); its findings share the executor's blind spots`.
A missing or disabled validator SHALL add no check.

#### Scenario: Same model warns
- **WHEN** the config's harness is `claude` with `claude.model` `claude-opus-5-5` and the validator is `claude` with `claude-opus-5-5`
- **THEN** `osq doctor` prints `[warn] validator-model: validator uses the executor's harness and model (claude/claude-opus-5-5); its findings share the executor's blind spots` and its exit code is unchanged

#### Scenario: Different model passes
- **WHEN** the config's harness is `pi` with `pi.model` `deepseek-flash` and the validator is `claude` with `claude-opus-5-5`
- **THEN** the `validator-model` check passes with `validator claude/claude-opus-5-5, executor pi/deepseek-flash`

#### Scenario: No validator, no check
- **WHEN** the config has no `validator` block, or one with `enabled: false`
- **THEN** the doctor report has no `validator-model` check

### Requirement: Validator scaffold
`osq init` SHALL write the `validator` block in `osq.config.ts` commented
out, right after `maxConcurrency: 1,`, as these four lines:

```
  // A validator judges each change against its delta specs at archive and
  // records what it finds without stopping the change. Pick a model other
  // than the executor's.
  // validator: { harness: 'claude', model: '<a-different-model>' },
```

#### Scenario: Scaffolded validator is a comment
- **WHEN** `osq init` runs in an empty directory and `loadConfig` reads the result
- **THEN** `osq.config.ts` holds `  // validator: { harness: 'claude', model: '<a-different-model>' },` and the loaded config has no `validator` key

### Requirement: Decisions scaffold
`osq init` SHALL write `<paths.decisions>/README.md` from
`templates/decisions/README.md` when that file is missing. It SHALL write
`<paths.decisions>/000-how-this-project-is-built.md` from
`templates/decisions/000-how-this-project-is-built.md` only when the decisions
folder is missing or holds no markdown file other than
`<paths.decisions>/README.md`. An existing file SHALL never be overwritten,
`--refresh-schema` included, and SHALL be reported as existing like the other
scaffolded files.

The starter SHALL have frontmatter `status: proposed` and `applies_to: all` and
no `rule`, the heading `# 000. How this project is built`, and one `## `
section per question, in this order: `Layering` (which layers exist, what
each may import, and where logic lives), `State` (where state lives and who
writes it), `Errors` (how errors are raised, reported, and recovered), `Tests`
(what a test looks like and what it may touch), and `Naming` (how files,
modules, and functions are named). A closing section SHALL say to turn each
answer that is a rule into an accepted ADR with `applies_to: all`, a
one-sentence `rule`, and `checks` naming a test wherever the rule can be
tested. The starter SHALL prescribe no answer.

#### Scenario: Fresh project
- **WHEN** `osq init` runs in an empty directory
- **THEN** `decisions/README.md` and `decisions/000-how-this-project-is-built.md` exist, both are in `createdFiles`, and `readDecisions` reads ADR `000` with status `proposed`

#### Scenario: Re-run keeps edits
- **WHEN** the starter has been edited and `osq init --refresh-schema` runs again
- **THEN** the starter keeps its edited bytes and is reported as existing

#### Scenario: Project with ADRs
- **WHEN** `osq init` runs in a project whose decisions folder holds `001-x.md` and no `decisions/README.md`
- **THEN** it writes `decisions/README.md` and no starter

### Requirement: Planner architecture-first guidance
The managed `PLANNER.md` block SHALL say, under `### Either way`, that a
project with no accepted ADR that applies to all writes its architecture and
style ADRs first, each with a one-sentence rule and a checks test where the
rule can be tested.

#### Scenario: Planner block names the order
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it holds `writes its architecture` and `and style ADRs first`

### Requirement: Commit catch-up gate key
Public configuration SHALL contain `gates.commitRetries`, defaulting to 2: the
catch-ups the watcher tries after a `commit_failed` halt before a human must
run `osq retry <id> change`. It SHALL be a non-negative integer, `0` turns the
catch-up after a halt off, a partial gates block SHALL keep its default, and
any other value SHALL be rejected with `gates.commitRetries must be a
non-negative integer`. A config whose `gates` object lacks the key, such as
one built in a test, SHALL behave as the default.

#### Scenario: Default
- **WHEN** configuration declares no `gates` block, or one without `commitRetries`
- **THEN** `gates.commitRetries` is 2

#### Scenario: Invalid value
- **WHEN** `gates.commitRetries` is negative, fractional, or not a number
- **THEN** loading the configuration fails with `gates.commitRetries must be a non-negative integer`

### Requirement: osq traces its own traceability capability
osq's own `osq.config.ts` SHALL set `traceability` to
`capabilities: ['traceability']`, `mode: 'warn'`, `focusedTests:
'node --import tsx --import ./tests/git-test-env.ts --test --test-reporter=tap {files}'`,
and `mutation: { command: 'npx stryker run', budgetSeconds: 300 }`. ADR 011
governs the trial. `tsconfig.json` SHALL map `@matteeh/osq/testing` to
`./src/testing/index.ts` under `compilerOptions.paths`, so a test imports the
helper by its package name with no build. AGENTS.md and PLANNER.md SHALL
carry the traceability blocks `osq init` writes for this config.

#### Scenario: Own traceability config
- **WHEN** `loadConfig` reads osq's own repository
- **THEN** its `traceability` is `traceability` in `warn` mode, with the tsx focused command and `npx stryker run` under a 300-second budget

#### Scenario: Helper by package name
- **WHEN** a test under `tests/` imports `scenario` from `@matteeh/osq/testing` and from `../src/testing/index.js`
- **THEN** both are the same function

#### Scenario: Report lists the capability
- **WHEN** `collectTraceabilityGaps` runs on osq's own repository with its own config
- **THEN** it returns one entry, for `traceability`

### Requirement: osq's own mutation setup
osq's repository SHALL hold `@stryker-mutator/core` 10.0.0 as an exact dev
dependency and a root `stryker.config.mjs`. Its `mutate` SHALL be
`OSQ_MUTATE` parsed as JSON, its command runner SHALL run
`node --import tsx --import ./tests/git-test-env.ts --test` with each
`OSQ_MUTATION_TESTS` entry single-quoted, and its JSON report SHALL go to
`OSQ_MUTATION_REPORT`. Its `tempDirName` SHALL be `stryker` in the folder of
`OSQ_MUTATION_REPORT`, or `osq-stryker` in the OS temp folder without it, so
a sandbox is never inside the tree the import graph reads.

#### Scenario: Mutation sandbox beside the report
- **WHEN** `stryker.config.mjs` loads with `OSQ_MUTATE` `["src/a.ts:1-3"]`, `OSQ_MUTATION_TESTS` `["tests/a.test.ts"]`, and `OSQ_MUTATION_REPORT` `/tmp/x/mutation.json`
- **THEN** `mutate` is `["src/a.ts:1-3"]`, the command ends with `--test 'tests/a.test.ts'`, `jsonReporter.fileName` is `/tmp/x/mutation.json`, and `tempDirName` is `/tmp/x/stryker`

### Requirement: Watch service configuration
`defineConfig` SHALL validate an optional `watch` block over these defaults
and put the result on `OsqConfig.watch`:

- `restartDelaySeconds`: 5. The first delay before restarting a crashed watcher.
- `restartMaxDelaySeconds`: 300. The longest restart delay, and the run time after which the delay starts over.
- `buildSettleSeconds`: 10. How old the newest `dist/` file must be before a service worker restarts on it.
- `stopWaitSeconds`: 15. How long `osq watch --stop` waits for the service to exit.
- `logMaxBytes`: 10485760. The size at which `watch.log` is rotated.

Each value SHALL be a finite number greater than zero. A partial block SHALL
keep each missing value's default. Any other value SHALL throw an error that
names the key, such as `watch.restartDelaySeconds must be a finite number
greater than zero`. `src/index.ts` SHALL export the `WatchConfig` type.

#### Scenario: Defaults
- **WHEN** `defineConfig({})` runs
- **THEN** `watch` is `{ restartDelaySeconds: 5, restartMaxDelaySeconds: 300, buildSettleSeconds: 10, stopWaitSeconds: 15, logMaxBytes: 10485760 }`

#### Scenario: Partial block
- **WHEN** `defineConfig({ watch: { buildSettleSeconds: 3 } })` runs
- **THEN** `watch.buildSettleSeconds` is 3 and the other four values are the defaults

#### Scenario: Invalid value
- **WHEN** `watch.restartDelaySeconds` is 0, -1, `Infinity`, or `'5'`
- **THEN** `defineConfig` throws an error naming `watch.restartDelaySeconds`

### Requirement: Background watch commands
`osq watch --background` SHALL start the watch service for the project and
return: it spawns the same Node executable with its `execArgv`, the `osq`
entry it runs from, and `watch` with `--verbose` or `--quiet` when given, as a
detached process with `OSQ_WATCH_ROLE=supervisor`, its stdout and stderr
appended to `watch.log`, writes `service.json`, and prints `osq watch is
running in the background (pid <pid>). Log: <log path>`. `osq watch
--background` with `--once`, `--dev` or `--allow-stale` SHALL fail with
`--background cannot be combined with --once, --dev or --allow-stale`.

`osq watch` with `OSQ_WATCH_ROLE=supervisor` SHALL run
`runServiceSupervisor`, and with `OSQ_WATCH_ROLE=worker` SHALL start the
watcher with `createServiceBuildCheck` as its `buildCheck` and write its
`watcher.json` with mode `background`. A continuous `osq watch` without a
role SHALL write `watcher.json` with mode `terminal`. Each SHALL remove its
own `watcher.json` when it exits. `osq watch --once` SHALL write no record.

`osq watch`, with or without `--background` or `--once`, SHALL fail before it
starts anything when `readWatchState` returns a live record:

| Live record | Message |
|---|---|
| `service.json` | `osq watch is already running in the background (pid <pid>). Log: <log path>. Stop it with osq watch --stop` |
| `watcher.json` only | `osq watch is already running in a terminal (pid <pid>)` |

A supervisor and its own worker are exempt from this check.

`osq watch --stop` SHALL send SIGTERM to the live supervisor and wait up to
`watch.stopWaitSeconds` for it to exit. It SHALL print `osq watch stopped
(pid <pid>)` when it exited, `osq watch is stopping after its running task
(pid <pid>)` when it did not, and `osq watch is not running in the
background` when `service.json` has no live record, exiting 0 in each case.
`--stop` with any other `watch` option SHALL fail with `--stop takes no other
option`.

#### Scenario: Start
- **WHEN** `osq watch --background` runs in a project with no live record
- **THEN** it prints `osq watch is running in the background (pid <pid>). Log: <log path>`, returns while the supervisor keeps running, and `service.json` names that pid

#### Scenario: Already running
- **WHEN** `osq watch --background` or `osq watch` runs while `service.json` names a live pid
- **THEN** it fails with the background message from the table and spawns nothing

#### Scenario: Terminal watcher running
- **WHEN** `osq watch --background` runs while only `watcher.json` names a live pid
- **THEN** it fails with `osq watch is already running in a terminal (pid <pid>)`

#### Scenario: Stop
- **WHEN** `osq watch --stop` runs while the service runs and its worker is idle
- **THEN** it prints `osq watch stopped (pid <pid>)`, and neither `service.json` nor `watcher.json` names a live pid

#### Scenario: Stop waits for the running task
- **WHEN** the supervisor is still alive after `watch.stopWaitSeconds`
- **THEN** `osq watch --stop` prints `osq watch is stopping after its running task (pid <pid>)` and exits 0

#### Scenario: Nothing to stop
- **WHEN** `osq watch --stop` runs with no live `service.json`
- **THEN** it prints `osq watch is not running in the background` and exits 0

#### Scenario: Refused combination
- **WHEN** `osq watch --background --dev` runs
- **THEN** it fails with `--background cannot be combined with --once, --dev or --allow-stale` and spawns nothing

### Requirement: Format command configuration
Configuration SHALL accept `gates.formatCommand`, an optional command that
contains `{files}`, which the watcher runs on a task's changed scoped files
before its verify, as watcher-and-harness "Format before verify" describes.
It SHALL be unset by default. A set value SHALL be kept trimmed; a value that
is not a string or does not contain `{files}` SHALL fail validation with
`gates.formatCommand must be a command containing {files}`.

The `osq.config.ts` that `osq init` writes SHALL hold, right after its
commented validator example, these three comment lines:

```
  // osq formats the files a task changed in its scope before running verify;
  // {files} becomes those files, each quoted.
  // gates: { formatCommand: 'npx prettier --write {files}' },
```

osq's own `osq.config.ts` SHALL set `gates.formatCommand` to
`pnpm exec biome check --linter-enabled=false --write --no-errors-on-unmatched {files}`.

#### Scenario: Unset by default
- **WHEN** `defineConfig({})` runs
- **THEN** `gates` has no `formatCommand`

#### Scenario: Format command kept
- **WHEN** configuration declares `gates.formatCommand: ' npx prettier --write {files} '`
- **THEN** resolved configuration holds `npx prettier --write {files}` and the other gate defaults

#### Scenario: Invalid format command
- **WHEN** `gates.formatCommand` is each value below
- **THEN** validation fails with `gates.formatCommand must be a command containing {files}`

| value |
| --- |
| `''` |
| `'npx prettier --write .'` |
| `5` |

#### Scenario: Init shows the key
- **WHEN** `osq init` scaffolds a project
- **THEN** its `osq.config.ts` holds the three comment lines right after the validator example, and loading it yields no `gates.formatCommand`

#### Scenario: osq formats its own tasks
- **WHEN** osq's own `osq.config.ts` is loaded
- **THEN** `gates.formatCommand` is `pnpm exec biome check --linter-enabled=false --write --no-errors-on-unmatched {files}`

### Requirement: Server mode is an addition to local use
osq's own decisions SHALL include an accepted, system-wide ADR whose rule is
"Server mode is an addition; an osq server runs the same command functions on
its own clone, and every command keeps working locally exactly as today.", and
AGENTS.md's project rules block SHALL carry that rule. A decision about
running osq on a server that would remove or change a local command SHALL
supersede that ADR first.

#### Scenario: Server-mode rule reaches every agent
- **WHEN** `readDecisions` reads osq's decisions folder and `checkProjectRules` checks AGENTS.md
- **THEN** an accepted ADR for `all` has that rule, the rules block holds its line, and neither reports a problem

### Requirement: Notices configuration
`osq.config.ts` MAY set `notices.maxShown`, `notices.maxTasks` and
`notices.maxResolvedFiles`, each a positive integer, and `notices.rulePaths`, a
list of non-empty scope patterns. The resolved config SHALL always hold
`notices`, defaulting to
`{ maxShown: 5, maxTasks: 6, maxResolvedFiles: 15, rulePaths: [] }`, with a
partial block keeping each missing default. `defineConfig` SHALL throw
`notices configuration must be an object` for a block that is not an object,
`notices.<key> must be a positive integer` for a count that is not one, and
`notices.rulePaths must be a list of scope patterns` for any other
`rulePaths` value. osq's own `osq.config.ts` SHALL list, in
`notices.rulePaths`, the files where its executor and planner prompts are
written: `src/harness/prompt.ts`, `src/core/foundation/init-blocks.ts`,
`crates/core/src/managed/**` and `crates/features/run/src/prompt.rs`.

#### Scenario: Default notices
- **WHEN** `osq.config.ts` has no `notices` block
- **THEN** the resolved config holds `{ maxShown: 5, maxTasks: 6, maxResolvedFiles: 15, rulePaths: [] }`

#### Scenario: Invalid notices
- **WHEN** `defineConfig` receives the row's `notices` block
- **THEN** it throws the row's error

| block | error |
| --- | --- |
| `[]` | notices configuration must be an object |
| `{ maxShown: 0 }` | notices.maxShown must be a positive integer |
| `{ maxTasks: 2.5 }` | notices.maxTasks must be a positive integer |
| `{ rulePaths: ['a', ''] }` | notices.rulePaths must be a list of scope patterns |

### Requirement: Server configuration
`validateServeConfig` SHALL also validate two optional keys of the `serve`
block and put them on `OsqConfig.serve`:

- `allowedHosts`: default `[]`. Host names the write guard accepts besides loopback, each `name` or `name:port`.
- `server`: the `osq server` settings, each defaulted on its own:
  - `port`: 4174. The loopback port the server binds.
  - `buildCheckSeconds`: 30. How often the server worker checks for a new osq build.
  - `name`: optional. The server's name the dashboard shows; when unset, the server uses `os.hostname()`.
  - `project`: optional. The project's path segment in `/p/<project>/`; when unset, the server uses the project root's folder name with every character other than a letter, digit, `.`, `_` or `-` replaced by `-`.

An invalid value SHALL throw the error in the table, and a partial block SHALL
keep each missing value's default. `OsqUserConfig` SHALL accept `serve` with
every key optional, `serve.server` included. `src/index.ts` SHALL export the
`ServeServerConfig` type. The existing `port` and `eventDebounceMs` keys and
their errors SHALL not change.

| Value | Error |
|---|---|
| `allowedHosts` not an array, or an entry that is not a non-empty string, or holds whitespace, `/` or `://` | `serve.allowedHosts must be an array of host names` |
| `server.port` not an integer from 1 through 65535 | `serve.server.port must be an integer from 1 through 65535` |
| `server.buildCheckSeconds` not a finite number greater than zero | `serve.server.buildCheckSeconds must be a finite number greater than zero` |
| `server.name` not a non-empty string | `serve.server.name must be a non-empty string` |
| `server.project` not matching `^[A-Za-z0-9][A-Za-z0-9._-]*$` | `serve.server.project must start with a letter or digit and hold only letters, digits, '.', '_' or '-'` |

#### Scenario: Server defaults
- **WHEN** `defineConfig({})` runs
- **THEN** `serve` is `{ port: 4173, eventDebounceMs: 100, allowedHosts: [], server: { port: 4174, buildCheckSeconds: 30 } }`

#### Scenario: Partial server block
- **WHEN** `defineConfig({ serve: { server: { port: 4180 } } })` runs
- **THEN** `serve.server` is `{ port: 4180, buildCheckSeconds: 30 }` and `serve.port` is 4173

#### Scenario: Invalid server values
- **WHEN** `defineConfig` runs with each value below
- **THEN** it throws an error naming the key:

| Input | Key named |
|---|---|
| `{ serve: { allowedHosts: 'box' } }` | `serve.allowedHosts` |
| `{ serve: { allowedHosts: ['https://box'] } }` | `serve.allowedHosts` |
| `{ serve: { server: { port: 0 } } }` | `serve.server.port` |
| `{ serve: { server: { buildCheckSeconds: 0 } } }` | `serve.server.buildCheckSeconds` |
| `{ serve: { server: { name: '' } } }` | `serve.server.name` |
| `{ serve: { server: { project: 'a/b' } } }` | `serve.server.project` |

### Requirement: Server commands
The CLI SHALL provide `osq server start` and `osq server stop`, in the "Setup
and running" help group.

`osq server start` SHALL fail before it starts anything with `osq server is
already running (pid <pid>). Log: <log>. Stop it with osq server stop` when
`readServerRecord` returns a live record; a process with `OSQ_SERVER_ROLE`
set is exempt from this check and from starting the watch service. Otherwise
it SHALL start the watch
service exactly as `osq watch --background` does, printing its line, when
`readWatchState` returns no live service or watcher record, and leave a live
one alone. It SHALL then spawn the same Node executable with its `execArgv`,
the `osq` entry it runs from, and `server start`, as a detached process with
`OSQ_SERVER_ROLE=supervisor`, its stdout and stderr appended to `server.log`;
write `server.json` with the child's pid, `startedAt`, the log path, and the
URL `http://127.0.0.1:<serve.server.port>/p/<project>/`; and print `osq server
is running in the background (pid <pid>) at <url>. Log: <log>`.

`osq server start` with `OSQ_SERVER_ROLE=supervisor` SHALL run
`runServiceSupervisor` with `service: 'server'`. With `OSQ_SERVER_ROLE=worker`
it SHALL run the server worker: `startWebServer` on `serve.server.port` with
`site` `{ name, project }` from "Server configuration" and a `runAction` from
`createWebActionRunner({ cwd, config }, createServerCommands())`, whose table runs
`approve`, `reject` and `retry` as `osq serve` does and runs `land` as
`landCommand(change, { ...inputs, publish: true })`. Every
`serve.server.buildCheckSeconds` the worker SHALL call a
`createServiceBuildCheck` check. On a settled new build, when no action
runs, it SHALL close the server and exit with `EXIT_NEW_BUILD`; while an
action runs, it SHALL wait for it to end first. A waiting build SHALL not stop
the worker. On SIGINT or SIGTERM the worker SHALL close the server after any
running action ends and exit 0.

`landCommand` SHALL take an optional `publish`. With it, the command SHALL
land through `landAndPublish` instead of `landChange`, with the same output,
refusals and exit codes otherwise. No CLI flag sets `publish`.

`osq server stop` SHALL send SIGTERM to a live server supervisor and wait up
to `watch.stopWaitSeconds` for it to exit, printing `osq server stopped (pid
<pid>)` when it exited, `osq server is stopping after its running action (pid
<pid>)` when it did not, and `osq server is not running` when there is no
live record. It SHALL then stop the watch service exactly as `osq watch
--stop` does, printing its line. `osq server` with no subcommand or another
one SHALL print the command's help and exit nonzero, as Commander does.

#### Scenario: Start and stop
- **WHEN** a user runs `osq server start` in a project with no live records, with `serve.server.port` set to a free port and `harness: 'mock'`, and then `osq server stop`
- **THEN** start prints the watch service line and `osq server is running in the background (pid <pid>) at http://127.0.0.1:<port>/p/<project>/. Log: <log>`, `GET <url>api/server` answers 200 with the project and a live watcher, and after stop `server.json` and `service.json` name no live pid

#### Scenario: Already running
- **WHEN** `server.json` names a live pid and the user runs `osq server start`
- **THEN** it fails with `osq server is already running (pid <pid>). Log: <log>. Stop it with osq server stop` and spawns nothing

#### Scenario: Watcher already running
- **WHEN** a terminal watcher's live `watcher.json` exists and the user runs `osq server start`
- **THEN** no watch service is started and the server starts

#### Scenario: Stop with nothing running
- **WHEN** no server and no watch service run and the user runs `osq server stop`
- **THEN** it prints `osq server is not running` and `osq watch is not running in the background`

#### Scenario: Server land publishes
- **WHEN** the server worker's runner runs `land` for change `001`
- **THEN** the land function it was built with is called once for change `001` with `publish: true` and the runner's `cwd` and config

### Requirement: Server setting
The `OSQ_SERVER` environment variable SHALL select an osq server; nothing in
`osq.config.ts` does. `readServerSetting(env)` in
`src/cli/remote-transport.ts` SHALL return null when `OSQ_SERVER` is unset,
empty or only whitespace. Otherwise its trimmed value SHALL be an `http:` or
`https:` URL with no user name, password, query or fragment, whose path is
`/p/<project>` or `/p/<project>/` with `<project>` matching
`^[A-Za-z0-9][A-Za-z0-9._-]*$`, and the function SHALL return
`{ base, host, project }`: `base` is `<origin>/p/<project>/`, and `host` is
the URL's host with its port. Any other value SHALL throw a `CommandError`
with `OSQ_SERVER must look like https://<host>/p/<project>/: <value>`.

`src/cli/remote-transport.ts` SHALL also talk to the server's
`api/commands` and `api/files/<id>` paths, resolved against `base`, with the
global `fetch`. A write first reads the token from `GET api/commands`, then
sends `Origin: <origin of base>`, `Content-Type: application/json` and
`X-Osq-Token`. Its failures SHALL be `CommandError`s with exit code 1:

| Case | Message |
|---|---|
| The request fails before a response | `Could not reach the osq server at <base>: <reason>`, with the reason of the error's `cause` when it has one, else its message |
| A response that is not 2xx | `osq server at <base> refused the request (<status>): <error>`, with the body's `error`, else the status text |
| A command stream that ends without its last line | `osq server at <base> ended the command without an exit code` |

#### Scenario: Server values
- **WHEN** `readServerSetting` reads each `OSQ_SERVER` value below
- **THEN** it returns the result in the table:

| `OSQ_SERVER` | Result |
|---|---|
| unset | null |
| `   ` | null |
| `https://box.tail1234.ts.net/p/osq/` | `{ base: 'https://box.tail1234.ts.net/p/osq/', host: 'box.tail1234.ts.net', project: 'osq' }` |
| `http://127.0.0.1:4174/p/osq` | `{ base: 'http://127.0.0.1:4174/p/osq/', host: '127.0.0.1:4174', project: 'osq' }` |
| `box/p/osq/` | throws `OSQ_SERVER must look like https://<host>/p/<project>/: box/p/osq/` |
| `ftp://box/p/osq/` | throws `OSQ_SERVER must look like https://<host>/p/<project>/: ftp://box/p/osq/` |
| `https://box/osq/` | throws `OSQ_SERVER must look like https://<host>/p/<project>/: https://box/osq/` |
| `https://box/p/osq/?a=1` | throws `OSQ_SERVER must look like https://<host>/p/<project>/: https://box/p/osq/?a=1` |

#### Scenario: Server out of reach
- **WHEN** `OSQ_SERVER` names a loopback port nothing listens on and `osq status` runs
- **THEN** it prints `Could not reach the osq server at <base>: <reason>` on stderr and exits 1

### Requirement: Forwarded commands
When `readServerSetting(process.env)` returns a server, `runCli` SHALL call
`forwardProgram(program, server)` from `src/cli/remote-client.ts` before it
parses, so Commander still parses arguments, validates options and prints
help and the version locally. When it returns null, `runCli` SHALL not touch
the program, and every command SHALL run locally exactly as before.

`forwardProgram` SHALL replace the action of the root command and of each
command below with one that sends `{ command, args, options }` to the server:
`command` is `osq` for the root command and the command's name otherwise,
`args` its positional arguments in order with a missing one as null, and
`options` the command's parsed options. The forwarded commands are `osq`,
`status`, `show`, `report`, `query`, `spec`, `digest`, `graph`, `queue`,
`message`, `approve`, `land`, `reject`, `retry`, `sync`, `new`, `lint` and
`plan`. The action SHALL write each output's text, as it arrives, to the
process stdout or stderr writer it names. When the last line's exit code is
not 0, it SHALL throw a `CommandError` with the line's error or an empty
message, its exit code, and its next step, so `runCli` prints it as it prints
a local failure.

`src/cli/remote-commands.ts` SHALL export `createForwardedCommands(land?)`,
the table the server runs, and `createForwardedRunner(cwd, options?)`, which
builds the server worker's `ForwardedCommandRunner`. Each table entry SHALL
call the command function the CLI action for that command calls, with the
same arguments and options, plus `cwd`, `stdout` and `stderr` writers that
emit the output, and `home` for `osq`, `status` and `report`. It SHALL pass
no `config`, so the command loads the project's config as it does locally.
`approve` SHALL run with `isTerminal` returning false, so it never prompts.
`land` SHALL run as `land(id, { ...inputs, allowStale, publish: true })`, so
a land forwarded to the server pushes to `origin` as a land tapped there
does. `plan` SHALL wrap any error other than a `CommandError` as `Error:
<message>`, as the CLI action does.

The runner SHALL resolve `{ exitCode: 0, error: null, next: null }` when the
command resolves; for a `CommandError`, its exit code, its message or null
when empty, and its next step or null; for any other thrown value, exit code
1, `Error: <message>` and null; and for a command not in the table, exit code
1, `osq <command> does not run on a server` and null. It SHALL never reject,
set `process.exitCode`, or write to a process stream. `approve`, `land`,
`reject`, `retry`, `sync`, `new`, `plan` and `lint` SHALL run one at a time
in the order they arrive, each starting after the one before it ends; every
other command SHALL start at once. The server worker SHALL pass
`startWebServer` a `runCommand` from `createForwardedRunner(cwd, { home })`.

#### Scenario: Same output as local
- **WHEN** each command below runs on a fixture project through a server built with `startWebServer`, a site and `createForwardedRunner`, and again by calling its command function in-process with string writers
- **THEN** both give the same stdout, stderr and exit code:

| Command | Args | Options |
|---|---|---|
| `status` | | |
| `show` | `001` | |
| `spec` | | |
| `query` | | |
| `report` | | `{ json: true }` |
| `lint` | `['001']` | |
| `approve` | `['999']` | |

#### Scenario: Forwarded failure keeps its exit code and next step
- **WHEN** a forwarded command's function throws a `CommandError` with message `Error approving 001:`, exit code 1, and next `osq lint 001`, and another throws `new Error('boom')`
- **THEN** the runner resolves exit code 1 with that message and next, and exit code 1 with `Error: boom` and next null

#### Scenario: Forwarded land publishes
- **WHEN** a runner built on `createForwardedCommands` with a recording land function runs `land` with args `['001']`
- **THEN** the land function is called once for `001` with `publish: true` and the runner's `cwd`

#### Scenario: Writes run one at a time
- **WHEN** a runner receives `approve`, then `retry` and `status` while the `approve` has not ended
- **THEN** `status` starts before `approve` ends, and `retry` starts only after `approve` ends

#### Scenario: Same command from a laptop
- **WHEN** the CLI runs `osq show 001` and `osq spec` with `OSQ_SERVER` set to a server that `osq server start` started over a fixture project, and again without `OSQ_SERVER` in that project
- **THEN** stdout, stderr and the exit code are the same both ways

### Requirement: Commands that stay local
With a server set, `forwardProgram` SHALL make `init`, `setup`, `migrate`,
`watch`, `serve`, `doctor`, `inbox`, and `server` with each of its
subcommands fail before contacting the server, with a `CommandError` whose
message is `osq <name> runs only locally; unset OSQ_SERVER to run it here,
or run it on the server`. `osq plan` with `--session` or `--brief`, and `osq
digest` with `--out`, SHALL fail the same way with `<name>` `plan
--session`, `plan --brief` and `digest --out`.

#### Scenario: Local-only commands name the alternative
- **WHEN** each command below runs with `OSQ_SERVER` set to a server
- **THEN** it prints the line on stderr, exits 1, and the server receives no request:

| Command | Line |
|---|---|
| `osq watch` | `osq watch runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `osq doctor` | `osq doctor runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `osq server start` | `osq server runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `osq plan 001 --session` | `osq plan --session runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `osq digest --out d.md` | `osq digest --out runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |

### Requirement: Planning against a server
A planner working against a server SHALL edit a working copy of the change
folder at `<home>/.osq/remote/<host>/<project>/<folder>/`, with every `:` in
the host replaced by `-` and `<home>` the user's home folder.
`src/cli/remote-plan.ts` SHALL hold the client side.

On the server, a forwarded `plan` without `--next` SHALL run only for an
active change in the project's own tree that holds a `brief.md`; otherwise
it SHALL fail before `planCommand` runs with `osq plan <name> on a server
needs an unapproved change with a brief; queue the brief and run osq plan
--next`.

On the client, a forwarded `plan` with `--print` SHALL print the server's
output unchanged. Without it, the client SHALL collect the stdout; when the
command ends with exit code 0 and one line reads `<path>: ask your planning
tool to plan change <folder> — next: <next>`, it SHALL download the folder
from `api/files/<folder>`, replace the working copy with exactly the
downloaded files, print every line before that one unchanged, and in place
of that line and everything after it print `formatPlanHandoff` for the
working copy with `<next>` and no Claude Code command, as "Plan paste block"
defines. Without such a line, every line SHALL be printed unchanged.

A forwarded `lint` SHALL first upload, for each id it names, the working
copy whose folder name `matchesFolder` matches, with every file in it except
those under `.run/`, through `PUT api/files/<folder>`. When an upload is
refused, the command SHALL fail with the transport's error and lint nothing.
An id with no working copy SHALL be linted as the server holds it, and `lint`
with no ids SHALL upload nothing. Then it SHALL forward `lint` as every other
command is forwarded.

#### Scenario: Plan downloads a working copy
- **WHEN** the server's change `001-demo` holds `brief.md` and `.run/manifest.json`, and `osq plan 001` runs against it with home `<home>`
- **THEN** `<home>/.osq/remote/<host>/osq/001-demo/` holds the server folder's files, `plan-prompt.md` included and `.run/` left out, and stdout is exactly these lines, each followed by a newline:

| Line |
|---|
| `<that folder>: ask your planning tool to plan change 001-demo — next: <next>` |
| (empty) |
| `Paste this into a new agent session to plan it:` |
| (empty) |
| `You are the planner for osq change 001-demo.` |
| `Read <that folder>/plan-prompt.md and follow it exactly; it is your complete prompt.` |

#### Scenario: Lint uploads the working copy
- **WHEN** after that plan the working copy's `proposal.md` changes, `tasks/1.md` is deleted and `tasks/2.md` is added, and `osq lint 001` runs
- **THEN** the server's folder holds exactly the working copy's files plus its own `.run/`, and the output is what `osq lint 001` prints on the server for that folder

#### Scenario: Refused upload stops lint
- **WHEN** the server's change `001-demo` has `.run/approved`, a working copy of it exists, and `osq lint 001` runs
- **THEN** it fails with `osq server at <base> refused the request (409): change 001-demo is approved; only an unapproved change's files move`, exits 1, and no lint runs

#### Scenario: Plan without a brief refused
- **WHEN** a forwarded `plan` names `demo`, which matches no change on the server
- **THEN** the runner resolves exit code 1 with `osq plan demo on a server needs an unapproved change with a brief; queue the brief and run osq plan --next`, and `planCommand` is not called

### Requirement: MCP protocol
`createMcpHandler(tools, info)` in `src/cli/mcp-protocol.ts` SHALL answer
one parsed JSON-RPC 2.0 message from an MCP client, with no MCP SDK and no
I/O of its own. `info` holds the server's `name`, `version` and
`instructions`; each tool has a `name`, a `description`, an `inputSchema`
and a `run(args)` that resolves `{ text, isError }`.

It SHALL serve both eras of the protocol. A request whose `params._meta`
holds `io.modelcontextprotocol/protocolVersion` is modern: that version
SHALL be `2026-07-28`, its `_meta` SHALL also hold
`io.modelcontextprotocol/clientCapabilities`, and its result SHALL carry
`resultType: 'complete'` and `_meta` with
`io.modelcontextprotocol/serverInfo` `{ name, version }`. Any other request
is legacy, with or without an `initialize` before it, and its result SHALL
carry neither. The legacy versions are `2025-11-25`, `2025-06-18`,
`2025-03-26` and `2024-11-05`.

A message without a `method`, or with one and no `id`, SHALL get no answer.
A tool that throws SHALL give `{ text: 'Error: <message>\n', isError: true }`.
A `tools/call` result SHALL be `{ content: [{ type: 'text', text }], isError }`
with the tool's text and flag. The handler SHALL never reject.

#### Scenario: Requests and answers
- **WHEN** the handler built with the nine planning tools and `{ name: 'osq', version: '1.2.3', instructions: 'I' }` answers each message below
- **THEN** it answers as the table says:

| Message | Answer |
|---|---|
| `initialize` with `protocolVersion: '2025-06-18'` | result `{ protocolVersion: '2025-06-18', capabilities: { tools: {} }, serverInfo: { name: 'osq', version: '1.2.3' }, instructions: 'I' }` |
| `initialize` with `protocolVersion: '1999-01-01'` | result with `protocolVersion: '2025-11-25'` |
| `ping` | result `{}` |
| `tools/list` | result `{ tools }`, the nine tools' `name`, `description` and `inputSchema` in order |
| `server/discover` with `_meta` version `2026-07-28` and `clientCapabilities: {}` | result `{ resultType: 'complete', supportedVersions: ['2026-07-28', '2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05'], capabilities: { tools: {} }, instructions: 'I', _meta: { 'io.modelcontextprotocol/serverInfo': { name: 'osq', version: '1.2.3' } } }` |
| `tools/list` with `_meta` version `2026-07-28` and `clientCapabilities: {}` | result with `resultType: 'complete'`, the nine tools, and that `_meta` |
| `tools/list` with `_meta` version `2030-01-01` | error `{ code: -32022, message: 'Unsupported protocol version', data: { supported: ['2026-07-28', '2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05'], requested: '2030-01-01' } }` |
| `tools/list` with `_meta` version `2026-07-28` and no `clientCapabilities` | error with code `-32602` |
| `tools/call` named `approve` | error `{ code: -32602, message: 'Unknown tool: approve' }` |
| `resources/list` | error `{ code: -32601, message: 'Method not found: resources/list' }` |
| `notifications/initialized` with no `id` | no answer |

#### Scenario: A throwing tool
- **WHEN** `tools/call` runs a tool whose `run` throws `new Error('boom')`
- **THEN** the result is `{ content: [{ type: 'text', text: 'Error: boom\n' }], isError: true }`

### Requirement: MCP file tools
`src/cli/mcp-files.ts` SHALL hold `list_files`, `read_file`, `write_file`,
`edit_file` and `delete_file`. Each takes a `change` and works in that
change's folder only. A planner can still write elsewhere through other
tools its client gives it; these tools refuse to.

Locally, the folder SHALL be the one `resolveRemoteChange` from
`src/core/web/web-remote-files.ts` resolves in the project: an active
change in the project's own tree with no `.run/approved`; when it refuses,
the tool SHALL fail with its error. Against a server, the folder SHALL be the
working copy under `remoteWorkRoot(server, home)` whose name `matchesFolder`
matches; with none, the tool SHALL fail with `no working copy of change
<change>; run the plan tool first`.

A `path` SHALL pass `isSafeUploadPath`, and the deepest part of it that
exists SHALL resolve, through symlinks, inside the folder; otherwise the
tool SHALL fail with `path outside the change folder: <path>` and change no
file. A missing file SHALL fail with `file not found: <path>`, and a
missing or non-string argument with `<name> must be a string`. Each
failure's text ends with a newline.

`list_files` SHALL give one path per line, `/`-separated and sorted, for
every file `readChangeFiles` reads, so `.run/` never shows. `read_file`
SHALL give the file's text unchanged. `write_file` SHALL create missing
folders, write `text` as UTF-8 and give `wrote <path> (<bytes> bytes)`.
`edit_file` SHALL replace `old_text` with `new_text` when `old_text` occurs
exactly once and give `edited <path>`; otherwise it SHALL fail with
`old_text not found in <path>` or `old_text occurs <n> times in <path>` and
change nothing. `delete_file` SHALL remove one file and give `deleted
<path>`.

#### Scenario: Paths outside the change folder refused
- **WHEN** `write_file` on change `001` of a project gets each path below, with `escape` a symlink in the folder to a folder outside it
- **THEN** it fails with `path outside the change folder: <path>` and no file outside or inside the folder changes:

| Path |
|---|
| `../x.md` |
| `/tmp/x.md` |
| `tasks/../../x.md` |
| `.run/approved` |
| `a\b.md` |
| `escape/x.md` |

#### Scenario: Approved change refused
- **WHEN** change `001-demo` has `.run/approved` and `write_file` names `001` with path `proposal.md`
- **THEN** it fails with `change 001-demo is approved; only an unapproved change's files move` and `proposal.md` is unchanged

#### Scenario: Edits
- **WHEN** `proposal.md` holds `a b b` and `edit_file` runs with each `old_text` below and `new_text` `c`
- **THEN** it gives the result in the table:

| `old_text` | Result | `proposal.md` after |
|---|---|---|
| `a` | `edited proposal.md` | `c b b` |
| `z` | fails `old_text not found in proposal.md` | `a b b` |
| `b` | fails `old_text occurs 2 times in proposal.md` | `a b b` |

#### Scenario: Files round trip
- **WHEN** `write_file` writes `tasks/2.md` with 1,000,000 characters, `list_files` and `read_file` run, then `delete_file` removes it
- **THEN** `list_files` names `tasks/2.md` and no `.run/` path, `read_file` gives the same text, and after the delete `read_file` fails with `file not found: tasks/2.md`

### Requirement: MCP planning tools
`createMcpTools(target, slices)` in `src/cli/mcp-tools.ts` SHALL give exactly
these tools in this order, then the tools each slice's `tools(target)` gives,
in registry order, and none other. `slices` defaults to `SLICES`. `target` is
`{ kind: 'local', cwd }` or `{ kind: 'remote', server, home? }`.

| Tool | Arguments | Runs |
|---|---|---|
| `plan` | `change` | `osq plan <change>` |
| `list_files` | `change` | "MCP file tools" |
| `read_file` | `change`, `path` | "MCP file tools" |
| `write_file` | `change`, `path`, `text` | "MCP file tools" |
| `edit_file` | `change`, `path`, `old_text`, `new_text` | "MCP file tools" |
| `delete_file` | `change`, `path` | "MCP file tools" |
| `spec` | `capability?`, `requirement?` | `osq spec [capability] [requirement]` |
| `query` | `select?` | `osq query [select]` |
| `lint` | `change` | `osq lint <change>` |

Each `inputSchema` SHALL be a JSON Schema object listing the arguments as
strings, the ones without `?` required, with `additionalProperties: false`.
No tool, a slice's included, SHALL approve, land, reject, retry, sync, or
write outside one change folder. A slice tool whose name an earlier tool
already has SHALL throw `slice <slice>: tool <name> is already defined`.

A command tool SHALL send `{ command, args, options: {} }`, with a missing
argument as null. Locally it SHALL run through `createForwardedRunner(cwd)`
from `src/cli/remote-commands.ts`, so it calls the command function the CLI
calls, and `plan` keeps that runner's refusal of a change with no brief.
Against a server, `plan` SHALL run through `planOnServer`, which replaces
the working copy, `lint` through `lintOnServer`, which uploads it first, and
the others through `runOnServer`, each with `home`. The tool's text SHALL be
every stdout and stderr chunk in the order they arrived, then, when the
command fails, its error and a newline when it has one and `Next: <next>`
and a newline when it has a next step, as `runCli` prints them. `isError`
SHALL be true exactly when the exit code is not 0.

#### Scenario: Tools give the CLI's text
- **WHEN** each tool below runs locally on a fixture project with change `001-demo`, and the same command runs by calling its command function with string writers
- **THEN** the tool's text is that stdout and stderr in arrival order, and `isError` is true exactly when the command failed:

| Tool | Arguments | Command |
|---|---|---|
| `spec` | `{}` | `osq spec` |
| `query` | `{}` | `osq query` |
| `lint` | `{ change: '001' }` | `osq lint 001` |

#### Scenario: Plan prepares the prompt
- **WHEN** the `plan` tool runs locally for change `001`, which holds `brief.md`
- **THEN** its text is what `planCommand('001')` prints there with string writers: `<folder>: ask your planning tool to plan change 001-demo — next: <next>` and a newline, then the rest of the handoff "Plan paste block" defines for `<folder>`, and the folder holds `plan-prompt.md`

#### Scenario: Planning against a server
- **WHEN** the tools target a server built with `startWebServer`, a site and `createForwardedRunner` over a fixture project whose change `001-demo` holds `brief.md`, and `plan`, `write_file` of `tasks/2.md`, and `lint` run for `001` with home `<home>`
- **THEN** `plan` fills `<home>/.osq/remote/<host>/osq/001-demo/`, `write_file` writes there, and after `lint` the server's folder holds `tasks/2.md` and the lint text is what `osq lint 001` prints on the server

#### Scenario: No tap tools
- **WHEN** the tool names `createMcpTools` gives for an empty slice list are read
- **THEN** they are exactly `plan`, `list_files`, `read_file`, `write_file`, `edit_file`, `delete_file`, `spec`, `query` and `lint`

#### Scenario: Slice tools follow the planning tools
- **WHEN** `createMcpTools(target, slices)` runs with the slices below
- **THEN** it gives the tool names below, and each `tools` receives that same `target`:

| Slices | Tool names |
|---|---|
| none | the nine planning tools |
| `widgets` giving `widget_list` | the nine, then `widget_list` |
| `widgets` giving `widget_list`, then `gizmos` giving `gizmo_list` | the nine, then `widget_list`, `gizmo_list` |
| `widgets` giving `lint` | throws `slice widgets: tool lint is already defined` |

### Requirement: MCP command
The CLI SHALL provide `osq mcp`, registered by `registerMcpCommand` in
`src/cli/mcp.ts`, in the "Setup and running" help group after `server`. It
SHALL serve the planning tools to an
MCP client over stdio: one JSON-RPC message per line in, each answer as one
line of JSON out, and nothing else on stdout. `--cwd <dir>` SHALL name the
project folder, resolved to an absolute path, and default to the process
folder. When `readServerSetting(process.env)` returns a server, the tools
SHALL target it; otherwise they target the project. `forwardProgram` SHALL
leave `mcp` alone, so it runs on the planner's machine either way.

A line that is not JSON SHALL get `{ jsonrpc: '2.0', id: null, error: {
code: -32700, message: 'Parse error' } }`. `tools/call` requests SHALL run
one at a time in the order they arrive; every other request SHALL be
answered at once. When stdin ends, the command SHALL answer every request
it has read and exit 0. The instructions SHALL tell the client to run
`plan`, read `plan-prompt.md` and follow it, write only inside the change
folder, run `lint` until it passes, and leave approval to a human.

#### Scenario: A planning session over stdio
- **WHEN** the CLI, spawned from `src/cli/bin.ts`, runs `osq mcp --cwd <project>` for a temporary project with change `001-demo` holding `brief.md`, receives `initialize`, `notifications/initialized`, `tools/list`, then `tools/call` for `plan`, `write_file` of `tasks/1.md`, `read_file` of `tasks/1.md`, `write_file` of `../x.md` and `lint`, all written before any answer, and stdin closes
- **THEN** every stdout line parses as JSON, each request gets one answer with its id, `read_file` gives the text `write_file` wrote, `../x.md` fails with `path outside the change folder: ../x.md`, `plan-prompt.md` exists, and the command exits 0

#### Scenario: Not JSON
- **WHEN** `osq mcp` receives the line `not json` and stdin closes
- **THEN** it writes the parse error line and exits 0

### Requirement: MCP transport decision
osq's decisions SHALL include an accepted ADR 015 that applies to
`cli-foundation`, whose rule is "osq mcp speaks MCP over stdio itself in
both protocol eras, with no SDK, and its tools write only inside one
unapproved change folder.", whose `checks` are
`tests/mcp-protocol.test.ts`, `tests/mcp-files.test.ts`,
`tests/mcp-tools.test.ts` and `tests/mcp-cli.test.ts`, and which names the
MCP SDK in its Rejected section with when to revisit it. osq's
`decisions/README.md` index SHALL link it once.

#### Scenario: Transport decision recorded
- **WHEN** osq's decisions folder is read and validated against its living specs
- **THEN** ADR 015 is accepted for `cli-foundation` with that rule and those four checks, validation reports no error and no warning, and the index links `015-mcp-transport.md` once

### Requirement: After-land command configuration
The `vcs` block MAY carry `afterLand`, a command osq runs in the checkout after
a land, as version-control "Land runs the after-land command" says. When set,
it SHALL be a non-empty string after trimming, kept trimmed, and validated as
`worktreeRoot`, `prepare` and `defaultBranch` are. A config without it SHALL
load exactly as before. osq's own `osq.config.ts` SHALL set it to `pnpm build`.

#### Scenario: Command kept trimmed
- **WHEN** `osq.config.ts` sets `vcs: { afterLand: '  pnpm build  ' }`
- **THEN** the loaded config carries `vcs.afterLand: 'pnpm build'`

#### Scenario: Blank command
- **WHEN** `osq.config.ts` sets `vcs: { afterLand: '   ' }`
- **THEN** loading fails with `vcs.afterLand must be a non-empty string if provided`

#### Scenario: osq builds itself after a land
- **WHEN** osq's own `osq.config.ts` is loaded
- **THEN** its `vcs.afterLand` is `pnpm build`

### Requirement: Plan prompt names the after-land command
When `vcs.afterLand` is set, the plan prompt's change header SHALL end with the
line `After land: osq runs <command> after every land, so it is not a human
step.` Without it the header SHALL be unchanged.

#### Scenario: Header with an after-land command
- **WHEN** `osq plan --next --print` runs in a project whose `vcs.afterLand` is `pnpm build`
- **THEN** the prompt's change header ends with `After land: osq runs pnpm build after every land, so it is not a human step.`

#### Scenario: Header without one
- **WHEN** the same command runs without `vcs.afterLand`
- **THEN** the prompt holds no `After land:` line

### Requirement: Capabilities are vertical slices
osq's own decisions SHALL include an accepted, system-wide ADR whose rule is
"A capability is a vertical slice with every layer it needs in one folder
named after it, under src or src/kernel; only kernel slices are shared.", and
AGENTS.md's project rules block SHALL carry that rule. A capability SHALL be
renamed or split only through generated deltas, never by hand.

#### Scenario: Capability-slice rule reaches every agent
- **WHEN** `readDecisions` reads osq's decisions folder and `checkProjectRules` checks AGENTS.md
- **THEN** an accepted ADR for `all` has that rule, the rules block holds its line, and neither reports a problem

### Requirement: Capability command
`createProgram` SHALL register, through `registerCapabilityCommand` in
`src/cli/capability.ts`, a `capability` command with the description
`generate the deltas that rename or split a capability into a change`, listed
last in the Plumbing help group. It SHALL have two subcommands:

- `rename <old> <new>`, described `move every requirement of <old> to <new>`.
- `split <old>`, described `move the requirements a map file names out of <old>`,
  with a required `--map <file>`, a YAML map read relative to the working
  directory.

Each SHALL take a required `--change <id>` and run `generateCapabilityMove`
through `capabilityRenameCommand` or `capabilitySplitCommand`. Each takes the
command inputs, as `landCommand` does, and loads `osq.config.ts` and reads
the map inside its error handling. On success it SHALL print `wrote <path>`
to stdout for each written path, relative to the change folder, then
`<n> file(s) outside the specs name <old>; proposal.md lists them`, and exit
zero. On any failure, a map that cannot be read or parsed included, it SHALL
print `Error: <message>` to stderr and exit one. With `OSQ_SERVER` set,
`osq capability` SHALL refuse as a local-only command.

#### Scenario: Rename through the CLI
- **WHEN** `osq capability rename gadgets widgets --change 002` runs in a project where `gadgets` has a living spec and `002` is unapproved
- **THEN** stdout is `wrote specs/gadgets/spec.md`, `wrote specs/widgets/osq.yml`, `wrote specs/widgets/spec.md`, then `<n> file(s) outside the specs name gadgets; proposal.md lists them`, and it exits zero

#### Scenario: Split through the CLI
- **WHEN** `osq capability split gadgets --map map.yml --change 002` runs with a valid `map.yml`
- **THEN** `002` holds the deltas "Generated move map" describes, and it exits zero

#### Scenario: Missing map file
- **WHEN** `--map missing.yml` names no file
- **THEN** it prints `Error: ` and the read failure to stderr, exits one, and writes nothing

#### Scenario: Help group
- **WHEN** `osq --help` prints
- **THEN** the Plumbing group lists `new`, `lint`, `queue`, `sync`, `message`, `migrate` and `capability`, in that order

### Requirement: Slice registry
Each slice SHALL register itself through one file, `src/<capability>/slice.ts`
or `src/kernel/<capability>/slice.ts`, that exports `slice`, a `Slice` named
after its folder. `SLICES` in `src/cli/slices.ts` SHALL be the one static
list of every such `slice`, sorted by name, and SHALL hold nothing else. It
starts empty. The port lives in `src/cli/slice-types.ts`, except
`SliceConfigBlock`, which lives in `src/core/foundation/config-slices.ts`:

```ts
export type HelpGroupTitle = 'Everyday' | 'Setup and running' | 'Inspection' | 'Plumbing';

export interface SliceCommand {
  readonly name: string;
  readonly group: HelpGroupTitle;
  /** Adds the command named `name` to `program`. */
  readonly register: (program: Command) => void;
}

export interface Slice {
  readonly name: string;
  readonly config?: readonly SliceConfigBlock[];
  readonly commands?: readonly SliceCommand[];
  readonly tools?: (target: McpTarget) => readonly McpTool[];
}

export interface SliceConfigBlock {
  /** The top-level `OsqConfig` key this block owns. */
  readonly key: string;
  readonly defaults: unknown;
  /** The resolved block for the user's raw value, or `undefined`; throws on an invalid value. */
  readonly resolve: (raw: unknown) => unknown;
}
```

`src/core/foundation/config.ts` imports `SLICES`, so a `slice.ts` SHALL NOT
reach `src/core/foundation/config.ts` or `src/cli/slices.ts` through its
static runtime imports, followed file to file through relative specifiers.
`import type` and `export type` lines do not count, and neither does
`import()`, so a slice loads its command and tool code through `import()`
inside a function. `tests/cli-slice-registry.test.ts` SHALL check the
registry against the folders and the import rule against every `slice.ts`.

#### Scenario: Registry matches the slice folders
- **WHEN** the registry check runs on a list of slice folders, each with the `slice` its `slice.ts` exports, and a registered list
- **THEN** it reports exactly these problems:

| Folders and their slice names | Registered names | Problems |
|---|---|---|
| `src/land` → `land`, `src/kernel/git` → `git` | `git`, `land` | none |
| `src/land` → `land` | none | `src/land/slice.ts is not in SLICES` |
| none | `land` | `SLICES lists land, which has no slice.ts` |
| `src/land` → `landing` | `landing` | `src/land/slice.ts names landing, not land` |
| `src/land` → `land`, `src/kernel/git` → `git` | `land`, `git` | `SLICES is not sorted by name` |

#### Scenario: Slice imports stay off the configuration module
- **WHEN** the import check reads a `slice.ts` and the files it imports
- **THEN** it reports the chain for a runtime import and nothing otherwise:

| `src/land/slice.ts` imports | Chain reported |
|---|---|
| `import { runLand } from './run.js'`, and `src/land/run.ts` has `import { loadConfig } from '../core/foundation/config.js'` | `src/land/slice.ts -> src/land/run.ts -> src/core/foundation/config.ts` |
| `export { runLand } from './run.js'`, with the same `run.ts` | `src/land/slice.ts -> src/land/run.ts -> src/core/foundation/config.ts` |
| `import type { OsqConfig } from '../core/foundation/config.js'` | none |
| `const run = async () => (await import('./run.js')).runLand()`, with the same `run.ts` | none |
| `import { SLICES } from '../cli/slices.js'` | `src/land/slice.ts -> src/cli/slices.ts` |

#### Scenario: osq's registry passes its own check
- **WHEN** the registry and import checks run on osq's `src/` tree and `SLICES`
- **THEN** neither reports a problem

### Requirement: Slice configuration blocks
`DEFAULT_CONFIG` SHALL be `composeDefaultConfig(base, SLICES)`, where `base`
is today's default object and `composeDefaultConfig` in
`src/core/foundation/config-slices.ts` returns a new object with `base`'s
keys in order, then each slice's config block keys with their `defaults`, in
registry order. A block key that `base` or an earlier block already holds
SHALL throw `slice <slice>: config key <key> is already defined`.
`defineConfig` SHALL end its result with
`resolveSliceConfig(config, SLICES)`, which maps each block key to
`resolve(config[key])`, so `resolve` validates the user's value and an
invalid one fails config loading as other blocks do. Every block's
`resolve(undefined)` SHALL deep-equal its `defaults`. A slice SHALL type its
key by augmenting `OsqConfig` from inside the slice, so neither `config.ts`
nor `config-user.ts` changes. Limits and timeouts SHALL stay in config,
never in code. With no block registered, `DEFAULT_CONFIG` and `defineConfig`
results SHALL be what they were before the registry existed.

#### Scenario: A slice block joins the defaults
- **WHEN** `composeDefaultConfig` runs on a base `{ harness: 'agy', limits: { maxScopeFiles: 8 } }` and the slices below
- **THEN** it returns the result below:

| Slices | Result |
|---|---|
| none | `{"harness":"agy","limits":{"maxScopeFiles":8}}` |
| `widgets` with block `widgets`, defaults `{ size: 3 }` | `{"harness":"agy","limits":{"maxScopeFiles":8},"widgets":{"size":3}}` |
| `widgets` with block `harness` | throws `slice widgets: config key harness is already defined` |
| `widgets` with block `widgets`, then `gizmos` with block `widgets` | throws `slice gizmos: config key widgets is already defined` |

#### Scenario: A slice block resolves the user's value
- **WHEN** `resolveSliceConfig` runs with slice `widgets`, whose block `widgets` has defaults `{ size: 3 }` and a `resolve` that merges a raw object over them and throws `widgets.size must be a positive integer` on a size that is not one
- **THEN** it returns the result below:

| User config | Result |
|---|---|
| `{}` | `{ widgets: { size: 3 } }` |
| `{ widgets: { size: 5 } }` | `{ widgets: { size: 5 } }` |
| `{ widgets: { size: -1 } }` | throws `widgets.size must be a positive integer` |

#### Scenario: Registered defaults match their resolution
- **WHEN** every config block of every slice in `SLICES` is read
- **THEN** its `resolve(undefined)` deep-equals its `defaults`

### Requirement: Slice commands
`createProgram(version, slices)` SHALL take `slices`, defaulting to
`SLICES`, and after registering its own commands call each slice command's
`register(program)` in registry order, then install the root help with
`configureGroupedHelp(program, commandGroups(slices))`. Before a `register`,
a command of that name already on the program SHALL throw
`slice <slice>: command <name> is already registered`; after it, a missing
command of that name SHALL throw
`slice <slice>: register did not add command <name>`. A slice command keeps
commander's own help and is neither forwarded nor refused when `OSQ_SERVER`
is set.

#### Scenario: A slice command joins its help group
- **WHEN** `createProgram('0.0.0', slices)` builds with a slice `widgets` whose command `widgets`, described `list the widgets`, declares the group `Plumbing`
- **THEN** the program has a `widgets` command, the last row of `Plumbing commands:` in the root help is `widgets` with that description, and `widgets --help` is commander's default help

#### Scenario: Slice commands placed by group
- **WHEN** `commandGroups` runs on the slices below
- **THEN** it returns `COMMAND_GROUPS` changed as below:

| Slices | Result |
|---|---|
| none | `COMMAND_GROUPS`, deep-equal |
| `widgets` with command `widgets` in `Plumbing` | `widgets` appended after `capability` in Plumbing |
| `widgets` with `widgets` in `Plumbing`, then `gizmos` with `gizmos` in `Plumbing` | `widgets`, then `gizmos`, after `capability` |
| `landing` with command `land` in `Everyday` | `COMMAND_GROUPS`, deep-equal |
| `landing` with command `land` in `Plumbing` | throws `slice landing: command land is listed under Everyday, not Plumbing` |

#### Scenario: A slice command that clashes or goes missing
- **WHEN** `createProgram('0.0.0', slices)` builds with the slice below
- **THEN** it throws the message below:

| Slice | Message |
|---|---|
| `widgets` with command `status` in `Inspection`, whose `register` adds nothing | `slice widgets: command status is already registered` |
| `widgets` with command `widgets` in `Plumbing`, whose `register` adds nothing | `slice widgets: register did not add command widgets` |

### Requirement: Validator harness doctor checks
When the resolved config's `validator` is enabled and its `harness` differs
from the config's `harness`, `osq doctor` SHALL check the validator's harness
the way it checks the executor's, on `validatorRunConfig(config, validator)`:

- a `validator-harness` check that probes the binary `harnessBinary` names
  for that config, with the same timeout as the `harness` check. It passes
  with `<bin> <version>`, fails with `binary unavailable: <bin> (<message>)`,
  or passes with `no external executable required` when the harness needs no
  binary;
- after a passing probe, each check the validator harness's catalog
  `diagnose` returns for that config and the probed version, with its name
  prefixed `validator-`, its message, and its warning flag.

These checks SHALL come after every other check except `validator-model`,
which stays last. A failing one SHALL fail `osq doctor` like any other check.
A validator on the executor's harness, a disabled validator, or no validator
SHALL add none of them, because the executor's `harness` checks already cover
that binary.

#### Scenario: Validator harness below its floor
- **WHEN** the config's harness is `mock`, the validator is `claude` with `claude-opus-5-5`, and `claude.bin` is a fake that prints `2.1.200 (Claude Code)`
- **THEN** `osq doctor` has a passing `validator-harness` check, a failing `validator-harness-version` check whose message names `2.1.200` and `2.1.278`, `validator-model` as its last check, and exits 1

#### Scenario: Validator harness at its floor
- **WHEN** the same config's fake prints `2.1.278 (Claude Code)`
- **THEN** `validator-harness` and `validator-harness-version` pass, and they come right before `validator-model`

#### Scenario: Validator binary missing
- **WHEN** the same config's `claude.bin` names a file that does not exist
- **THEN** the `validator-harness` check fails with a message that starts `binary unavailable: `, and the report has no `validator-harness-version` check

#### Scenario: Validator on the executor's harness
- **WHEN** the config's harness is `claude` with `claude.model` `claude-sonnet-5-5`, and the validator is `claude` with `claude-opus-5-5`; or the validator is disabled; or there is none
- **THEN** the report has no check whose name starts `validator-harness`

### Requirement: Doctor line endings warning
With `vcs.enabled` and `GitVcs` selected, `osq doctor` SHALL add a passing
`git-line-endings` warning line, after the other version control warnings,
when `vcs.lineEndings()` reports any tracked file whose index line ending is
`crlf` or `mixed`. Files reporting `lf`, `none`, `-text`, or an empty value
SHALL not count. The message SHALL be `<count> tracked file has CRLF or mixed
line endings: <paths>; run git add --renormalize . and commit`, with `files
have` in place of `file has` when the count is not 1. `<paths>` SHALL be the
first `limits.maxListedLineEndings` such files in `git ls-files` order,
joined with `, `, followed by ` and <rest> more` when more files count than
it names. `limits.maxListedLineEndings` SHALL default to 5 and merge from
`osq.config.ts` like the other limits. With `vcs.enabled` off, no
`git-line-endings` line SHALL appear, and the warning SHALL never change
doctor's exit code. osq SHALL never rewrite the files itself.

#### Scenario: Line endings warning text
- **WHEN** doctor runs with `vcs.enabled` and `limits.maxListedLineEndings` 2 in a temporary repository with `core.autocrlf` false whose staged files are as below, besides `lf.txt` with `ok\n` and `bin.dat` with bytes `00 01 0d 0a`
- **THEN** it reports the `git-line-endings` result below:

| Staged files | `git-line-endings` |
|---|---|
| none other | no line |
| `win.txt` with `a\r\nb\r\n` | `1 tracked file has CRLF or mixed line endings: win.txt; run git add --renormalize . and commit` |
| `a.txt` with `a\r\n`, `mix.txt` with `a\nb\r\n` | `2 tracked files have CRLF or mixed line endings: a.txt, mix.txt; run git add --renormalize . and commit` |
| `a.txt`, `b.txt` and `c.txt`, each with `a\r\n` | `3 tracked files have CRLF or mixed line endings: a.txt, b.txt and 1 more; run git add --renormalize . and commit` |

#### Scenario: Line endings with version control off
- **WHEN** doctor runs with `vcs.enabled` off in a repository that has `win.txt` staged with `a\r\nb\r\n`
- **THEN** it prints no `git-line-endings` line

#### Scenario: Line endings warning keeps exit code
- **WHEN** `osq doctor` runs with `vcs.enabled` in an otherwise healthy repository that has `win.txt` staged with `a\r\nb\r\n`
- **THEN** it prints a `[warn] git-line-endings:` line naming `win.txt` and exits 0

#### Scenario: Default listed line endings
- **WHEN** `DEFAULT_CONFIG.limits` is inspected
- **THEN** `maxListedLineEndings` is 5

### Requirement: Product description
The `description` in `package.json` SHALL be exactly `A spec-driven software
factory. You write briefs and tap decisions; osq plans, builds, verifies and
lands each change against living specs.` The root command's description in
`osq --help` SHALL be exactly `Spec-driven software factory: you brief and
decide; osq lands verified changes.`, which fits in commander's 80-column help
width so it prints on one line. Neither SHALL say `Strict spec queue`.

#### Scenario: Product description text
- **WHEN** `package.json`'s `description` and `createProgram().description()` are read
- **THEN** each equals its text below:

| Source | Text |
|---|---|
| `package.json` `description` | `A spec-driven software factory. You write briefs and tap decisions; osq plans, builds, verifies and lands each change against living specs.` |
| root command description | `Spec-driven software factory: you brief and decide; osq lands verified changes.` |

#### Scenario: Description on one help line
- **WHEN** `osq --help` is printed at commander's default 80-column width
- **THEN** the line `Spec-driven software factory: you brief and decide; osq lands verified changes.` appears whole on one line

### Requirement: Gitattributes line endings block
`osq init` SHALL keep one managed block in the project root's
`.gitattributes`: the three lines `# OSQ:GITATTRIBUTES:START`, `* text=auto`,
and `# OSQ:GITATTRIBUTES:END`, joined with `\n`. A block is the text from the
first `# OSQ:GITATTRIBUTES:START` to the first `# OSQ:GITATTRIBUTES:END` after
it. When the file is missing or empty, init SHALL write the block and a
trailing `\n`. When the file has no block, init SHALL put the block, `\n\n`,
and then the file's previous content at the top, because later lines win in
git and the project's own rules must override it. When the file has a block
whose text differs, init SHALL replace that text in place and leave every
other byte alone. When the file already has the current block, wherever it
sits, init SHALL leave the file untouched. Init SHALL print
`  updated  .gitattributes (line endings)` when it wrote the file, and nothing
about `.gitattributes` otherwise. osq SHALL never run git to renormalize or
commit files.

#### Scenario: Gitattributes block written by init
- **WHEN** `osq init` runs in a project whose `.gitattributes` is as below, where `B` stands for the current block `# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END`
- **THEN** `.gitattributes` holds the content below afterwards, and init prints `  updated  .gitattributes (line endings)` exactly when the Updated column says yes:

| `.gitattributes` before | `.gitattributes` after | Updated |
|---|---|---|
| missing | `B\n` | yes |
| empty | `B\n` | yes |
| `*.png binary\n` | `B\n\n*.png binary\n` | yes |
| `*.png binary\n# OSQ:GITATTRIBUTES:START\n* text=auto eol=lf\n# OSQ:GITATTRIBUTES:END\n*.md text\n` | `*.png binary\nB\n*.md text\n` | yes |
| `B\n\n*.png binary\n` | `B\n\n*.png binary\n` | no |
| `*.png binary\nB\n` | `*.png binary\nB\n` | no |

#### Scenario: Gitattributes block on a second init
- **WHEN** `osq init` runs twice in a project with no `.gitattributes`
- **THEN** the second run leaves `.gitattributes` as `B\n` and prints no `.gitattributes` line

### Requirement: Doctor gitattributes warning
With `vcs.enabled` and `GitVcs` selected, `osq doctor` SHALL add a passing
`gitattributes` warning line, after the `git-signing` check and before the
`git-line-endings` check, when the project root's `.gitattributes` is missing
or does not contain the current block that "Gitattributes line endings block"
defines. The message SHALL be `.gitattributes has no current osq line
endings block; run osq init`. With `vcs.enabled` off, no `gitattributes` line
SHALL appear, and the warning SHALL never change doctor's exit code.

#### Scenario: Gitattributes warning text
- **WHEN** doctor runs with `vcs.enabled` in a temporary repository whose `.gitattributes` is as below, with `B` as in "Gitattributes block written by init"
- **THEN** it reports the `gitattributes` result below:

| `.gitattributes` | `gitattributes` |
|---|---|
| missing | `.gitattributes has no current osq line endings block; run osq init` |
| `*.png binary\n` | `.gitattributes has no current osq line endings block; run osq init` |
| `# OSQ:GITATTRIBUTES:START\n* text=auto eol=lf\n# OSQ:GITATTRIBUTES:END\n` | `.gitattributes has no current osq line endings block; run osq init` |
| `B\n` | no line |
| `*.png binary\nB\n` | no line |

#### Scenario: Gitattributes with version control off
- **WHEN** doctor runs with `vcs.enabled` off in a repository with no `.gitattributes`
- **THEN** it prints no `gitattributes` line

#### Scenario: Gitattributes warning keeps exit code
- **WHEN** `osq doctor` runs with `vcs.enabled` in an otherwise healthy repository with no `.gitattributes`
- **THEN** it prints a `[warn] gitattributes:` line naming `osq init` and exits 0

### Requirement: Ungoverned paths configuration
`osq.config.ts` MAY set `ungoverned`, path globs osq does not govern, matched
the way task `scope` patterns are. The resolved config SHALL hold
`ungoverned`, by default `['README*', 'docs/**', 'LICENSE*', '.gitignore',
'.env*']`. A project's list SHALL replace the default, trimmed, and `[]` SHALL
govern every path. `defineConfig` SHALL throw `ungoverned must be a list of
path globs` for anything but an array of non-empty strings.

#### Scenario: Default ungoverned paths
- **WHEN** `defineConfig({})` runs
- **THEN** `ungoverned` is `['README*', 'docs/**', 'LICENSE*', '.gitignore', '.env*']`

#### Scenario: A project list replaces the default
- **WHEN** `defineConfig` receives the row's `ungoverned`
- **THEN** the resolved `ungoverned` is the row's result

| ungoverned | result |
| --- | --- |
| `['notes/**']` | `['notes/**']` |
| `[' notes/** ', 'NOTICE*']` | `['notes/**', 'NOTICE*']` |
| `[]` | `[]` |

#### Scenario: Invalid ungoverned
- **WHEN** `defineConfig` receives the row's `ungoverned`
- **THEN** it throws `ungoverned must be a list of path globs`

| ungoverned |
| --- |
| `'notes/**'` |
| `['notes/**', '']` |
| `['notes/**', 5]` |
| `{}` |

### Requirement: Init shows ungoverned paths
The `osq.config.ts` that `osq init` writes SHALL hold, right after its
commented format command example, these three comment lines:

```
  // osq governs every path except these; a human edits them directly on the
  // default branch with no change. [] governs everything.
  // ungoverned: ['README*', 'docs/**', 'LICENSE*', '.gitignore', '.env*'],
```

#### Scenario: Init shows the ungoverned key
- **WHEN** `osq init` scaffolds a project
- **THEN** its `osq.config.ts` holds the three comment lines right after the format command example, and loading it yields the default `ungoverned`

### Requirement: Ungoverned paths in managed blocks
The executor protocol's "Where things live" section SHALL say that the paths
`ungoverned` in `osq.config.ts` lists belong to no capability, and that a
human edits them directly on the default branch with no change. The managed
`PLANNER.md` block SHALL tell planners never to write a requirement, scenario
or test that pins an ungoverned file, that a human edits those directly on the
default branch with no change, and that a task may edit one in its scope
without a delta.

#### Scenario: Fresh init names ungoverned paths
- **WHEN** `osq init` writes the managed blocks into a new project
- **THEN** `PLANNER.md` and the executor protocol in `AGENTS.md` each name `ungoverned` and say a human edits those paths directly on the default branch

### Requirement: Planner verify start rule
The managed planner block SHALL state that a task whose verify names a test it
creates declares `verify_starts: red`, that a new test file may share a verify
with existing tests, and that `any` is only for a task that can honestly start
either way.

#### Scenario: Planner block guidance
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it states the `red` rule for a task that creates the test its verify names, allows a new test next to existing ones in one verify, and limits `any` to honest either-way starts

### Requirement: osq's own version control configuration
osq's own `osq.config.ts` SHALL set `vcs.enabled` to true, `vcs.author` to
`osq <osq@noreply.invalid>`, and `vcs.prepare` to
`pnpm install --frozen-lockfile`.

#### Scenario: Own config
- **WHEN** `loadConfig` reads the repository root
- **THEN** `vcs.enabled` is true, `vcs.author` is `osq <osq@noreply.invalid>`, and `vcs.prepare` is `pnpm install --frozen-lockfile`

### Requirement: Capability relation planner bullet
`MANAGED_PLANNER_BLOCK` SHALL hold, under `### Parent spec` and right before
the bullet that starts `- Replacing a requirement's behavior`, this bullet:

```
- Every change relates to a capability: it writes a delta or names one in
  `features.reads`, and every read names a living capability or one the
  change creates. List each new capability in `creates` in the proposal
  frontmatter. Never invent a capability to avoid touching an existing one.
```

`PLANNER.md` and `templates/PLANNER.md` SHALL hold the block between their
`OSQ:START` and `OSQ:END` markers.

#### Scenario: Planner bullet
- **WHEN** `MANAGED_PLANNER_BLOCK`, `PLANNER.md`, and `templates/PLANNER.md` are read with line wrapping collapsed
- **THEN** each holds the bullet, before the `Replacing a requirement's behavior` bullet

### Requirement: osq's own capability sidecars
osq's own `osq.config.ts` SHALL set `capabilities.requireGroups` to true,
and every osq capability SHALL have a sidecar with the group the change
names: cli-foundation `platform`, spec-lint-and-approve and traceability
`planning`, watcher-and-harness and version-control `execution`, and
status-inspection, web-inspection, and metrics-and-reporting `inspection`.

#### Scenario: Own sidecars
- **WHEN** every `openspec/specs/<capability>/osq.yml` in the repository is read with `parseSidecar`
- **THEN** each parses with the group named here, and `loadConfig` on the repository root gives `capabilities.requireGroups` true

### Requirement: Codex scaffold guidance
The environment example `osq init` scaffolds SHALL describe, in comments,
Codex selection, its binary and model settings, and independent planning
configuration. Codex selection SHALL stay commented, and the example SHALL
contain no credentials or hard-coded recommended model.

#### Scenario: Scaffold preservation
- **WHEN** a clean project is scaffolded and later scaffolded again after its environment example is edited
- **THEN** the original generated example includes commented Codex guidance and the repeat run preserves consumer edits

### Requirement: osq's own validator configuration
osq's own `osq.config.ts` SHALL set
`validator: { harness: 'claude', model: 'claude-opus-5-5' }`, the model that
plans osq's changes, so a model other than the `pi` executor's judges them.

#### Scenario: Own validator
- **WHEN** `loadConfig` reads osq's own repository
- **THEN** its `validator` is `{ enabled: true, harness: 'claude', model: 'claude-opus-5-5', timeoutSeconds: 900 }`

### Requirement: Change verify rerun configuration
Configuration SHALL accept `gates.changeVerifyReruns`, a non-negative integer
defaulting to 1: the most times the runner reruns a failing change-level
verify at one task boundary when its failing tests are unrelated to the task,
as watcher-and-harness "Change verify rerun after unrelated failures"
describes. `0` SHALL turn reruns off. A partial `gates` block SHALL keep the
default, and any other value SHALL fail validation with an error naming
`gates.changeVerifyReruns`.

#### Scenario: Default rerun count
- **WHEN** `defineConfig({})` or `defineConfig({ gates: { preSpawnVerify: 'off' } })` runs
- **THEN** `gates.changeVerifyReruns` is 1

#### Scenario: Reruns off
- **WHEN** configuration declares `gates.changeVerifyReruns: 0`
- **THEN** resolved configuration retains 0 while preserving the other gate defaults

#### Scenario: Invalid rerun count
- **WHEN** `gates.changeVerifyReruns` is -1, 1.5, `NaN`, or `'one'`
- **THEN** configuration validation fails with an error naming `gates.changeVerifyReruns`

### Requirement: Steering changelog entries
`CHANGELOG.md` SHALL hold an entry ending `(128)` that says what changed for
a stuck, blocked, or regressed change, and an entry ending `(129)` that says
what changed for a change the default branch stops. Each entry SHALL sit in a
section that a release section follows.

#### Scenario: Steering changelog entries
- **WHEN** `CHANGELOG.md` is read
- **THEN** its `(128)` entry names `stuck, blocked, or regressed`, `osq plan <id>`, `osq approve` and the first task that is not done, and its `(129)` entry names the default branch, `osq plan <id>`, a conflict and a merge

### Requirement: Validator runs doctor check
When the resolved config's `validator` is enabled and
`readValidatorFailing(projectRoot, config)` from
`src/core/status/validator-failing.ts` returns a value, `osq doctor` SHALL add
a failing `validator-runs` check with the message
`validator <outcome> <runs>× in a row, last on <id>: <error> — update the <harness> harness or change validator.model`,
where `<outcome>`, `<runs>` and `<error>` are the returned values, `<id>` is
the numeric prefix of the returned `change` folder name or else the whole
name, and `<harness>` is the validator's `harness`. Doctor and the inbox SHALL
count failing runs the same way because both read `readValidatorFailing`.

The check SHALL come right before the validator harness checks of "Validator
harness doctor checks", or right before `validator-model` when there are none.
A failing `validator-runs` check SHALL fail `osq doctor` like any other check.
When `readValidatorFailing` returns null, or the validator is missing or
disabled, doctor SHALL add no `validator-runs` check. The check SHALL make no
model call and write nothing.

#### Scenario: Validator runs fail in doctor
- **WHEN** the config's harness is `mock`, the validator is `claude` with `claude-opus-5-5` on a fake binary at Claude Code's floor version, every other check passes, and archived changes `001-a` and `002-b` each hold one `validator_ran` event, in time order, as in the row
- **THEN** the doctor report has the `validator-runs` check the row names, and `report.ok` is as the row says:

| `001-a` run | `002-b` run | `validator-runs` check | `report.ok` |
| --- | --- | --- | --- |
| `failed`, output `[claude-code:unrecognized_model] {"model":"claude-opus-5-5"}\n\nClaude Code result: success` | the same | fails with `validator failed 2× in a row, last on 002: [claude-code:unrecognized_model] {"model":"claude-opus-5-5"} — update the claude harness or change validator.model` | false |
| `validated` | `timed_out`, no output | fails with `validator timed_out 1× in a row, last on 002: timed_out — update the claude harness or change validator.model` | false |
| `failed`, output `boom` | `validated` | none | true |
| none | none | none | true |

#### Scenario: Validator runs check order
- **WHEN** the same config's runs fail as in the first row above
- **THEN** `validator-runs` comes right before `validator-harness`, and `validator-model` is the last check

#### Scenario: No validator, no runs check
- **WHEN** both runs are `failed` and the config has no `validator` block, or one with `enabled: false`
- **THEN** the doctor report has no `validator-runs` check

### Requirement: Language support has one seam
osq's own decisions SHALL include an accepted, system-wide ADR whose rule is
"A path's language comes from its nearest manifest; language-specific code
sits behind the languages kernel adapter, and a gate names the languages it
misses.", and AGENTS.md's project rules block SHALL carry that rule.

#### Scenario: Language-support rule reaches every agent
- **WHEN** `readDecisions` reads osq's decisions folder and `checkProjectRules` checks AGENTS.md
- **THEN** an accepted ADR for `all` has that rule, the rules block holds its line, and neither reports a problem

### Requirement: Languages doctor check
When the `languages` of `readLanguageMap` for the project hold any language
other than TypeScript/JavaScript, `osq doctor` SHALL add a `languages` check
right after the `git` checks. Its message SHALL be those languages joined by
`, `, then, for each of them other than TypeScript/JavaScript that `uncoveredBy`
gives a gate or extra,
`. <language> lacks gates: <gate>, <gate>; extras: <extra>, <extra>`, leaving
out the `gates:` or `extras:` part that would be empty. The check SHALL pass
with a warning when some language lacks a gate, and pass without one
otherwise, so it never changes doctor's exit code. When every language is
TypeScript/JavaScript, or there is none, doctor SHALL add no `languages`
check.

#### Scenario: Rust beside TypeScript
- **WHEN** `osq doctor` runs on a temporary git project that tracks `package.json` and `crates/core/Cargo.toml`
- **THEN** it prints `[ok] languages: TypeScript/JavaScript, Rust. Rust lacks extras: test output reading, import graph, traceability, function ranges, repository measures` and its exit code is what it is without the check

#### Scenario: Pure TypeScript project
- **WHEN** `osq doctor` runs on a temporary project whose only manifest is `package.json`, or on one with no manifest
- **THEN** the report has no `languages` check

#### Scenario: Python beside TypeScript
- **WHEN** `osq doctor` runs on a temporary git project that tracks `package.json` and `tools/pyproject.toml`
- **THEN** it prints `[warn] languages: TypeScript/JavaScript, Python. Python lacks gates: test-modification gate, denied-dependency gate; extras: verify-command lint, test output reading, import graph, traceability, function ranges, repository measures`

### Requirement: Banned words configuration
`osq.config.ts` MAY set `bannedWords`, entries `{ word, paths }` naming a word
the project bans from its code and the `scope`-style globs the ban covers. The
resolved config SHALL hold it, trimmed, by default `[]`. `defineConfig` SHALL
throw `bannedWords must be a list of { word, paths } entries` unless each
entry has a non-empty `word` and a non-empty `paths` list of non-empty
strings.

#### Scenario: No banned words by default
- **WHEN** `defineConfig({})` runs
- **THEN** `bannedWords` is `[]`

#### Scenario: A project bans words
- **WHEN** `defineConfig` receives the row's `bannedWords`
- **THEN** the resolved `bannedWords` is the row's result

| bannedWords | result |
| --- | --- |
| `[{ word: 'legacy', paths: ['src/**'] }]` | `[{ word: 'legacy', paths: ['src/**'] }]` |
| `[{ word: ' legacy ', paths: [' src/** ', 'lib/**'] }]` | `[{ word: 'legacy', paths: ['src/**', 'lib/**'] }]` |
| `[]` | `[]` |

#### Scenario: Invalid banned words
- **WHEN** `defineConfig` receives the row's `bannedWords`
- **THEN** it throws `bannedWords must be a list of { word, paths } entries`

| bannedWords |
| --- |
| `'legacy'` |
| `['legacy']` |
| `[{ word: '', paths: ['src/**'] }]` |
| `[{ word: 'legacy' }]` |
| `[{ word: 'legacy', paths: [] }]` |
| `[{ word: 'legacy', paths: ['src/**', ''] }]` |

### Requirement: Banned words in the planner block
The managed `PLANNER.md` block SHALL tell planners, under "Tasks", that the
words a project bans from its code are listed in `bannedWords` in
`osq.config.ts` with the paths each covers, that a plan never names one where
a task would write it, and that `osq lint` warns when a task file or delta
spec holds one in code.

#### Scenario: Fresh init names banned words
- **WHEN** `osq init` writes the managed blocks into a new project
- **THEN** `PLANNER.md` names `bannedWords` and says `osq lint` warns about a banned word in a task file or delta spec

### Requirement: Steering planner decision
osq's decisions SHALL include ADR 018, `decisions/018-steering-planner.md`,
accepted, applying to `watcher-and-harness` and `cli-foundation`, with the rule
"With autoSteer on, the watcher runs one planner per run steering trigger; it
writes only the change folder, osq lints the plan, and a human approves." and
no `checks`. `validateDecisions` SHALL report no error and no warning for
osq's decisions, and the index in `decisions/README.md` SHALL link
`018-steering-planner.md` exactly once. ADR 018 does not apply to all, so
AGENTS.md's project rules block SHALL not change.

#### Scenario: Steering planner ADR is accepted
- **WHEN** osq's own decisions are read with `readDecisions` and `DEFAULT_CONFIG`
- **THEN** ADR 018 is listed and not ignored, with status `accepted`, `appliesTo` `["watcher-and-harness", "cli-foundation"]`, that rule and `checks` `[]`, and `validateDecisions` reports no error and no warning

#### Scenario: Rules block keeps its lines
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 018` and `checkProjectRules` reports nothing

### Requirement: Automatic steering configuration
`osq.config.ts` MAY hold an `autoSteer` block with `enabled`, a boolean that
defaults to `false`, and `timeoutSeconds`, a number greater than zero that
defaults to `1800` (`DEFAULT_AUTO_STEER_TIMEOUT_SECONDS`).
`validateAutoSteerConfig(raw)` in `src/core/foundation/config-auto-steer.ts`
SHALL resolve it, and `defineConfig` SHALL put the resolved block, with both
keys, on the config. Without the block, the config SHALL have no `autoSteer`
key. On the `AutoSteerConfig` type `timeoutSeconds` SHALL be optional, so a
config may name only `enabled`, and readers SHALL fall back to
`DEFAULT_AUTO_STEER_TIMEOUT_SECONDS`. Keys SHALL be checked first, then
`enabled`, then `timeoutSeconds`.

`plannerRunConfig(config)` in the same module SHALL return the config the
steering planner's adapter runs with: `harness` set to the harness
`resolvePlannerSelection(config)` selects and, when that harness's catalog
entry names a config section, that section's `model` and `agent` set to the
selection's model and agent where the selection has them. Every other field
SHALL be unchanged.

#### Scenario: Auto steer values
- **WHEN** `defineConfig` resolves each `autoSteer` value below
- **THEN** the config holds the result, or `defineConfig` throws the message

| autoSteer | result |
|---|---|
| absent | no `autoSteer` key |
| `{}` | `{ enabled: false, timeoutSeconds: 1800 }` |
| `{ enabled: true }` | `{ enabled: true, timeoutSeconds: 1800 }` |
| `{ enabled: true, timeoutSeconds: 600 }` | `{ enabled: true, timeoutSeconds: 600 }` |
| `true` | throws `autoSteer must be an object` |
| `{ model: "x" }` | throws `autoSteer.model is not supported` |
| `{ enabled: "yes" }` | throws `autoSteer.enabled must be a boolean` |
| `{ enabled: true, timeoutSeconds: 0 }` | throws `autoSteer.timeoutSeconds must be a positive number` |

#### Scenario: Planner run config from the planner block
- **WHEN** a config has `harness: "agy"` and `planner: { harness: "opencode", model: "anthropic/claude-x", agent: "osq-planner" }`
- **THEN** `plannerRunConfig` returns `harness` `opencode`, `opencode.model` `anthropic/claude-x` and `opencode.agent` `osq-planner`, with `opencode.bin` and the `agy` section unchanged

#### Scenario: Planner run config without a planner block
- **WHEN** a config has `harness: "mock"` and no `planner` block
- **THEN** `plannerRunConfig` returns a config deeply equal to it

### Requirement: Steering prompt for the watcher
`buildSteeringPrompt(projectRoot, config, id)` in
`src/cli/plan-steer-prompt.ts` SHALL return exactly the prompt
`osq plan <id> --print` prints, without its final newline, for a change that
`readSteeringPlan` finds needing steering, and null when `readSteeringPlan`
returns null. It SHALL write nothing. `osq watch`, in every role and with
`--once`, SHALL pass it to `startWatcher` as `steeringPrompt`.

#### Scenario: Same prompt as osq plan
- **WHEN** approved change 001 runs in its worktree with task 1 done and task 2 dead with `reason: blocked`
- **THEN** `buildSteeringPrompt(repo, config, "001")` equals the stdout of `osq plan 001 --print` without its final newline, contains `## Steering`, and the change folder holds no `plan-prompt.md`

#### Scenario: Nothing to steer
- **WHEN** no change matches `042`
- **THEN** `buildSteeringPrompt(repo, config, "042")` returns null

#### Scenario: osq watch starts the planner
- **WHEN** `osq.config.ts` sets `harness: "mock"` and `autoSteer: { enabled: true }`, approved change 001 runs in its worktree with task 2 dead with `reason: blocked`, and `osq watch --once` runs twice
- **THEN** 001's `.run/auto-steer.md` records outcome `unchanged`, and its `.run/events/change.jsonl` holds exactly one `auto_steer_ran` event

### Requirement: Plan paste block
`src/core/foundation/plan-handoff.ts` SHALL export
`formatPlanPasteBlock(folderPath)` and
`formatPlanHandoff({ folderPath, nextStep, slashCommandId })`. Neither reads a
file, so the CLI, a server and the dashboard can give the same text.

`formatPlanPasteBlock` SHALL return the text a human pastes into a new agent
session to plan the change in `folderPath`: the line `You are the planner for
osq change <folder>.` and the line `Read <prompt path> and follow it exactly;
it is your complete prompt.`, each followed by a newline, where `<folder>` is
the folder's name and `<prompt path>` is `plan-prompt.md` joined to
`folderPath` with `path.join`.

`formatPlanHandoff` SHALL return these lines, each followed by a newline: the
handoff line `<folderPath>: ask your planning tool to plan change <folder> —
next: <nextStep>`, an empty line, `Paste this into a new agent session to plan
it:`, an empty line, and the two lines of the paste block. Only when
`slashCommandId` is not null SHALL it add an empty line and `In Claude Code,
/osq-plan <slashCommandId> does the same.`

#### Scenario: Paste block text
- **WHEN** `formatPlanPasteBlock('/p/openspec/changes/190-demo')` runs
- **THEN** it returns `You are the planner for osq change 190-demo.`, a newline, `Read /p/openspec/changes/190-demo/plan-prompt.md and follow it exactly; it is your complete prompt.` and a newline

### Requirement: Plan handoff with the paste block
The default handoff of `osq plan <name>` and `osq plan --next`, a change that
needs steering included, SHALL print `formatPlanHandoff` for the folder it
wrote `plan-prompt.md` into, with that change's next step. Its
`slashCommandId` SHALL be the change's id when `.claude/commands/osq-plan.md`
exists in the working directory and the folder sits directly in that
directory's changes folder, where the command looks for it, and null
otherwise. `--print` and `--session` SHALL print what they print today.

#### Scenario: Handoff with the Claude Code command
- **WHEN** `osq plan 001` runs in the default mode in a project that holds `.claude/commands/osq-plan.md` and whose change `001-demo` in its changes folder holds `brief.md`
- **THEN** stdout is exactly these lines, each followed by a newline, where `<folder>` is the change folder's path and `<next>` its next step:

| Line |
|---|
| `<folder>: ask your planning tool to plan change 001-demo — next: <next>` |
| (empty) |
| `Paste this into a new agent session to plan it:` |
| (empty) |
| `You are the planner for osq change 001-demo.` |
| `Read <folder>/plan-prompt.md and follow it exactly; it is your complete prompt.` |
| (empty) |
| `In Claude Code, /osq-plan 001 does the same.` |

#### Scenario: Handoff without the Claude Code command
- **WHEN** the same command runs in a project without `.claude/commands/osq-plan.md`
- **THEN** stdout is exactly the first six of those lines, each followed by a newline

#### Scenario: Queue handoff gives the same block
- **WHEN** `osq plan --next` creates a change from an eligible queue item in a project that holds `.claude/commands/osq-plan.md`
- **THEN** stdout ends with the handoff line, the paste block for the new folder, an empty line and `In Claude Code, /osq-plan <id> does the same.` with the new change's id, laid out as "Handoff with the Claude Code command" shows

#### Scenario: Steered change in its worktree
- **WHEN** `osq plan 001` runs for a change that needs steering and whose folder is in its worktree, in a checkout that holds `.claude/commands/osq-plan.md`
- **THEN** stdout's handoff line and paste block name the worktree folder, and no line holds `/osq-plan`

### Requirement: Usage limit wait key
Public configuration SHALL contain `gates.usageLimitWaitSeconds`, defaulting to
1800: how many seconds osq waits after a usage limit whose reset time the
harness did not give. It SHALL be a non-negative integer. A partial gates block
SHALL keep its default, and any other value SHALL be rejected with an error
naming the key.

#### Scenario: Usage limit wait default
- **WHEN** configuration declares no `gates` block, or one without `usageLimitWaitSeconds`
- **THEN** `gates.usageLimitWaitSeconds` is 1800

#### Scenario: Invalid usage limit wait
- **WHEN** `gates.usageLimitWaitSeconds` is negative, fractional, or not a number
- **THEN** loading the configuration fails with `gates.usageLimitWaitSeconds must be a non-negative integer`

### Requirement: Tapped planner decision
osq's decisions SHALL include ADR 019, `decisions/019-tapped-planner.md`,
accepted, applying to `cli-foundation`, `watcher-and-harness` and
`web-inspection`, with the rule "A planner a human starts with a tap or osq
plan --run runs detached, as ADR 018 runs one; it writes only the change
folder, and a human approves." and no `checks`. `validateDecisions` SHALL
report no error and no warning for osq's decisions, and the index in
`decisions/README.md` SHALL link `019-tapped-planner.md` exactly once. ADR 019
does not apply to all, so AGENTS.md's project rules block SHALL not change.

#### Scenario: Tapped planner ADR is accepted
- **WHEN** osq's own decisions are read with `readDecisions` and `DEFAULT_CONFIG`
- **THEN** ADR 019 is listed and not ignored, with status `accepted`, `appliesTo` `["cli-foundation", "watcher-and-harness", "web-inspection"]`, that rule and `checks` `[]`, and `validateDecisions` reports no error and no warning

#### Scenario: Rules block without ADR 019
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 019` and `checkProjectRules` reports nothing

### Requirement: Planner run command
`osq plan <id> --run` SHALL start a planner for one change in a detached osq
process and return. `--notes <text>` SHALL be valid only with `--run`, and
`--run` SHALL not combine with `--print`, `--session`, `--next` or `--brief`;
each such combination SHALL fail with exit code 1 before anything is written,
naming the two options. `planCommand(name, options)` SHALL hand a request
with `run` to `planRunCommand(name, options)` in `src/cli/plan-run.ts`, which
SHALL:

1. Resolve the change with `resolveChangeFolder`, derive its state, and read
   its `readNextStep`. When `canStartPlanner(next, location, config)` is
   false it SHALL fail with exit code 1 and
   `Error: <folder> has nothing for a planner to do; its next step is <formatted next step>`.
2. When `readLivePlanner(state)` returns a planner, fail with exit code 1 and
   `Error: a planner is already running for <folder> since <time>`, with
   `<time>` from `formatPauseUntil`.
3. Spawn the planner process through `spawnPlanWorker`, an option that
   defaults to starting `process.execPath` with `process.execArgv`,
   `process.argv[1]`, `plan`, the id, `--run`, and `--notes <text>` when
   given, in the project root, detached, with `OSQ_PLAN_RUN_ROLE=worker` added
   to the environment and its output appended to the change folder's
   `.run/logs/plan-run.log`, and unreferenced. It resolves to the child's pid.
4. Write the `running` record with that pid and the current time: for a
   change whose state has `steering`, `.run/auto-steer.md` with the change's
   current `steeringKey`; otherwise `.run/plan-run.md`.
5. Print `Planner started for <folder> (pid <pid>). osq show <id> shows its progress.`

With `OSQ_PLAN_RUN_ROLE` set to `worker`, or the `planRunRole` option set to
`worker`, `planRunCommand` SHALL instead run the planner in this process, as
"Planner run process" says, and exit zero whatever the outcome.

#### Scenario: Start for an unplanned change
- **WHEN** unapproved change 001 in the checkout has a brief and the planning sentinel verify, `vcs.enabled` is on, and `osq plan 001 --run` runs with a `spawnPlanWorker` that resolves 4242
- **THEN** `spawnPlanWorker` was called once with id `001` and no notes, `.run/plan-run.md` records outcome `running` with pid `4242`, and stdout is `Planner started for 001-demo (pid 4242). osq show 001 shows its progress.`

#### Scenario: Start refused while one runs
- **WHEN** the same change's `.run/plan-run.md` holds a `running` record whose pid is the test's own process
- **THEN** `osq plan 001 --run` exits 1 with `Error: a planner is already running for 001-demo since <time>`, and `spawnPlanWorker` is not called

#### Scenario: Nothing to plan
- **WHEN** approved change 001 runs in its worktree with no dead task and no steering
- **THEN** `osq plan 001 --run` exits 1 with `Error: 001-demo has nothing for a planner to do; its next step is running — osq show 001`, and `spawnPlanWorker` is not called

#### Scenario: Run option combinations
- **WHEN** `osq plan` runs with each option set below
- **THEN** it exits 1 before any file is written, with the error below:

| Options | Error |
|---|---|
| `001 --run --print` | `` Error: `--run` cannot be combined with `--print` `` |
| `001 --run --session` | `` Error: `--run` cannot be combined with `--session` `` |
| `001 --run --brief brief.md` | `` Error: `--run` cannot be combined with `--brief` `` |
| `001 --notes "use the cache"` | `` Error: `--notes` is valid only with `--run` `` |

### Requirement: Planner run process
The planner process, `planRunCommand` in the worker role, SHALL run one
planner for the change and write its outcome. Its harness and model SHALL be
the ones `resolvePlannerSelection(config)` selects, its timeout
`autoSteer.timeoutSeconds` or `DEFAULT_AUTO_STEER_TIMEOUT_SECONDS`, and its
adapter the `adapter` option when given, else `getHarnessAdapter` for that
harness. When notes were given, the prompt SHALL end with a blank line,
`## Notes from the human`, a blank line, and the notes.

For a change whose state has `steering`, it SHALL find the change with
`findSteeringChange`, build the prompt with `buildSteeringPrompt`, and call
`executeRun` with the change's tree root and folder, the current
`steeringKey`, and each trigger's `describeTrigger` text, as `runAutoSteer`
does. A prompt that cannot be built SHALL be written with `recordFailure`.

For any other change it SHALL plan in a scratch worktree:

1. Record the content of every file in the change folder outside `.run/`,
   and write a `running` `.run/plan-run.md` with its own pid.
2. Remove any earlier scratch tree at
   `<vcs.worktreeRoot>/<repo>/.planning/<folder>`, then add a detached
   worktree there at the checkout's HEAD commit with `vcs.worktreeAdd`, run
   `runPrepare` in it, and copy the change folder outside `.run/` into it at
   the same relative path.
3. Run `planCommand(id)` with the scratch tree as `cwd` and its output
   discarded, and read the scratch folder's `plan-prompt.md` as the prompt.
   Record the scratch folder's files again.
4. Spawn the planner once with `spawnPlanner`, with the scratch tree as its
   tree root and the scratch folder as its change folder.
5. Copy back every file of the scratch folder outside `.run/` that differs
   from step 1's record, and remove each one from the change folder that the
   scratch folder no longer holds. Append the scratch folder's
   `.run/events/planner.jsonl` to the change folder's.
6. Decide the outcome with `decideOutcome`, where `changed` lists what the
   planner changed since step 3's record and the lint runs on the change
   folder in the project root.
7. Write `.run/plan-run.md` with the outcome, the paths step 5 copied back or
   removed as `changed`, the time, `hash` set to `hashChangeFolder` of the
   change folder, and the failure output or lint errors as its body.

The scratch tree SHALL be removed with `fs.rm` and `vcs.worktreePrune` after
the run, whatever its outcome. An error in any step SHALL be written as a
`failed` record whose body is its message. Nothing outside the change folder
in the checkout SHALL change, and the process SHALL never approve, run a task,
or commit.

#### Scenario: Planned in a scratch tree
- **WHEN** unapproved change 001 in a git checkout has a brief and the sentinel verify, and the worker runs with a mock planner that writes a lint-clean `proposal.md` and `tasks/1.md` in its change folder and writes `src/stray.txt` in its tree
- **THEN** the change folder holds the planner's `proposal.md` and `tasks/1.md`, the checkout has no `src/stray.txt`, `.run/plan-run.md` records outcome `ready` with a `hash` equal to `hashChangeFolder` of the folder, and no scratch tree is left under `.planning`

#### Scenario: Scratch planner outcomes
- **WHEN** the worker runs for that change with each mock planner below
- **THEN** `.run/plan-run.md` records the outcome below:

| planner | outcome |
|---|---|
| exits 1 | `failed` |
| returns `timedOut: true` | `timed_out` |
| exits 0 without an edit | `unchanged` |
| exits 0 after writing `tasks/1.md` that keeps the sentinel verify | `lint_red` |

#### Scenario: Steered in place
- **WHEN** approved change 001 runs in its worktree with task 2 dead with `reason: blocked`, `autoSteer` is off, and the worker runs with a mock planner that rewrites `tasks/2.md`
- **THEN** `.run/auto-steer.md` records outcome `ready` with `changed` `["tasks/2.md"]`, and the change's `.run/events/change.jsonl` holds one `auto_steer_ran` event

#### Scenario: Notes reach the prompt
- **WHEN** the worker runs for the unplanned change with notes `use the cache`
- **THEN** the mock planner's prompt ends with `\n\n## Notes from the human\n\nuse the cache`

### Requirement: Planner run on a server
With `OSQ_SERVER` set, `osq plan <id> --run` SHALL be forwarded to the server
as a whole command, as `osq approve` is, and SHALL not download a working
copy. The server SHALL run it with the same command function, so the planner
starts on the server's clone. `osq plan <id>` without `--run` SHALL keep
downloading the working copy as today.

#### Scenario: Forwarded start
- **WHEN** `OSQ_SERVER` names a test server and `osq plan 001 --run` runs
- **THEN** the server receives one forwarded command `plan` with args `["001"]` and option `run` true, and no working copy is written under `~/.osq/remote/`

### Requirement: Manual edits configuration
The `vcs` block MAY carry `manualEdits`, either `'keep'` or `'block'`. Unset
SHALL mean `keep`, and a loaded config SHALL carry `manualEdits` only when the
block sets it. Any other value SHALL fail loading with `vcs.manualEdits must be
"keep" or "block"`. `validateVcsConfig` in `src/core/foundation/config-vcs.ts`
SHALL resolve it.

#### Scenario: Manual edits modes
- **WHEN** `osq.config.ts` sets the row's `vcs` block
- **THEN** loading gives the row's result

| vcs block | result |
| --- | --- |
| `{ enabled: false }` | `vcs` is `{ enabled: false }` |
| `{ enabled: false, manualEdits: 'keep' }` | `vcs.manualEdits` is `keep` |
| `{ enabled: false, manualEdits: 'block' }` | `vcs.manualEdits` is `block` |
| `{ enabled: false, manualEdits: 'never' }` | fails with `vcs.manualEdits must be "keep" or "block"` |

### Requirement: Manual command
`osq manual <comment> [paths...]` SHALL run `manualCommand` in
`src/cli/manual.ts`, which calls `keepManualEdits` for the project of the
working directory, prints each returned line to stdout, and exits zero; a
refusal SHALL print its message to stderr and exit one. Its description SHALL
be `keep uncommitted edits as a manual change with a comment`. It SHALL run
locally whether or not `OSQ_SERVER` is set.

#### Scenario: Manual command keeps edits
- **WHEN** a git project with `vcs.enabled` has an edited tracked `osq.config.ts` and `osq manual "raise the verify timeout"` runs
- **THEN** it prints `Kept osq.config.ts as <short commit>` and exits zero

#### Scenario: Manual command refusal
- **WHEN** `osq manual "   "` runs in that project
- **THEN** it prints `osq manual needs a comment: osq manual "<why>"` on stderr and exits one

### Requirement: Autopilot configuration
`osq.config.ts` MAY hold an `autopilot` block whose only key is `enabled`, a
boolean that defaults to `false`. Without the block the loaded config SHALL
have no `autopilot` key. Any other key, a block that is not an object, or an
`enabled` that is not a boolean SHALL fail loading with the error the table
names.

#### Scenario: Autopilot values
- **WHEN** `defineConfig` receives this `autopilot` value
- **THEN** the loaded config's `autopilot` is this result, or loading throws this error

| value | result |
| --- | --- |
| absent | no `autopilot` key |
| `{}` | `{ enabled: false }` |
| `{ enabled: true }` | `{ enabled: true }` |
| `{ enabled: false }` | `{ enabled: false }` |
| `{ enabled: 'yes' }` | error `autopilot.enabled must be a boolean` |
| `{ maxSteers: 2 }` | error `autopilot.maxSteers is not supported` |
| `true` | error `autopilot must be an object` |

### Requirement: Queue approve command
`osq queue approve` SHALL read the queue, write the queue approval record,
remove any autopilot stop record, and print
`Approved <n> queue items (<hash>)`. Without `autopilot.enabled` it SHALL then
print `Autopilot is off; set autopilot.enabled in osq.config.ts to run the queue`.
A queue it cannot read SHALL fail with `Queue error: <message>` and change no
file. With `OSQ_SERVER` set it SHALL refuse with the local-only line.

#### Scenario: Queue approved
- **WHEN** `osq queue approve` runs on a queue of two items with autopilot off
- **THEN** it prints `Approved 2 queue items (<hash>)` with the record's hash, then `Autopilot is off; set autopilot.enabled in osq.config.ts to run the queue`, and the record names both items

#### Scenario: Queue approve clears a stop
- **WHEN** `osq queue approve` runs with autopilot on while an autopilot stop record exists
- **THEN** the stop record is gone and the output has no `Autopilot is off` line

#### Scenario: Unreadable queue is not approved
- **WHEN** `osq queue approve` runs on a queue whose item has no `Depends on:` line
- **THEN** it fails with a message starting `Queue error: ` and neither record file changes

#### Scenario: Queue approve against a server
- **WHEN** the program forwarded to a server runs `osq queue approve`
- **THEN** it fails with `osq queue approve runs only locally; unset OSQ_SERVER to run it here, or run it on the server` and writes nothing

### Requirement: Autopilot commands
The watcher SHALL get autopilot's commands from the CLI as the command
functions themselves: `planNext` runs `osq plan --next`, `plan` runs
`osq plan <id> --run`, `approve` runs `osq approve <id>` with no override flag,
and `land` runs `osq land <id>`. Each throws what its command throws, and
their output is not printed. `osq watch` SHALL pass them to the watcher in
every mode.

#### Scenario: Autopilot runs the command functions
- **WHEN** the watcher runs an approved queue of three items with autopilot on and the commands `createAutopilotCommands` builds
- **THEN** each item's change was created with the item's `queue_item` and `queue_hash` on its brief, holds a `.run/plan-run.md` with outcome `ready`, and landed as one commit on the default branch whose subject starts `osq: <id> `

### Requirement: Rust guide for agents
AGENTS.md SHALL hold a hand-written `## Rust crates` section, outside every
managed block and before the project rules block, and its Layout block SHALL
list `crates/`. The section SHALL name the governing ADRs, the layer order,
the doc and tag rules, where tests go, the verify script and that `OSQ_CHANGE`
names the change's folder to it, that verify fails on a missed mutant in the
changed lines and how to check a file by hand, and how to write a corpus test.
Before its Layout, AGENTS.md SHALL say that `osq` is the Rust program and
`osq-ts` the TypeScript one, and how to install them and go back; its Verify
section SHALL give the verify command of each language.

#### Scenario: Rust guide names how to work in crates
- **WHEN** AGENTS.md's `## Rust crates` section is read
- **THEN** it contains every term below:

| Term |
|---|
| `ADRs 022 to 026` |
| `src/` |
| `apps`, then `features`, then `kernel`, then `core` |
| `Implements: <capability>/<requirement>` |
| `Covers: <capability>/<scenario>` |
| `#[cfg(test)]` |
| `[workspace.lints]` |
| `cargo fmt --all` |
| `sh scripts/verify-rust.sh` |
| `OSQ_CHANGE=openspec/changes/<id>-<slug>` |
| `OSQ_DIFF` |
| `missed mutant` |
| `cargo mutants -p <package> -f <file>` |
| `tests/<name>_corpus.rs` |
| `#[ignore = "corpus test: <reason>"]` |

#### Scenario: Rust guide sits outside the managed blocks
- **WHEN** AGENTS.md is read
- **THEN** the `## Rust crates` heading comes before `<!-- OSQ:RULES:START -->`, the Layout code block holds a line starting `crates/`, `checkProjectRules` reports nothing, and `CLAUDE.md` is still a symlink to AGENTS.md

#### Scenario: Guide names both programs
- **WHEN** AGENTS.md is read
- **THEN** the text before `## Layout` contains `` `osq` on PATH here is the Rust program ``, `` `osq-ts` ``, `sh scripts/install-osq.sh` and `sh scripts/install-osq.sh --back`, and the text from `## Verify` to `## Rust crates` contains `sh scripts/verify-rust.sh` and `pnpm verify`

### Requirement: osq's own change concurrency
osq's own `osq.config.ts` SHALL set `maxConcurrency` to 3, so the watcher runs
up to three independent approved changes of osq itself at once, as
watcher-and-harness "Parallel change lanes" describes.

#### Scenario: Own change concurrency
- **WHEN** `loadConfig` reads osq's own repository
- **THEN** its `maxConcurrency` is 3

### Requirement: Plan refuses before writing
`osq plan <name>` SHALL create a new change folder only after it has read the
brief. Before that read it SHALL refuse a finished change as "Planning a change
that needs steering" defines, then refuse an all-digit `<name>` that matches no
active, archived or rejected change with the message the scenario gives. Every
refusal and every brief read error SHALL leave the changes directory as it was.

#### Scenario: Plan with a brief it cannot read
- **WHEN** a human runs `osq plan order-flow` in a project with no change named `order-flow`, with the row's brief input
- **THEN** the command fails with the row's message and the changes directory holds the same folders as before:

| Brief input | Message |
|---|---|
| `--brief` naming a file that does not exist | the `ENOENT` error of reading that file |
| no `--brief`, and neither `VISUAL` nor `EDITOR` set | `No brief provided. Specify --brief <file> or set $EDITOR.` |

#### Scenario: Plan a number that names no change
- **WHEN** a human runs `osq plan 307 --brief <file>` with a readable brief in a project with no change numbered 307 in any location
- **THEN** the command fails with `osq plan 307 names no change, and a number is not a name for a new change. Plan the next queue item with osq plan --next, or start a change with osq plan <name> --brief <file> and a descriptive name.` and the changes directory holds the same folders as before

### Requirement: Projects on a database
The TypeScript osq reads and writes only files. In a project whose `osq.toml` has
a `[state]` table with `database`, every command that runs there SHALL fail before
it does anything, with `this project's state is in a database, which the TypeScript osq
cannot read; use the Rust osq`. A command that `OSQ_SERVER` sends to a server goes
on as before.

#### Scenario: A project on a database
- **WHEN** a test runs `osq`, `osq status` and `osq new a-change` in a project with a database, and checks projects with no `osq.toml`, no `[state]` table, one without `database`, and one where that line is a comment
- **THEN** the commands fail with the text above and write no file, and the other projects pass the check
