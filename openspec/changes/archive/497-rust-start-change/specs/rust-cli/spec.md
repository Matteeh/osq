# rust-cli

## MODIFIED Requirements

### Requirement: Served operations
`osq serve` SHALL answer with the operations of the features in `features()`
and with no other list, so a feature that offers one is served without a
change to the server. An operation's name SHALL be used once in the
registry, and each operation that has a path SHALL be one a visitor may use, or one that
writes as rust-server "Writing operations" says.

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
| `start_change` | `Plan` | `new-change` |
| `talk` | `Read` | `changes/{change}/talk` |
| `inbox` | `Read` | `inbox` |
| `report` | `Read` | `report` |
| `steps` | `Read` | `steps` |
| `change` | `Read` | `changes/{change}` |
| `graph` | `Read` | `graph` |
| `actions` | `Read` | none |
| `setup` | `Read` | `setup` |
| `docs` | `Read` | `docs` |
| `links` | `Read` | `links` |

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

### Requirement: Registry tools
The tools of the features in `features()` SHALL be exactly those of the
table below, with the names and descriptions TypeScript's `osq mcp` gives
those it has, each input with a description. No tool SHALL approve, land, reject or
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
| `start_change` | `title`, `brief` | no |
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
