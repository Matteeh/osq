# Spec Delta: rust-vcs

## ADDED Requirements

### Requirement: Git without state
When a database keeps the state of the repository's tree, `GitVcs` SHALL leave
every path of state out of `stage` and `commit`. A commit with nothing to add,
of paths or of the index, SHALL give the commit that is checked out, unless a
merge waits for its commit. `show` of a path of state SHALL give the database's
text when the change's folder is in the commit asked for, and else `None`.
Without a database nothing changes.

#### Scenario: A commit without state
- **WHEN** a test commits only a record, an unchanged plan file, an empty index, a changed plan with a record, and a staged file with a record
- **THEN** the first three give the commit that is checked out, and the last two make a commit without the record

#### Scenario: A merge without files
- **WHEN** a merge of a branch with one empty commit waits, and a test commits the index
- **THEN** the new commit has two parents

#### Scenario: A record at a commit
- **WHEN** a test shows a record, a plan file and a missing record on `main`, and the record on a branch without the change
- **THEN** it gets the two texts and twice `None`, and with a project of files `show` gives the committed text and a commit holds its record
