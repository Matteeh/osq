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

### Requirement: CLI help
The top-level help SHALL be `Usage: osq <command> [args]`, a blank line,
TypeScript's line `Run osq with no command first: it shows what needs you.`,
a blank line, `Commands:`, then per command in order: two spaces, the name,
` <usage>` when not empty, two spaces and the summary. A command's help
SHALL be `Usage: osq <name>`, ` <usage>` when not empty, a blank line and
the summary. Every line ends with `\n`; command names and texts come from
`Command` data.

#### Scenario: Help lists every registered command
- **WHEN** `run_cli` runs with `features()` and the argument `--help`
- **THEN** stdout has one command line for each `Command` the registered features list, in registry and `commands()` order, and no other command line

### Requirement: Command dispatch
`run_cli` SHALL run a command only through rust-loop `run_command`, with
`Invocation::new(root, name, <the other arguments>)`, so its events are
delivered as ADR 030 says. An `Output` gives its `text` on stdout and its
`code`. A `FeatureError` gives its display and `\n` on stderr and code 1. A name
no feature lists gives `unknown command: <name>\n` on stderr and code 1 and
calls no feature. After any error, each delivery warning then adds its text
and `\n` on stderr and leaves the code as it is, and each `ReactionFailure`
then adds its display and `\n` on stderr and makes the code 1, whichever
change it names. A stream with nothing to show is empty.

#### Scenario: Commands through the binary
- **WHEN** the built `osq` binary runs in a copy of the crate's fixture project, made in a new folder under `CARGO_TARGET_TMPDIR`, with the row's arguments
- **THEN** its stdout equals the text the row's feature returns from `run` with the same invocation in a second, fresh copy, its stderr is empty, and it exits 0:

| Arguments | Feature |
|---|---|
| `inbox` | `InboxFeature` |
| `queue` | `PlanFeature` |
| `query`, `SELECT 1 AS one` | `ReportFeature` |

#### Scenario: Feature error through the binary
- **WHEN** the built `osq` binary runs in such a copy with the arguments `inbox` and `extra`
- **THEN** its stdout is empty, its stderr is `usage of inbox: takes no arguments\n`, and it exits 1

#### Scenario: Unknown command
- **WHEN** `run_cli` runs with features that list no `nope` and the argument `nope`
- **THEN** it returns an empty stdout, the stderr `unknown command: nope\n` and code 1, and calls no feature's `run`

#### Scenario: First feature wins
- **WHEN** `run_cli` runs with two test features that both list `same`, the first returning `Output::text("first")` and the second `Output::text("second")`, and the argument `same`
- **THEN** stdout is `first`, and the second feature's `run` is not called

#### Scenario: Output code through run_cli
- **WHEN** `run_cli` runs with one test feature listing `check`, whose `run` returns the row's output, and the argument `check`
- **THEN** it returns the row's stdout and code and an empty stderr:

| Output | Stdout | Code |
|---|---|---|
| `Output::text("fine\n")` | `fine\n` | 0 |
| `Output::with_code("bad\n", 1)` | `bad\n` | 1 |
| `Output::with_code("odd\n", 3)` | `odd\n` | 3 |

#### Scenario: Reaction failure through the CLI
- **WHEN** `run_cli` runs the argument `make` on a scratch root holding an active change `001-a`, with a test feature `make` whose `run` appends a `rejected` line to `001-a`'s `.run/events/change.jsonl` and returns `Output::text("made")`, and a test feature `watch` reacting to `rejected` whose `react` returns `FeatureError::failed("watch", "no")`
- **THEN** stdout is `made`, stderr is `watch could not handle rejected for 001-a: watch failed: no\n`, and the code is 1

#### Scenario: Delivery warning through the CLI
- **WHEN** `run_cli` runs the argument `make` on a scratch root holding an active change `001-a`, with a test feature `make` whose `run` appends the line `not json` and `\n` to `001-a`'s `.run/events/change.jsonl` and returns `Output::text("made")`, and a test feature `watch` reacting to `rejected`
- **THEN** stdout is `made`, stderr is `watch passed over byte 0 of change.jsonl in 001-a: line is not one JSON object\n`, and the code is 0

### Requirement: CLI entry point
The `osq` binary's `main` SHALL call `run_cli` with `features()`, the
process's current directory as the root and the process's arguments after
the program name, write the result's stdout and stderr to the process's
stdout and stderr, and exit with its code. An argument that is not valid
UTF-8, or a current directory that cannot be read, SHALL print a one-line
error to stderr and exit 1.

#### Scenario: Binary exit code
- **WHEN** the built `osq` binary runs with the argument `nope`
- **THEN** it exits 1 with stderr `unknown command: nope\n`

### Requirement: Code ownership
<!-- source: crates/apps/cli/**, scripts/install-osq.sh, tests/install-osq-script.test.ts -->
The rust-cli capability SHALL own the `osq-cli` crate: its manifest, its
source, its tests and their fixtures, and the script that installs its binary
with that script's test.

#### Scenario: CLI crate ownership
- **WHEN** file ownership is resolved for the CLI app
- **THEN** system maps `crates/apps/cli/**`, `scripts/install-osq.sh` and `tests/install-osq-script.test.ts` to rust-cli

## ADDED Requirements

### Requirement: Install script
`scripts/install-osq.sh` SHALL put osq's two programs into the folder
`OSQ_BIN_DIR` names, by default `~/.local/bin`, which it makes when missing:
the Rust program, built with `cargo build --release --locked -p osq-cli`, and a
TypeScript one that runs this repository's `dist/cli/bin.js` with the
arguments it is given. With no argument `osq` SHALL be the Rust program and
`osq-ts` the TypeScript one, and `osq-rs` is removed. With `--back` `osq`
SHALL be the TypeScript program and `osq-rs` the Rust one, and `osq-ts` is
removed. `--update` SHALL build the Rust program again under the name it has:
`osq-rs` when that is installed, else `osq` when `osq-ts` is; with neither it
installs nothing, says so and exits 0. Any other argument prints
`usage: sh scripts/install-osq.sh [--back | --update]` to stderr and exits 2.

Each program SHALL be written beside its place and moved over what is there,
so a running program is not written to and a link is replaced rather than
followed. A failed build SHALL stop the script with the build's exit code
before any program is replaced or removed.

#### Scenario: Install puts Rust first
- **WHEN** the script runs with no argument in a scratch repository with a stand-in `cargo`, where `osq` in the folder is a link to another file
- **THEN** the folder holds `osq` and `osq-ts` only, `osq` runs the built Rust program and `osq-ts` the repository's `dist/cli/bin.js`, each with the arguments it was given, and the linked file is unchanged

#### Scenario: Way back to TypeScript
- **WHEN** the script runs with no argument, then with `--back`, then with no argument
- **THEN** after the second run `osq` is the TypeScript program, `osq-rs` the Rust one and nothing else is in the folder, and after the third `osq` is the Rust program again beside `osq-ts` only

#### Scenario: Update keeps the names
- **WHEN** the script runs with `--update` after the row's run
- **THEN** it exits 0, the folder holds the row's programs, and only the row's replaced ones are new files:

| Run before | Programs | Replaced |
|---|---|---|
| none | none | none |
| no argument | `osq`, `osq-ts` | `osq` |
| `--back` | `osq`, `osq-rs` | `osq-rs` |

#### Scenario: Install refuses
- **WHEN** the script runs with `--nope`, or with no argument, `--back` or `--update` when `cargo` exits 101
- **THEN** `--nope` exits 2 with the usage line and installs nothing, and each of the others exits 101 and leaves the installed programs as they were
