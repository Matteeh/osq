# Spec Delta: rust-cli

## MODIFIED Requirements

### Requirement: Feature registry
`features()` in `osq-cli` SHALL return one `Box<dyn Feature>` for every
feature crate that implements `Feature`, and two for the server crate, in
this order: `PlanFeature`,
`ApproveFeature`, `RunFeature`, `ArchiveFeature`, `LandFeature`,
`InboxFeature`, `ReportFeature`, `ShowFeature`, `LintFeature`,
`DoctorFeature`, `RetryFeature`, `ManualFeature`, `InitFeature`,
`WatchFeature`, `ServeFeature`, `McpFeature`, `CapabilityFeature` and
`DocsFeature`, each built with `new()` where its crate offers one, and
`WatchFeature`, `ServeFeature` and `McpFeature` with `new(features)`, so the loop's
lanes and the server's calls build their features from this same registry. The registry is the one
list of features; help and dispatch read only it; a crate with no `Feature`
is not in it.

#### Scenario: Registered features
- **WHEN** a test reads `features()`
- **THEN** their names are `plan`, `approve`, `run`, `archive`, `land`, `inbox`, `report`, `show`, `lint`, `doctor`, `retry`, `manual`, `init`, `watch`, `serve`, `mcp`, `capability` and `docs`, in that order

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
| `report` | `Read` | `report` |
| `change` | `Read` | `changes/{change}` |
| `graph` | `Read` | `graph` |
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
