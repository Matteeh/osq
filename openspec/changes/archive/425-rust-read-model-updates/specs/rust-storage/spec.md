## ADDED Requirements

### Requirement: Read model updates
`build_read_model` SHALL keep the rows of a change from the database already at
`db_path` when the change is as it was at that build, and read only the others.
The database it leaves SHALL hold the same rows in the same order as one built at
a path where no file exists.

- A change is as it was when each file under its folder, hidden ones included, has
  the same path, size and modification time, no file came or went, and the folder is
  still archived, or still rejected.
- A change is always read when one of its files has a modification time less than two
  seconds before the build or after it, when a file's size or time cannot be read, and
  when an archived and a rejected folder share its name.
- Every change is read when the trial labels, the manual edit records, the ownership of
  the living specs or the osq program itself differ from those of that build, and when
  the file at `db_path` is missing, is no database or does not say what it was built from.
- When every archived and rejected change is as it was, the file SHALL not be written.

The database SHALL record for this one digest of what all rows share, in the table
`model_basis`, and one stamp per change, in the table `model_changes`. Neither is one of
`HISTORY_TABLES`.

A build SHALL hold an exclusive lock on the file `db_path` with `.lock` appended from its
start to its end, so that builds of one database run one after another, in one process or
in several.

#### Scenario: Updated model equals a new one
- **WHEN** a property test makes any sequence of up to 11 edits in a scratch project holding the `history`, `files` and `spec-tables` fixtures: writing a proposal long ago or just now, adding a task, moving a change folder between active, archived and rejected, removing one, and changing a label, an ownership or a manual edit
- **THEN** after each edit, `build_read_model` over the model of before gives the same rows in the same order in every table of `HISTORY_TABLES` as it does at a path without a file

#### Scenario: Unchanged changes keep their rows
- **WHEN** a model of that project, whose files are all old, gets another text written over every `changes` title and `notices` outcome, and `build_read_model` runs twice: at once, and after one change's proposal was replaced by one of the same size with another time, a file was added deep in a second change's `.run/logs/` and a task file of a third was removed
- **THEN** the first run leaves the database file byte for byte as it was, and after the second the written text is gone from those three changes and still there for every other

#### Scenario: Files written just now
- **WHEN** the same is done with a change whose proposal was written at the time of the build, one hour after it, and one hour before it, and with a change folder that is both archived and rejected
- **THEN** a second build reads the change again in every case but the proposal of one hour before, and keeps the rows of the others

#### Scenario: Shared facts that differ
- **WHEN** the same is done and then a trial label, a capability's ownership or a manual edit record changes, `model_basis` holds another digest, that table is missing, or the file holds a text that is no database
- **THEN** the next build gives the rows of a new model, and no written text is left

#### Scenario: Failed update
- **WHEN** the same is done and one change then gets an event file with a line that is refused
- **THEN** the build fails and the database holds the written text for every change

#### Scenario: Builds at the same time
- **WHEN** a test holds the lock file's lock while a second thread builds, then lets it go; and eight threads build a missing database at once
- **THEN** the build has not ended 300 ms after it started and succeeds once the lock is free, and all eight succeed
