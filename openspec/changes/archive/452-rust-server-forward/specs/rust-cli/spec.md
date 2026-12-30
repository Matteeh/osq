# Spec Delta: rust-cli

## MODIFIED Requirements

### Requirement: Served operations
`osq serve` SHALL answer with the operations of the features in `features()`
and with no other list, so a feature that offers one is served without a
change to the server. An operation's name SHALL be used once in the
registry, and each operation that has a path SHALL be one a visitor may use.

#### Scenario: Operations of the registry
- **WHEN** a test reads the operations of `features()`
- **THEN** they are exactly these, no name twice:

| Operation | Access | Path |
|---|---|---|
| `list_files` | `Read` | none |
| `read_file` | `Read` | none |
| `write_file` | `Plan` | none |
| `edit_file` | `Plan` | none |
| `delete_file` | `Plan` | none |
| `read_files` | `Read` | none |
| `replace_files` | `Plan` | none |
| `inbox` | `Read` | `inbox` |
| `report` | `Read` | `report` |
| `change` | `Read` | `changes/{change}` |
| `graph` | `Read` | `graph` |
| `actions` | `Read` | none |
| `docs` | `Read` | `docs` |

#### Scenario: The served inbox
- **WHEN** the built binary runs `serve --port 0` in a project folder named `box` whose change `001-first` waits for approval, with a home of its own, and a client reads the address it prints and gets `/p/box/api/inbox`
- **THEN** the answer is 200 with the document that the binary's `--json` prints right after in the same folder and home, and the change `001` is in its `needsYou`

#### Scenario: The served change
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/changes/1` and `/p/box/api/changes/099`
- **THEN** the first answer is 200 with the document of `001-first`, whose next step is `ready-for-approval`, and the second is 404 with `{"error":"Change \"099\" was not found"}`

#### Scenario: The served report
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/report`
- **THEN** the answer is 200 with a report of 1 active change

#### Scenario: The served graph
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/graph`
- **THEN** the answer is 200 with a graph whose first change is `001-first`

#### Scenario: The served docs
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/docs`
- **THEN** the answer is 200 with a document whose `capabilities` is an empty list

#### Scenario: A served tap
- **WHEN** the built binary serves the project of "The served inbox", a client gets `/p/box/api/actions/1`, and then posts `{"verb":"reject","reason":"not now"}` there as osq's own page does, with the token it got
- **THEN** the first answer lists `approve` as the only action, the second is 200 with `exitCode` 0, and the change is in `rejected/` with that reason in its record

### Requirement: CLI entry point
The `osq` binary's `main` SHALL call `run_cli` with `features()`, the process's current directory as the root and the process's arguments after
the program name, or, when `OSQ_SERVER` names a server, "Remote command line"
with the folder `HOME` names, write the result's stdout and stderr to the process's
stdout and stderr, and exit with its code. An argument that is not valid
UTF-8, a current directory that cannot be read, or an `OSQ_SERVER` that rust-remote
"Server address" refuses, SHALL print a one-line
error to stderr and exit 1.

#### Scenario: Binary exit code
- **WHEN** the built `osq` binary runs with the argument `nope`
- **THEN** it exits 1 with stderr `unknown command: nope\n`

## ADDED Requirements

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
| `manual`, `init`, `watch`, `serve`, `mcp`, `capability` | `Local` | none |

### Requirement: Remote command line
`run_cli_on(features, server, home, args) -> CliResult` SHALL run one command
line on the server through rust-remote "Remote command", and give what it
printed. It reads the line as "Command line result" does. Help, the version and
the reference document come from this program, and so does the refusal of a name
no feature lists. An error of rust-remote SHALL be one line on stderr with the
code 1. A project's own folder is not needed, and nothing of it is read.

#### Scenario: Same output from another machine
- **WHEN** a server over a dispatch `as_server()` runs over `features()` and a project, and the built binary runs in an empty folder with `OSQ_SERVER` naming it and the row's arguments
- **THEN** its stdout, stderr and exit code are those of `run_cli` in the project itself:

| Arguments |
|---|
| none |
| `--json` |
| `status` |
| `show`, `1` |
| `show`, `404` |
| `spec`, `demo` |
| `queue` |
| `query`, `SELECT 1 AS one` |
| `approve` |

#### Scenario: Plan from another machine
- **WHEN** the binary there runs `plan 1`, someone adds a delta to the copy and deletes its `brief.md`, and the binary runs `lint 001-sum`
- **THEN** the first prints the handoff with the copy's path and no path of the server, and the copy holds the server's `plan-prompt.md`; after the second, the server's change has the delta and no `brief.md`, and its output is that of `lint` in the project itself

#### Scenario: Local command with a server
- **WHEN** the binary there runs the row's arguments
- **THEN** it prints nothing on stdout, the row's text on stderr, and exits 1, and `plan --help` prints the help of `plan`:

| Arguments | Stderr |
|---|---|
| `watch`, `serve` or `mcp` | `osq <command> runs only locally; unset OSQ_SERVER to run it here, or run it on the server` |
| `queue`, `approve` | `osq queue approve` and the same |
| `plan`, `x`, `--brief`, `b.md` | `osq plan --brief` and the same |
| `nope` | `unknown command: nope` |

#### Scenario: Server values
- **WHEN** the binary runs `spec demo` in the project with `OSQ_SERVER` as one space, and as `box`
- **THEN** the first runs there and exits 0, and the second exits 1 with `osq: OSQ_SERVER must look like https://<host>/p/<project>/: box`
