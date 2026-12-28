## ADDED Requirements

### Requirement: Bookkeeping out of git
Before it opens the lock file, `take_change_lock` SHALL write
`<change>/.run/.gitignore` when that path does not exist, holding these lines,
each followed by a newline:

- `/.gitignore`
- `/delivery.lock`
- `/delivered/`
- `.*.tmp`

So git never lists the change lock, a delivery cursor, or a temporary file of
rust-storage `write_durable` anywhere under `.run/`, nor the file itself. A
project needs no setup, and one set up by an earlier osq gets the file the next
time a change's lock is taken. An existing `.run/.gitignore` SHALL keep its
bytes. An error writing it SHALL return `ChangeLockError::Io` with `name` and
the error's display text.

A file git already tracks stays tracked, and osq keeps working with it. The
archive then drops it from git, because the archived folder's copy is ignored.

#### Scenario: Bookkeeping files git lists
- **WHEN** a test takes and drops the lock of the change `001-a` in a repository made by `git init`, then writes `.run/delivered/seen`, `.run/delivered/.seen.tmp`, `.run/.approved.tmp`, `.run/done/.1.tmp`, `.run/approved`, `.run/done/1` and `.run/events/change.jsonl` in it, and runs `git ls-files --others --exclude-standard .` in the change folder
- **THEN** git lists exactly `.run/approved`, `.run/done/1` and `.run/events/change.jsonl`, and `.run/.gitignore` holds `/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n`

#### Scenario: Existing run gitignore
- **WHEN** a change's `.run/.gitignore` holds `mine\n` and its lock is taken
- **THEN** the lock is `Held`, and the file still holds `mine\n`

#### Scenario: Run gitignore that cannot be written
- **WHEN** a change's `.run/.gitignore` is a symbolic link to a file in a folder that does not exist, and `take_change_lock` runs
- **THEN** it returns `ChangeLockError::Io` with `change` `001-a` and a message that is not empty, and there is no `.run/delivery.lock`
