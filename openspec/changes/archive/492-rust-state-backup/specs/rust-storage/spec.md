# Spec Delta: rust-storage

## MODIFIED Requirements

### Requirement: State check
`check_state(root) -> io::Result<()>` SHALL give an error when the project's
database is missing, or has tables of another version than this osq reads, and
SHALL make no file. The messages are:

- `this project's database is missing: <file>` and on the next line `Backups are in <folder of the file>/backups, or in the state.backupDir of osq.toml. To go back to one, stop osq, remove osq.db-wal and osq.db-shm, and copy the backup to osq.db.`
- `<file> has tables of version <n>, and this osq reads version <m>.` and on the next line `Use the osq that wrote it.`

A write to such a database, and to a project whose `osq.toml` has a `[state]`
table and does not parse, SHALL fail and SHALL NOT fall back to files.

#### Scenario: A database that cannot be used
- **WHEN** `osq.toml` names a good database, none, a missing one, one of a later version, or has half a `[state]` table
- **THEN** the first two pass the check, the next two give their message, no database is made, and writes to the last three fail without a `.run` folder

## ADDED Requirements

### Requirement: State backups
`back_up_state(root, rule: &BackupRule, now)` SHALL copy the database of the
project at `root` to `<folder>/<day of now>.db`, with the day in UTC as
`YYYY-MM-DD`, and give that path. `BackupRule` has `folder: Option<PathBuf>`, the
folder for every project's backups, and `keep: usize`. `backup_folder(root, rule)`
gives `<folder>/<id>`, or `backups` next to the database without a folder, and
`None` when files keep the state. `day_of(time)` gives the day.

- It gives `None` and copies nothing when there is a backup of that day, when nothing was written since the newest one, or when files keep the state.
- After a copy only the newest `keep` backups stay. A file whose name is no day is none and stays.
- The copy is one file that SQLite makes while others go on writing. It has its name only once it is complete, and a failed one is removed.
- Opening a backup that was put in place of the database works like opening the database.

#### Scenario: A backup a day
- **WHEN** a test backs up with `keep` 2 on four days, writes again before some, tries one day twice and one without a write, and has another file `0000-notes.db` in the folder
- **THEN** the second try and the day without a write give `None`, the others their path, and the two newest backups and the other file are all that is there

#### Scenario: A backup put back
- **WHEN** a backup is made in another folder, a record changes, and a new process reads and writes the project after the backup was copied over the database
- **THEN** it reads the record from before the change, and then what it wrote

#### Scenario: No backup
- **WHEN** a test backs up a project of files, one to a folder that is a file, and one where the unfinished copy's name is taken
- **THEN** the first gives `None`, the others an error and no file, and the last one works when tried again
