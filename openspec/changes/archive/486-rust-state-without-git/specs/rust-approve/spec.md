# Spec Delta: rust-approve

## ADDED Requirements

### Requirement: Stacked approval on a database
With a database, a stacked approval SHALL copy the project's `osq.toml` into the
stacked folder, which is no git worktree, so the copy uses the same database.
Approvals SHALL say what they say with files.

#### Scenario: A stacked approval on a database
- **WHEN** a change and one that waits for it are approved in a project with a database whose `osq.toml` is not committed
- **THEN** osq prints the same as with files, both approvals are in the database, and neither the folders nor the branch hold a `.run/approved`
