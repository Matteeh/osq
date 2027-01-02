# Spec Delta: rust-loop

## ADDED Requirements

### Requirement: Daily backup
After each delivery, which is after a command, after an operation that may write
and in each pass of the loop, the loop SHALL call `back_up_state` with the
`[state]` settings of `osq.toml`, a leading `~` of `backupDir` being the home
folder. One process does so once a day for each project. When it fails, the run
or pass SHALL have the warning `today's backup of the database failed: <why>` and
go on as without it.

#### Scenario: A backup after a command
- **WHEN** a project on a database with `keepBackups = 1` and `backupDir = "~/kept"` has a backup of an older day, a command runs, the new backup is removed and the command runs again
- **THEN** after the first run only the backup of today is there, after the second none, and neither has a warning

#### Scenario: A backup that fails
- **WHEN** a file is in the place of the backup folder, and an operation that may write runs and then a command
- **THEN** both work, and only the first has the warning
