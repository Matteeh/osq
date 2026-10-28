## ADDED Requirements

### Requirement: CLI reference JSON
When `run_cli`'s arguments are exactly `--help` or `-h` followed by
`--json`, it SHALL return code 0, an empty stderr, and on stdout one JSON
object and `\n`: `version`, the `osq-cli` package version, and `commands`,
one object for each `Command` the features list, in registry and
`commands()` order. Each command object holds `name`, `summary`, `usage`,
`group` (its `CommandGroup`'s `title()`), `arguments`, a list of `{ "name",
"description" }`, and `options`, a list of `{ "term", "description" }`, in
the command's order. The text help and this document read the same
`Command` values, and nothing else.

#### Scenario: Reference JSON from the features' data
- **WHEN** `run_cli` runs with two test features, `alpha` listing `one` with usage `<id> [--json]`, summary `does one`, group `Everyday`, the argument `<id>` described `the change` and the option `--json` described `print JSON`, then `beta` listing `two` built with `Command::new("two", "does two", "")` alone, and the row's arguments
- **THEN** it returns code 0, an empty stderr, and a stdout that ends with `\n` and parses to `{"version":<osq-cli's version>,"commands":[{"name":"one","summary":"does one","usage":"<id> [--json]","group":"Everyday","arguments":[{"name":"<id>","description":"the change"}],"options":[{"term":"--json","description":"print JSON"}]},{"name":"two","summary":"does two","usage":"","group":"Other","arguments":[],"options":[]}]}`:

| Arguments |
|---|
| `--help`, `--json` |
| `-h`, `--json` |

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
