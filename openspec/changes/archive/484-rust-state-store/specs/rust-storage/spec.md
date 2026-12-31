# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: One module opens state
The module `files` of `osq-kernel-storage` SHALL be the only code that opens,
lists, writes, moves or removes a file of osq's state, so that another way to
keep state (ADR 035) has one place to stand behind. State is what is under a
change's `.run/` and under `openspec/.run/`, except the working files that stay
files: the lock `delivery.lock`, logs, harness output and process records.
Source files that use `std::fs` for something else SHALL be listed in the test
of this requirement, each with what it reads.

#### Scenario: Files that reach the disk
- **WHEN** a test lists the files under the crate's `src/` that name `std::fs`
- **THEN** they are exactly the files of its list, where each has a reason

### Requirement: Events that cannot be listed
`read_change` SHALL give `StorageError::Read` with the path of `.run/events`
when that folder is there and cannot be listed, so a change never looks as if
nothing happened to it. A change without the folder has no events.

#### Scenario: Events that cannot be listed
- **WHEN** a test reads a change without `.run/events`, and again with a file in that folder's place
- **THEN** the first reads, and the second gives `StorageError::Read` with the path of `.run/events`
