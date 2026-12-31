# Spec Delta: rust-export

## Purpose
The export feature writes everything osq knows about a project as plain files, so that nobody is ever locked in and a database has a way back. It holds the feature's logic and its command, as ADR 022 says.

## ADDED Requirements

### Requirement: Code ownership
<!-- source: crates/features/export/** -->
The rust-export capability SHALL own the `osq-feature-export` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Export crate ownership
- **WHEN** file ownership is resolved for the export feature
- **THEN** system maps `crates/features/export/**` to rust-export

### Requirement: Export command
`ExportFeature`, a unit struct in `osq-feature-export`, SHALL implement core's
`Feature` with the name `export` and one command, `export`, in the group
`SetupAndRunning`, whose summary is `write everything osq knows about the
project as plain files`, whose usage is `<folder>` and whose one argument is
`<folder>`, `a new or empty folder to write to`. `run` SHALL fail with
`FeatureError::usage("export", "expected <folder>")` for anything but one
argument, and with `FeatureError::unknown_command` for another command. Every
other error is `FeatureError::failed("export", <text>)`.

#### Scenario: Export feature commands
- **WHEN** a test reads `ExportFeature`'s name and commands
- **THEN** the name is `export`, and the commands are the one the requirement describes

#### Scenario: Export argument errors
- **WHEN** a test runs the row's command and arguments in an empty folder
- **THEN** it fails with the row's error, and the folder is still empty:

| Command | Arguments | Error |
|---|---|---|
| `export` | none | `usage of export: expected <folder>` |
| `export` | `a`, `b` | `usage of export: expected <folder>` |
| `import` | `a` | the one of `FeatureError::unknown_command("import")` |

### Requirement: Exported files
`osq export <folder>` SHALL write what rust-storage "Stored files" gives, and
change nothing in the project. A relative `<folder>` starts at the project's
root, and is created when it is missing.

- The queue and the project's own records keep their paths.
- Each change goes to `openspec/changes/<name>`, `openspec/changes/archive/<name>` or `openspec/changes/rejected/<name>`, by where it is in the project. With git on, that is every change that rust-storage `change_trees` finds in the checkout, in the worktrees and in the stacked approvals, each from the tree that owns it.
- It prints `Exported <n> changes and <m> files to <folder>` and a newline, with `<folder>` as it was typed, and `1 change` and `1 file` in the singular.
- A folder that holds anything is refused with `<folder> is not empty; name a new folder`. A path that cannot be a folder is refused too, with a text that starts `cannot use <folder>: ` when it is there.
- A file that cannot be read stops the export with `cannot read <path>: <why>`, and one that cannot be written with `cannot write <path>: <why>`.

Specs, decisions and code are not exported: git has them, and so has every
clone.

#### Scenario: A project exported
- **WHEN** a project has the change `002-b`, the archived `001-a` with an event file, the rejected `003-c` with its record, a queue, a queue approval, a running record of `002-b`, a spec and a source file, and `export` runs with `out/copy`
- **THEN** it prints `Exported 3 changes and 6 files to out/copy`, the folder holds the three proposals or records, the event file, the queue and the approval at their paths with their bytes and nothing else, and the project is as it was

#### Scenario: An export exported again
- **WHEN** the project of "A project exported" is exported, and `export` then runs in the exported folder with another, empty folder
- **THEN** both exports hold the same files with the same bytes

#### Scenario: A used folder
- **WHEN** `export` runs with a folder that holds a file, with a file, with a folder inside a file, and with a new folder in a project that has only a queue
- **THEN** the first three fail as the requirement says and write nothing, and the last prints `Exported 0 changes and 1 file to new`

#### Scenario: A change that cannot be read
- **WHEN** a change's `tasks.md` is a link to nothing and `export` runs
- **THEN** it fails with a text that starts `cannot read ` and names the link's path

#### Scenario: Changes in other trees
- **WHEN** `export` runs with `../out` in a repository with git on that has the draft `001-a`, the change `002-b` approved in its worktree, and the stacked approval `003-c`
- **THEN** it prints `Exported 3 changes and 4 files to ../out`, and the export holds the three changes under `openspec/changes/`, `002-b` with its approval
