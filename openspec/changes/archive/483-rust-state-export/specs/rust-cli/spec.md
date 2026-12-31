# Spec Delta: rust-cli

## MODIFIED Requirements

### Requirement: Feature registry
`features()` in `osq-cli` SHALL return one `Box<dyn Feature>` for every
feature crate that implements `Feature`, and two for the server crate, in
this order: `PlanFeature`,
`ApproveFeature`, `RunFeature`, `ArchiveFeature`, `LandFeature`,
`InboxFeature`, `ReportFeature`, `ShowFeature`, `LintFeature`,
`DoctorFeature`, `RetryFeature`, `ManualFeature`, `InitFeature`,
`WatchFeature`, `ServeFeature`, `McpFeature`, `CapabilityFeature`,
`DocsFeature` and `ExportFeature`, each built with `new()` where its crate offers one, and
`WatchFeature`, `ServeFeature` and `McpFeature` with `new(features)`, so the loop's
lanes and the server's calls build their features from this same registry. The registry is the one
list of features; help and dispatch read only it; a crate with no `Feature`
is not in it.

#### Scenario: Registered features
- **WHEN** a test reads `features()`
- **THEN** their names are `plan`, `approve`, `run`, `archive`, `land`, `inbox`, `report`, `show`, `lint`, `doctor`, `retry`, `manual`, `init`, `watch`, `serve`, `mcp`, `capability`, `docs` and `export`, in that order

#### Scenario: Run through the registry
- **WHEN** `run_cli` runs with `features()`, a new empty folder under `CARGO_TARGET_TMPDIR` as the root, and the row's arguments
- **THEN** it returns an empty stdout, the row's stderr with `<root>` standing for the root, and code 1, and the root is still empty:

| Arguments | Stderr |
|---|---|
| `run`, `1` | `usage of run: expected <id> <task>\n` |
| `run`, `1`, `1` | `run failed: no change matches "1"; give the change's number, such as 7 or 007, or its full folder name\n` |
| `init`, `--force` | `usage of init: expected [--refresh-schema]\n` |
| `watch`, `--once` | `usage of watch: expected [--background \| --stop]\n` |
| `watch` | `watch failed: no openspec folder in <root>; run osq init first\n` |
| `serve`, `--open` | `usage of serve: expected [--port <port>]\n` |
| `serve` | `serve failed: no openspec folder in <root>; run osq init first\n` |
| `mcp`, `--root` | `usage of mcp: expected [--cwd <dir>]\n` |
| `mcp` | `mcp failed: no openspec folder in <root>; run osq init first\n` |
| `capability`, `move` | `usage of capability: expected rename <old> <new> --change <id> \| split <old> --map <file> --change <id>\n` |

### Requirement: CLI reference table
The registered features' commands SHALL carry the group, arguments and
options of the table below, each with a non-empty description: TypeScript's
`osq <command> --help` text for the same argument or option, and for one
TypeScript lacks a description in the same style. The `--` words of each
command's option terms SHALL be exactly the distinct `--` words of its
usage, and each argument name SHALL appear in its usage, so the help and
the reference cannot disagree. Each option SHALL be one its command
accepts: run on a fresh empty root with the arguments of the second table,
the command gives no `Usage` error.

#### Scenario: Reference data of every command
- **WHEN** a test reads the commands of `features()`
- **THEN** they are exactly these, in this order, each with the row's group, arguments and options in order, every argument and option with a non-empty description, and the option and argument words found in its usage as the requirement says:

| Command | Group | Arguments | Options |
|---|---|---|---|
| `queue` | Plumbing | none | none |
| `plan` | Everyday | `<id>`, `<name>` | `--next [<slug>]`, `--replan`, `-p, --print`, `--brief <file>` |
| `approve` | Everyday | `<id>` | `--base-ok`, `--ignore-dirty` |
| `reject` | Everyday | `<id>` | `--reason <text>` |
| `run` | Plumbing | `<id>`, `<task>` | none |
| `archive` | Plumbing | `<change>` | none |
| `land` | Everyday | `<id>` | none |
| `sync` | Plumbing | `<id>` | none |
| `message` | Plumbing | `<id>` | none |
| `inbox` | Everyday | none | `--json` |
| `report` | Inspection | none | `--json` |
| `query` | Inspection | `[select]` | `--json` |
| `show` | Inspection | `<id>` | `--json` |
| `spec` | Inspection | `[capability]`, `[requirement]` | none |
| `status` | Inspection | none | none |
| `lint` | Plumbing | `[ids...]` | `--json`, `--repository` |
| `doctor` | Inspection | none | none |
| `retry` | Everyday | `<id>`, `<task\|change>` | none |
| `manual` | Everyday | `<comment>`, `[paths...]` | none |
| `init` | Setup and running | none | `--refresh-schema` |
| `watch` | Setup and running | none | `--background`, `--stop` |
| `serve` | Setup and running | none | `--port <port>` |
| `mcp` | Setup and running | none | `--cwd <dir>` |
| `capability` | Plumbing | `<old>`, `<new>` | `--change <id>`, `--map <file>` |
| `export` | Setup and running | `<folder>` | none |

#### Scenario: Every listed option is accepted
- **WHEN** `run_cli` runs with `features()`, a new empty folder under `CARGO_TARGET_TMPDIR` as the root, and the row's arguments
- **THEN** its stderr does not start with `usage of `, and the rows name every option term of the first table at least once:

| Arguments |
|---|
| `plan`, `--next` |
| `plan`, `--next`, `x`, `--replan` |
| `plan`, `1`, `--print` |
| `plan`, `1`, `-p` |
| `plan`, `x`, `--brief`, `b.md` |
| `approve`, `1`, `--base-ok` |
| `approve`, `1`, `--ignore-dirty` |
| `reject`, `1`, `--reason`, `why` |
| `inbox`, `--json` |
| `report`, `--json` |
| `query`, `--json`, `SELECT 1` |
| `show`, `--json`, `1` |
| `lint`, `--json` |
| `lint`, `--repository` |
| `init`, `--refresh-schema` |
| `watch`, `--background` |
| `watch`, `--stop` |
| `serve`, `--port`, `0` |
| `mcp`, `--cwd`, `.` |
| `capability`, `rename`, `a`, `b`, `--change`, `1` |
| `capability`, `split`, `a`, `--map`, `m.yml`, `--change`, `1` |

### Requirement: Command access
Every command of `features()` SHALL have the access and the local arguments of
its row, so what a server runs for another machine is decided in one table.

#### Scenario: Access of every command
- **WHEN** a test reads the commands of `features()`
- **THEN** they are exactly these, in this order:

| Command | Access | Local arguments |
|---|---|---|
| `queue` | `Read` | `approve`, `--autopilot` |
| `plan` | `Plan` | `--brief` |
| `approve`, `reject` | `Human` | none |
| `run`, `archive` | `Local` | none |
| `land`, `sync` | `Human` | none |
| `message`, `inbox`, `report`, `query`, `show`, `spec`, `status` | `Read` | none |
| `lint` | `Plan` | none |
| `doctor` | `Local` | none |
| `retry` | `Human` | none |
| `manual`, `init`, `watch`, `server`, `serve`, `mcp`, `capability`, `export` | `Local` | none |
