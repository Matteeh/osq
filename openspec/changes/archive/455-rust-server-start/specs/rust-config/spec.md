# Spec Delta: rust-config

## MODIFIED Requirements

### Requirement: Serve settings
`parse_config` SHALL read the `[serve]` table into `Config.serve`, a
`ServeConfig` exported from the crate root and deriving `Debug`, `Clone`,
`PartialEq` and `Eq`. Its keys are read in the table's order:

| Key | Field | Default | Value |
|---|---|---|---|
| `port` | `port: u16` | 4173 | an integer from 0 through 65535; 0 asks the system for a free port |
| `allowedHosts` | `allowed_hosts: Vec<String>` | none | host names besides loopback, each `name` or `name:port` |
| `maxCalls` | `max_calls: u64` | 8 | how many calls run at once, a positive integer |
| `eventDebounceMs` | `event_debounce: Duration` | 100 ms | how long file changes are gathered into one event, in milliseconds, a non-negative integer |
| `server` | `server: ServerConfig` | "Server settings" | the table `[serve.server]` |

`port` and `allowedHosts` have TypeScript's names, defaults and rules, and
`eventDebounceMs` its name and default.
`maxCalls` is Rust's own, since each call takes a thread there. A port out
of range SHALL be `InvalidValue` with the reason `must be an integer from 0
through 65535`. A host that is empty or holds whitespace or `/` SHALL be
`InvalidValue` with the key `serve.allowedHosts` and the reason `must hold
only host names, each name or name:port`, and a value that is not an array
of strings SHALL be `WrongType` with `an array of strings`. The table's
other errors are those every table gives. There is no key for the address
to bind, because the server binds only loopback.

#### Scenario: Serve keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table, a row naming only what differs from the defaults:

| Text | Result |
|---|---|
| empty | `port` 4173, no `allowed_hosts`, `max_calls` 8, `event_debounce` 100 ms |
| `[serve]` | the defaults |
| `[serve]\nport = 0` | `port` 0 |
| `[serve]\nport = 65535` | `port` 65535 |
| `[serve]\nport = 65536` | `InvalidValue { key: "serve.port", reason: "must be an integer from 0 through 65535" }` |
| `[serve]\nport = -1` | the same error |
| `[serve]\nport = "80"` | `WrongType { key: "serve.port", expected: "an integer" }` |
| `[serve]\nallowedHosts = ["box.example.ts.net", "box:8443"]` | `allowed_hosts` holds both, in order |
| `[serve]\nallowedHosts = [""]` | `InvalidValue { key: "serve.allowedHosts", reason: "must hold only host names, each name or name:port" }` |
| `[serve]\nallowedHosts = ["a b"]` | the same error |
| `[serve]\nallowedHosts = ["https://box"]` | the same error |
| `[serve]\nallowedHosts = [1]` | `WrongType { key: "serve.allowedHosts", expected: "an array of strings" }` |
| `[serve]\nallowedHosts = "box"` | the same error |
| `[serve]\nmaxCalls = 2` | `max_calls` 2 |
| `[serve]\nmaxCalls = 0` | `InvalidValue { key: "serve.maxCalls", reason: "must be a positive integer" }` |
| `[serve]\neventDebounceMs = 250` | `event_debounce` 250 ms |
| `[serve]\neventDebounceMs = 0` | `event_debounce` 0 ms |
| `[serve]\neventDebounceMs = -1` | `InvalidValue { key: "serve.eventDebounceMs", reason: "must be a non-negative integer" }` |
| `[serve]\neventDebounceMs = 1.5` | `WrongType { key: "serve.eventDebounceMs", expected: "an integer" }` |
| `[serve]\nhost = "0.0.0.0"` | `UnknownKey { key: "serve.host" }` |
| `serve = true` | `WrongType { key: "serve", expected: "a table" }` |

## ADDED Requirements

### Requirement: Server settings
`parse_config` SHALL read the `[serve.server]` table into
`Config.serve.server`, a `ServerConfig` exported from the crate root and
deriving `Debug`, `Clone`, `PartialEq` and `Eq`. `osq server start` runs with
it, and `osq serve` ignores it. Its keys are read in the table's order, with
TypeScript's names and defaults:

| Key | Field | Default | Value |
|---|---|---|---|
| `port` | `port: u16` | 4174 | an integer from 1 through 65535 |
| `name` | `name: Option<String>` | none, for the machine's name | a non-empty string |
| `project` | `project: Option<String>` | none, for the folder's name | letters, digits, `.`, `_` and `-`, and neither `.` nor `..` |

`project_name(root)` SHALL give the project's name in a server's paths: the
configured one, or the root's last part as rust-server "Projects" writes it.
There is no `buildCheckSeconds`, which TypeScript has, because the server asks
for a new build as often as for its record.

#### Scenario: Server keys
- **WHEN** `parse_config` reads `[serve.server]` with the row's lines
- **THEN** it returns the row's result, a row naming only what differs from the defaults:

| Lines | Result |
|---|---|
| none, and an empty config | `port` 4174 and nothing else |
| `port = 1`, `name = "Box one"`, `project = "a.b_c-1"` | all three |
| `port = 65535` | `port` 65535 |
| `port = 0`, or 65536 | `InvalidValue { key: "serve.server.port", reason: "must be an integer from 1 through 65535" }` |
| `port = "1"` | `WrongType` with `an integer` |
| `name = ""` | `InvalidValue` with `must be a non-empty string` |
| `project` with `a/b`, `.` or `..` | `InvalidValue` with `must hold only letters, digits, '.', '_' and '-'` |
| `buildCheckSeconds = 5` | `UnknownKey { key: "serve.server.buildCheckSeconds" }` |
| `[serve]` with `server = 1` | `WrongType { key: "serve.server", expected: "a table" }` |

#### Scenario: Project name in paths
- **WHEN** `project_name` gets the row's root with no `project`, and then `/work/osq` with the project `box`
- **THEN** it gives the row's name, and then `box`:

| Root | Name |
|---|---|
| `/work/osq` | `osq` |
| `/work/My appé/` | `My-app-` |
| `/work/a.b_c-1` | `a.b_c-1` |
| `/` | `project` |
