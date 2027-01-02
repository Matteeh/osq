# Spec Delta: rust-cli

## MODIFIED Requirements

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
| `import` | Setup and running | none | none |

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
| `manual`, `init`, `watch`, `server`, `serve`, `mcp`, `capability`, `export`, `import` | `Local` | none |
