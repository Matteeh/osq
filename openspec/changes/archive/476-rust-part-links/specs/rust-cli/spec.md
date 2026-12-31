# rust-cli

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
