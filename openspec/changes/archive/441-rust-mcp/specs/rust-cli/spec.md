## ADDED Requirements

### Requirement: Registry tools
The tools of the features in `features()` SHALL be exactly those of the
table below, with the names and descriptions TypeScript's `osq mcp` gives
them, each input with a description. No tool SHALL approve, land, reject or
retry, and no command or operation with `Human` or `Local` SHALL be reached
as a tool, even by its name.

#### Scenario: Tools of the registry
- **WHEN** a test reads the tools of a `Dispatch` over `features()`
- **THEN** they are these, in this order, an input with `?` being optional:

| Tool | Inputs | Read only |
|---|---|---|
| `plan` | `change` | no |
| `list_files` | `change` | yes |
| `read_file` | `change`, `path` | yes |
| `write_file` | `change`, `path`, `text` | no |
| `edit_file` | `change`, `path`, `old_text`, `new_text` | no |
| `delete_file` | `change`, `path` | no |
| `query` | `select?` | yes |
| `spec` | `capability?`, `requirement?` | yes |
| `lint` | `change` | no |

#### Scenario: No tool decides for a human
- **WHEN** a test calls every command and operation of `features()` that is not in that table, by its name and as each kind of caller
- **THEN** each gives `UnknownOperation`, `approve`, `land`, `reject`, `retry`, `manual` and `watch` are among them, and every tool has the access `Read` or `Plan`

#### Scenario: Tools give what the command line prints
- **WHEN** the tools `spec`, `query`, `lint` and `plan` are called in a project, each once with inputs that work and `spec` and `plan` with ones that name nothing, and `run_cli` runs the same command
- **THEN** each tool's text is that stdout and stderr, and it failed exactly when the code is not 0

#### Scenario: A planning session
- **WHEN** the built `osq mcp` runs in a project whose change `001-demo` holds a `brief.md`, and gets, all before any answer, the handshake and calls of `plan`, `read_file` of `plan-prompt.md`, `write_file` and `read_file` of `tasks/1.md`, `write_file` of `../x.md` and `lint`, and stdin closes
- **THEN** every line on stdout is JSON, each request has one answer, the prompt and the task read back as written, `../x.md` fails and is not written, `lint` reports the unfinished plan, and the command ends with code 0

## MODIFIED Requirements

### Requirement: Feature registry
`features()` in `osq-cli` SHALL return one `Box<dyn Feature>` for every
feature crate that implements `Feature`, and two for the server crate, in
this order: `PlanFeature`,
`ApproveFeature`, `RunFeature`, `ArchiveFeature`, `LandFeature`,
`InboxFeature`, `ReportFeature`, `ShowFeature`, `LintFeature`,
`DoctorFeature`, `RetryFeature`, `ManualFeature`, `InitFeature`,
`WatchFeature`, `ServeFeature`, `McpFeature` and `CapabilityFeature`, each built with `new()` where its crate offers one, and
`WatchFeature`, `ServeFeature` and `McpFeature` with `new(features)`, so the loop's
lanes and the server's calls build their features from this same registry. The registry is the one
list of features; help and dispatch read only it; a crate with no `Feature`
is not in it.

#### Scenario: Registered features
- **WHEN** a test reads `features()`
- **THEN** their names are `plan`, `approve`, `run`, `archive`, `land`, `inbox`, `report`, `show`, `lint`, `doctor`, `retry`, `manual`, `init`, `watch`, `serve`, `mcp` and `capability`, in that order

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
| `inbox` | `Read` | `inbox` |
| `change` | `Read` | `changes/{change}` |

#### Scenario: The served inbox
- **WHEN** the built binary runs `serve --port 0` in a project folder named `box` whose change `001-first` waits for approval, with a home of its own, and a client reads the address it prints and gets `/p/box/api/inbox`
- **THEN** the answer is 200 with the document that the binary's `--json` prints right after in the same folder and home, and the change `001` is in its `needsYou`

#### Scenario: The served change
- **WHEN** the built binary serves the project of "The served inbox" and a client gets `/p/box/api/changes/1` and `/p/box/api/changes/099`
- **THEN** the first answer is 200 with the document of `001-first`, whose next step is `ready-for-approval`, and the second is 404 with `{"error":"Change \"099\" was not found"}`
