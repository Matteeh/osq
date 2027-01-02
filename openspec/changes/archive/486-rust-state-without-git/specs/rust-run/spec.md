# Spec Delta: rust-run

## ADDED Requirements

### Requirement: Runs on a database
With a database, a run SHALL commit a task's code as with files and note the
commit of its done or dead record. A task that ended and has no such note misses
its commit, which the next run makes wherever git status shows it today: before
the worktree checks, when it catches up, and when it finishes a task that had
ended. A commit that has nothing to hold is no failure.

#### Scenario: A done task on a database
- **WHEN** a task writes `src/a.txt` and passes in a project with a database
- **THEN** its commit holds that file and `tasks.md`, no task misses its commit, and git status is empty

#### Scenario: A dead task on a database
- **WHEN** a task dies because it wrote outside its scope
- **THEN** the branch has no new commit, the change is not halted, and no task misses its commit

#### Scenario: A missing commit on a database
- **WHEN** a done record and `src/a.txt` are there without a commit and the next task runs, and when a commit was refused and the task runs again
- **THEN** both runs make the commit `osq: 001 task 1 verified`, and the second clears the halt

#### Scenario: An ended run on a database
- **WHEN** a dead process holds task 1, whose done record and `src/a.txt` are there without a commit, and task 1 runs again
- **THEN** osq says the task is done, makes the commit `osq: 001 task 1 verified`, and no task misses its commit
