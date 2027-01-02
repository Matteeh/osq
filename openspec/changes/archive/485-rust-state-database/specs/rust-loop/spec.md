# Spec Delta: rust-loop

## ADDED Requirements

### Requirement: Work on a database
`run_command` and `run_operation` SHALL call `check_state` of rust-storage
first. When it fails they give its message as the error of the command or
operation, call no feature and deliver nothing.

`Wake` and `ChangeNews` SHALL also watch `state_wake_folder` of rust-storage,
when there is one. A file there named after a change is news of that change, and
any other file is news of anything.

#### Scenario: A project whose database is missing
- **WHEN** a command and an operation run in a project with a database, and again after `osq.toml` names one that is missing
- **THEN** the first two run and the event of the change is delivered, and the last two give the message, with no feature called

#### Scenario: A database write wakes the loop
- **WHEN** a test moves a cursor and then approves a change in a project with a database
- **THEN** the cursor wakes nothing, and the approval gives `Woke::Signal`

#### Scenario: News of a database write
- **WHEN** a test approves the change `007-seven` and then the queue in a project with a database
- **THEN** the news is `[7]` and then empty, which means anything

#### Scenario: News after a move
- **WHEN** `osq.toml` names a database while the news of a project of files is read, and a change is approved
- **THEN** the news is empty and then the id of the change
