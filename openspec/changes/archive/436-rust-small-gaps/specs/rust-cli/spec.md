## MODIFIED Requirements

### Requirement: Command line result
`run_cli(features: &[Box<dyn Feature>], root: &Path, args: &[String]) ->
CliResult` in `osq-cli` SHALL run one command line, `args` without the
program name, and return its `stdout`, `stderr` and `code`, writing nothing.
No arguments, or `--json` alone, dispatch `inbox` with those arguments like
a named command. `help`, `--help` or `-h` first gives the top-level help, and
`--help` or `-h` second gives that command's help, both with code 0.
`--version` or `-V` first gives the `osq-cli` package version and `\n` with
code 0. Anything else dispatches by its first argument. Every crate takes its
version from `[workspace.package]` in the workspace's `Cargo.toml`, so the
version osq prints is the one its commits, its `started` events and the
watcher's record hold.

#### Scenario: Help from the features' data
- **WHEN** `run_cli` runs with two test features, `alpha` listing `one` with usage `<id>` and summary `does one`, then `beta` listing `two` with an empty usage and summary `does two`, and the row's arguments
- **THEN** it returns the row's stdout, an empty stderr and code 0:

| Arguments | Stdout |
|---|---|
| `--help` | `Usage: osq <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `-h` | `Usage: osq <command> [args]\n\nRun osq with no command first: it shows what needs you.\n\nCommands:\n  one <id>  does one\n  two  does two\n` |
| `one`, `--help` | `Usage: osq one <id>\n\ndoes one\n` |
| `two`, `-h` | `Usage: osq two\n\ndoes two\n` |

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
- **WHEN** the built `osq` binary runs in a copy of the crate's fixture project, made in a new folder under `CARGO_TARGET_TMPDIR`, with the row's arguments
- **THEN** its stdout equals the text `InboxFeature` returns from `run` for the command `inbox` with the same arguments in a second, fresh copy, its stderr is empty, and it exits 0:

| Arguments |
|---|
| none |
| `--json` |

#### Scenario: Version and help words
- **WHEN** `run_cli` runs with the two test features of "Help from the features' data" and the row's arguments
- **THEN** it returns the row's stdout, stderr and code, where `<version>` is `osq-cli`'s package version, which is not `0.0.0`, and `<help>` is the stdout `--help` gives:

| Arguments | Stdout | Stderr | Code |
|---|---|---|---|
| `--version` | `<version>\n` | empty | 0 |
| `-V` | `<version>\n` | empty | 0 |
| `help` | `<help>` | empty | 0 |
| `version` | empty | `unknown command: version\n` | 1 |

### Requirement: CLI reference JSON
When `run_cli`'s arguments are exactly `--help`, `-h` or `help` followed by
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
| `help`, `--json` |
