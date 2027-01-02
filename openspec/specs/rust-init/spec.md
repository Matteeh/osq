# rust-init Specification

## Purpose
The init feature scaffolds a project for osq: its OpenSpec folders, its config, its decisions folder and the managed blocks of its agent files, as TypeScript's `osq init` does, writing `osq.toml` in place of `osq.config.ts` (ADR 025, ADR 029). It holds the feature's logic and its command, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/init/** -->
The rust-init capability SHALL own the `osq-feature-init` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Init crate ownership
- **WHEN** file ownership is resolved for the init feature
- **THEN** system maps `crates/features/init/**` to rust-init

### Requirement: Init command
`InitFeature` in `osq-feature-init` SHALL implement core's `Feature` with
the name `init` and one command, `init`, whose summary is
`scaffold osq folders and configuration` and whose usage is
`[--refresh-schema]`. `InitFeature::new()` SHALL equal
`InitFeature::default()`. `run` SHALL take no argument, or `--refresh-schema`
once; with any other argument list it SHALL fail with
`FeatureError::usage("init", "expected [--refresh-schema]")` before it
reads or writes anything, and for another command with
`FeatureError::unknown_command`. It SHALL scaffold the invocation's root,
reading `osq.toml` there through the config kernel's `load_config`; a
config error SHALL fail with `FeatureError::failed("init", <the error's
text>)` and write nothing. Any write that fails SHALL fail with
`FeatureError::failed("init", "Cannot write <path>: <error>")`.

#### Scenario: Init feature commands
- **WHEN** a test reads `InitFeature::new()`'s name and commands
- **THEN** the name is `init` and the commands are one `Command` named `init` with the summary `scaffold osq folders and configuration` and the usage `[--refresh-schema]`

#### Scenario: Init argument errors
- **WHEN** `InitFeature::new()` runs `init` with the row's arguments on a new empty scratch folder
- **THEN** it fails with a `Usage` error displayed `usage of init: expected [--refresh-schema]`, and the folder is still empty:

| Arguments |
|---|
| `--force` |
| `--refresh-schema`, `--refresh-schema` |
| `x` |

#### Scenario: Init with a bad config
- **WHEN** `InitFeature::new()` runs `init` on a scratch folder holding only `osq.toml` with `maxConcurrency = 0`
- **THEN** it fails with a `Failed` error for the command `init` whose message is `maxConcurrency must be a positive integer`, and the folder holds only `osq.toml`

### Requirement: Init scaffold
`init` SHALL do what TypeScript's `scaffoldProject` in
`src/core/foundation/init.ts` does under the loaded config, in its order,
with these differences only: the config file is `osq.toml`, written from
the text "Init config file" and "Init git settings" give, where TypeScript writes `osq.config.ts`;
no `.env.example` is written, because no Rust command reads a `.env` file;
"Init opencode agents" is done after step 5's plan command; the output ends with what to do next;
the decisions folder is `decisions`; and the traceability scope comes from
rust-config's `TraceabilityConfig::scope()`.

1. Each of `openspec`, `openspec/schemas`, `openspec/schemas/osq`,
   `openspec/schemas/osq/templates`, `openspec/specs`, `openspec/changes`
   and `openspec/changes/archive` that does not exist is made and listed as
   created.
2. `osq.toml` is written when missing, and listed as created, or else listed
   as existing.
3. `openspec/config.yaml`, `openspec/schemas/osq/schema.yaml`,
   `openspec/schemas/osq/README.md` and the three files under
   `openspec/schemas/osq/templates/` (`proposal.md`, `spec.md`, `tasks.md`)
   are written from the repository's `templates/` folder, the one copy
   cli-foundation owns, embedded in the binary at build time. A missing file
   is created; an existing one is listed as existing, or, with
   `--refresh-schema`, as current when its bytes equal the template's, and
   otherwise overwritten and listed as refreshed.
4. `decisions/README.md` is written as in step 3 without refresh. Then
   `decisions/000-how-this-project-is-built.md` is written the same way,
   unless it is missing and `decisions/` holds another file ending in `.md`
   that is neither `README.md` nor that starter.
5. The managed blocks, through rust-core "Managed blocks": `AGENTS.md`
   gets `AGENTS_BLOCK` through `replace_managed_block`, or `managed_file`
   with the title `AGENTS` when missing; then its project rules block
   through `apply_rules_block` with rust-specs `render_rules_block` of
   rust-specs `read_decisions` with the folders `decisions` and `openspec`,
   written only when the text changes, and not created when the file is
   missing and no block is due; then `.gitattributes` through
   `apply_gitattributes_block`, written only when it gives a text; then
   `PLANNER.md` with `PLANNER_BLOCK` and the title
   `Planning a change for osq`, and `.claude/commands/osq-plan.md` with
   `CLAUDE_PLAN_COMMAND` and the title `Plan a change with osq`, both as
   `AGENTS.md` is; then the traceability block of `AGENTS.md` and of
   `PLANNER.md` through `traceability_block` and
   `apply_traceability_block`, with no block when the scope is `None`,
   each written only when the text changes and not created when missing
   with no block due. `.claude/commands/osq-plan.md` is listed as existing
   when it existed before this step, and as created otherwise.

The output SHALL be TypeScript's `initCommand` text: `  created  <dir>/`
per created folder, `  created  <file>` per created file,
`  exists   <file>` per existing file, `  refreshed <file>` per refreshed
file and `  current   <file>` per current file, each list in the order the
steps above give it and each line followed by a newline; then
`  updated  AGENTS.md (refreshed managed block)\n`, always; then
`  updated  AGENTS.md (project rules)\n` when the rules block changed
`AGENTS.md`; then `  updated  .gitattributes (line endings)\n` when
`.gitattributes` was written; then `\nosq initialized successfully.\n` and these lines, each followed by a newline:

```

Next:
1. In osq.toml, name who plans and who builds: [planner] and [executor].
2. Run osq init again when one of them is opencode, then osq doctor.
3. Commit the new files, run osq server start and open the address it prints.
```

Paths are relative to the root and written with `/`.

#### Scenario: Init equals TypeScript's
- **WHEN** a test runs each case of `crates/features/init/tests/fixtures/golden/cases.json`, a copy of `openspec/changes/349-rust-init-command/golden/`, on a new empty scratch folder: it writes the case's `files`, and its `toml` to `osq.toml` when it has one, then for each run writes the run's `before` files and runs `InitFeature::new()` with `init` and the run's arguments
- **THEN** each run gives an `Output` whose text is the case's golden `run <n>:` section followed by `\n`, and the folder's tree equals the golden's `tree:` section, where the file `osq.toml` holds the case's `toml`, or, without one, the text "Init config file" gives; the goldens were printed by `print-goldens.mjs.txt` from TypeScript's `dist`, and then changed by hand where this requirement differs from it

### Requirement: Init config file
The `osq.toml` that `init` writes SHALL be the committed text
`crates/features/init/src/osq.toml`, with the lines "Init git settings" changes
in a git repository. Each of its lines is one of:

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

### Requirement: Init server settings
The `osq.toml` that `init` writes SHALL hold the server's settings after the
retry settings, in the form "Init config file" gives every table: a note, then rust-config
"Serve settings" keys commented out with their defaults.

#### Scenario: Config template lists the server
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [serve]` up to the next empty line or the end of the file
- **THEN** they are `# [serve]`, `# port = 4173`, `# allowedHosts = []`, `# maxCalls = 8` and `# eventDebounceMs = 100`, in that order, they come after the line `# [retry]`, and the line just before them is `## [serve] is the server osq serve starts: its loopback port, the host names it answers to besides loopback, such as "box.example.ts.net", how many calls run at once, and how many milliseconds of file changes make one event for the browser.`

### Requirement: Init notice settings
The `osq.toml` that `init` writes SHALL end with the notice settings, in the
form "Init config file" gives every table: a note, then rust-config "Notice
settings" keys commented out with their defaults.

#### Scenario: Config template lists the notices
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [notices]` up to the next empty line or the end of the file
- **THEN** they are `# [notices]`, `# maxShown = 5`, `# maxTasks = 6`, `# maxResolvedFiles = 15`, `# quickTasks = 2`, `# quickRequirements = 3`, `# wideUses = 10` and `# rulePaths = []`, in that order, they come after the line `# [serve]`, and the line just before them is `## [notices] says when osq approve and the change page point at a plan before you approve it: how many notices lead, how many tasks or files are many, what a plan that needs only a quick look may hold, how many parts make a part widely used, and which paths besides osq's own rule files hold rules.`

### Requirement: Init git settings
In a root that holds `.git`, the `osq.toml` that `init` writes SHALL have git
on, because the server lands changes and starts planners through git: its lines
`# [vcs]` and `# enabled = false` are `[vcs]`, `enabled = true` and
`author = "osq <osq@noreply.invalid>"` instead. An `osq.toml` that exists is not
changed.

#### Scenario: Init in a git repository
- **WHEN** `init` runs in an empty folder, and in one that holds the folder `.git`
- **THEN** git is off in the first project's config; in the second it is on with the author `osq <osq@noreply.invalid>`, and only those three lines of its `osq.toml` are not in the committed text

### Requirement: Init opencode agents
When `osq.toml` names `opencode` for `[executor]` or `[planner]`, `init` SHALL
write the two agents that opencode runs for osq, and list each as created or
existing: `.opencode/agent/osq-coder.md`, TypeScript's
`OPENCODE_AGENT_TEMPLATE` with rust-core's `AGENTS_BLOCK`, and
`.opencode/agent/osq-planner.md`, its `OPENCODE_PLANNER_AGENT_TEMPLATE`. The
first denies git, downloads and `sudo`, and the second every command but
`osq lint` and `osq spec`. Of an agent that exists, only the managed block SHALL
change, so a person's own rules stay.

#### Scenario: Init for opencode
- **WHEN** `init` runs with no `osq.toml`, with one whose executor is `opencode`, and with one whose planner is
- **THEN** the first writes no `.opencode`, and the other two list both agents as created; the agent for tasks starts with its settings, denies `git *` and ends with the managed block, and the agent for plans denies `*` and allows `osq lint*`

#### Scenario: Init keeps an agent's own rules
- **WHEN** `init` runs with the executor `opencode` in a project whose agent for tasks has its own settings and an old managed block, and whose agent for plans is another text
- **THEN** both are listed as existing, the first has its own settings and the current block, and the second is not changed
