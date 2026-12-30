# Spec Delta: rust-cli

## MODIFIED Requirements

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
| `manual`, `init`, `watch`, `server`, `serve`, `mcp`, `capability` | `Local` | none |

## ADDED Requirements

### Requirement: A server from start to stop
The built `osq` SHALL run an osq server by itself, from `osq server start` to
`osq server stop`, and through an installed new build.

#### Scenario: A server from start to stop
- **WHEN** a copy of the built binary runs `server start` in a project with a free `serve.server.port`, a test reads `/p/<project>/api/server`, replaces the copy with a new one, and runs `server stop`
- **THEN** the document names the server and a loop in the background, another process answers without a new start, and after the stop, which says that both stopped, nothing answers
