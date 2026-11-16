## MODIFIED Requirements

### Requirement: Command line result
`run_cli(features: &[Box<dyn Feature>], root: &Path, args: &[String]) ->
CliResult` in `osq-cli` SHALL run one command line, `args` without the
program name, and return its `stdout`, `stderr` and `code`, writing nothing.
No arguments, or `--json` alone, dispatch `inbox` with those arguments like
a named command. `--help` or `-h` first gives the top-level help and second
that command's help, both with code 0; anything else dispatches by its first
argument.

#### Scenario: Help from the features' data
- **WHEN** `run_cli` runs with two test features, `alpha` listing `one` with usage `<id>` and summary `does one`, then `beta` listing `two` with an empty usage and summary `does two`, and the row's arguments
- **THEN** it returns the row's stdout, an empty stderr and code 0:

| Arguments | Stdout |
|---|---|
| `--help` | `Usage: osq-rs <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `-h` | `Usage: osq-rs <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `one`, `--help` | `Usage: osq-rs one <id>\n\ndoes one\n` |
| `two`, `-h` | `Usage: osq-rs two\n\ndoes two\n` |

#### Scenario: Bare command line runs the inbox
- **WHEN** `run_cli` runs with one test feature listing `inbox`, whose `run` returns `Output::text` of the invocation's command, `:`, and its arguments joined by `,`, and the row's arguments
- **THEN** it returns the row's stdout, stderr and code:

| Arguments | Stdout | Stderr | Code |
|---|---|---|---|
| none | `inbox:` | empty | 0 |
| `--json` | `inbox:--json` | empty | 0 |
| `--json`, `x` | empty | `unknown command: --json\n` | 1 |

#### Scenario: Bare command line without an inbox
- **WHEN** `run_cli` runs with one test feature listing only `one`, and the row's arguments
- **THEN** it returns an empty stdout, the stderr `unknown command: inbox\n` and code 1, and calls no feature's `run`:

| Arguments |
|---|
| none |
| `--json` |

#### Scenario: Bare binary shows the inbox
- **WHEN** the built `osq-rs` binary runs in a copy of the crate's fixture project, made in a new folder under `CARGO_TARGET_TMPDIR`, with the row's arguments
- **THEN** its stdout equals the text `InboxFeature` returns from `run` for the command `inbox` with the same arguments in a second, fresh copy, its stderr is empty, and it exits 0:

| Arguments |
|---|
| none |
| `--json` |

### Requirement: CLI help
The top-level help SHALL be `Usage: osq-rs <command> [args]`, a blank line,
TypeScript's line `Run osq with no command first: it shows what needs you.`,
a blank line, `Commands:`, then per command in order: two spaces, the name,
` <usage>` when not empty, two spaces and the summary. A command's help
SHALL be `Usage: osq-rs <name>`, ` <usage>` when not empty, a blank line and
the summary. Every line ends with `\n`; command names and texts come from
`Command` data.

#### Scenario: Help lists every registered command
- **WHEN** `run_cli` runs with `features()` and the argument `--help`
- **THEN** stdout has one command line for each `Command` the registered features list, in registry and `commands()` order, and no other command line
