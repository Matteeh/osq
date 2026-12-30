# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: Server record
`read_server_record(project_root, home) -> Option<ServerRecord>` SHALL read
`server.json` in the folder of "Watch state records", which TypeScript's server
writes too, so each program sees the other's. `ServerRecord` SHALL hold the
`pid`, the `log` and the `url`. A record counts only while its pid is alive and
when `startedAt`, `log` and `url` are texts.

#### Scenario: Live and dead server records
- **WHEN** a test reads the record of a project whose `server.json` is as the row says
- **THEN** it gives the record or none:

| `server.json` | Result |
|---|---|
| missing, or a list | none |
| the test's own pid and all three texts | the record |
| the pid 0, 4294967295 or a text | none |
| no `startedAt`, no `log` or no `url` | none |
