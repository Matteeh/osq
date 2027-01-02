# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: Commit notes
With a database, git does not show that a task ended without its commit. So
`ChangeState::note_commit(record)` SHALL note that the commit of a done or dead
record was made, and `uncommitted_tasks()` SHALL give the `StateTask::Done` and
`StateTask::Dead` whose record has no note as new as itself, in task order. The
whole change and kept attempts are no tasks. An import notes every done and dead
record, because files were committed with them. A note is osq's own bookkeeping,
so `stored_change_files` leaves it out.

`is_state_in_database(root)` says whether a database keeps the state of the tree
at `root`. `state_in_database(path)` gives `None` for a path that is no state in
a database, and else the text that is there, if any. `folder_of_state(path)`
gives the folder whose state a path is, and the path itself when it is no state.

#### Scenario: Tasks without their commit
- **WHEN** a test imports a done and a dead task, writes other done and dead records and one of the whole change, notes two commits, writes one of those records again and keeps the other
- **THEN** first no task misses its commit, then each written one does in task order, then all but the noted ones, and at last also the one written again

#### Scenario: Notes stay out of an export
- **WHEN** a test imports a done task and reads the stored files of the change
- **THEN** they equal the files from before, and `state_in_database` gives the approval's text, `Some(None)` for a missing record, and `None` for a log and for `proposal.md`, and `folder_of_state` gives the change's folder for a record and `src/main.rs` as it is
