# Spec Delta: rust-doctor

## ADDED Requirements

### Requirement: Doctor backups check
When a database keeps the project's state, `osq doctor` SHALL print a line on
its backups after the autopilot line:

- `[warn] backups: they are on the disk that holds the database; set state.backupDir in osq.toml to a folder on another disk` when the backup folder, or the nearest folder above it that is there, is on the database's disk;
- `[ok] backups: <folder>` otherwise.

#### Scenario: Backups line
- **WHEN** doctor runs in a project of files, and in one on a database without `backupDir`, with one in the home folder and with one on another disk
- **THEN** the first has no such line, the next two have the warning, and the last has the `[ok]` line with the folder and the id
