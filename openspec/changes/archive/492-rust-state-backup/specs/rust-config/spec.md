# Spec Delta: rust-config

## MODIFIED Requirements

### Requirement: State settings
The `[state]` table SHALL read into `Config.state`, a `StateConfig` with the
fields `database: Option<String>`, `keep_backups: usize` and
`backup_dir: Option<String>`. The key `database` is the id of the
database that keeps the project's state (ADR 035). Without the table or the key
it is `None`, and the state is in files. `keepBackups`, 5 when it is not set, is
the number of daily backups that stay, and `backupDir` is the folder for them,
or `None` for one next to the database. A value with anything but small
letters, digits and hyphens SHALL be `ConfigError::InvalidValue` with the reason
`must hold only small letters, digits and hyphens`, because the id names a
folder.

#### Scenario: State keys
- **WHEN** `parse_config` reads the row's text
- **THEN** `state` has the row's `database`, or the row's error is returned:

| Text | Result |
|---|---|
| empty | `None` |
| `[state]` | `None` |
| `[state]\ndatabase = "osq-7f3a"` | `osq-7f3a` |
| `[state]\ndatabase = "../other"` | `InvalidValue` for `state.database` |
| `[state]\ndatabase = "Osq"` | the same |
| `[state]\ndatabase = "a b"` | the same |
| `[state]\ndatabase = 7` | `WrongType` for `state.database`, expected `a string` |
| `[state]\nfile = "a"` | `UnknownKey` for `state.file` |
| `state = "a"` | `WrongType` for `state`, expected `a table` |

#### Scenario: Backup keys
- **WHEN** `parse_config` reads the row's text after `[state]`
- **THEN** `state` has the row's `keep_backups` and `backup_dir`, or the row's error is returned:

| Text | `keep_backups` | `backup_dir` |
|---|---|---|
| empty | 5 | `None` |
| `keepBackups = 1` | 1 | `None` |
| `backupDir = "~/backups"` | 5 | `~/backups` |
| `keepBackups = 0` | `InvalidValue` for `state.keepBackups`, reason `must be a positive integer` | |
| `backupDir = 1` | `WrongType` for `state.backupDir`, expected `a string` | |
