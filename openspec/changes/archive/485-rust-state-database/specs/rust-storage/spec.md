# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: State in a database
A project whose `osq.toml` names `[state] database = "<id>"` SHALL keep its
state in the SQLite file `<HOME>/.osq/projects/<id>/osq.db` and not in files.
State is what "One module opens state" says. The working files stay files: the
lock, `.run/.gitignore`, logs, harness output and process records. Every
function of the crate SHALL give the same answer as with files, and without the
setting nothing changes.

- A change is known by its folder's name, so the checkout, a worktree and an archive share one state.
- A git worktree follows the `osq.toml` of the checkout it belongs to, since its own can be older. Any other folder follows its own.
- An event stream is kept line by line, each line with a number that rises by one and the byte it starts at. An event is only ever added.
- An agent writes its result to `.run/results/<task>.md` as before. The next read of the change's state stores a file that is newer than the stored one. A result that osq removes or keeps under another name also loses that file, so it is not stored again.
- `.run/.gitignore` next to the lock holds only `*`, since git keeps nothing of that folder.
- The read model SHALL read a change again when a write changed its state, and only then.

#### Scenario: A project moved into a database
- **WHEN** a test imports the state of the project of the history fixtures, removes the state files, names the database in `osq.toml` and builds the read model
- **THEN** every table and every stored file equals that of the files, and after one more event in `001-run` an update reads only that change again

#### Scenario: The same writes on both
- **WHEN** random writes of records, events, kept attempts, copies put back, task holds, cursors and drafts run on a change with files and on one with a database
- **THEN** each gives the same result, every reader sees the same after each step, the stored files are equal, and the second change has no `.run` folder

#### Scenario: A result an agent writes
- **WHEN** a test writes `.run/results/1.md` as an agent, reads the result, writes the file again later, reads it, and keeps the result as attempt 1
- **THEN** it reads the first and then the second text, and afterwards there is no result and one kept attempt

#### Scenario: A worktree of the project
- **WHEN** a folder with a `.git` file that names a worktree of a project with a database is read, while its own `osq.toml` names another database
- **THEN** it shows the state of the project, and with a `.git` file that names no worktree and no `osq.toml` it shows its own files

#### Scenario: The lock's ignore file
- **WHEN** a test opens the lock of a change with a database and of one with files
- **THEN** the first ignore file is `*`, and the second is what it is today

### Requirement: Record and event together
With a database, `write_with_event` and `keep` SHALL write their records and
their event together or not at all.

#### Scenario: A record without its event
- **WHEN** the database refuses every event, and a test writes a done record with its event and keeps a dead one
- **THEN** both give an error, there is no done record, and the dead one is where it was

### Requirement: State check
`check_state(root) -> io::Result<()>` SHALL give an error when the project's
database is missing, or has tables of another version than this osq reads, and
SHALL make no file. The messages are:

- `this project's database is missing: <file>` and on the next line `Put it there, or a backup of it.`
- `<file> has tables of version <n>, and this osq reads version <m>.` and on the next line `Use the osq that wrote it.`

A write to such a database, and to a project whose `osq.toml` has a `[state]`
table and does not parse, SHALL fail and SHALL NOT fall back to files.

#### Scenario: A database that cannot be used
- **WHEN** `osq.toml` names a good database, none, a missing one, one of a later version, or has half a `[state]` table
- **THEN** the first two pass the check, the next two give their message, no database is made, and writes to the last three fail without a `.run` folder

### Requirement: State wake files
A write to a database SHALL touch the file `changed/<change>` next to it, or
`changed/project` for a record of the whole project, once for writes that
belong together. A delivery cursor touches nothing.
`state_wake_folder(root) -> Option<PathBuf>` gives the folder `changed`, or
`None` when the state is in files.

#### Scenario: Writes that wake
- **WHEN** a test writes a record, a record with its event, an event, a kept attempt and a task hold, removes a record, moves a cursor and reads
- **THEN** each touches the change's file but the last two

### Requirement: State import
`import_state(project: &Path, file: &Path) -> Result<ImportCount, ImportError>`
SHALL read the state files of the project and of every change into a new
database at `file`, read each back and compare the bytes. It gives the number of
changes with state and of files. The project's files SHALL stay as they are.
`ImportError` names the file and what is wrong with it. An import that stops
leaves no database, and one whose `file` exists changes nothing.

#### Scenario: An import
- **WHEN** a test imports a project with an active and an archived change, a record of the project, a log and a process record
- **THEN** the database holds the state and not the working files, an event stream has a row per line, the count is 2 changes and 4 files, and every file is still there

#### Scenario: An import that stops
- **WHEN** a rejected change has the name of an archived one, and then when a database is already there
- **THEN** the first names the second change's file and leaves an empty folder, a new try without that change works, and the last leaves the database as it was
