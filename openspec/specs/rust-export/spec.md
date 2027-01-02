# rust-export Specification

## Purpose

The export feature writes everything osq knows about a project as plain files, so that nobody is ever locked in and a database has a way back. It holds the feature's logic and its command, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/export/** -->
The rust-export capability SHALL own the `osq-feature-export` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Export crate ownership
- **WHEN** file ownership is resolved for the export feature
- **THEN** system maps `crates/features/export/**` to rust-export

### Requirement: Export command
`ExportFeature`, a unit struct in `osq-feature-export`, SHALL implement core's
`Feature` with the name `export` and two commands in the group
`SetupAndRunning`. `export` has the summary `write everything osq knows about
the project as plain files`, the usage `<folder>` and the one argument
`<folder>`, `a new or empty folder to write to`. `import` has the summary `copy
the project's state files into a new database`, and no usage or arguments. `run`
SHALL fail with `FeatureError::usage("export", "expected <folder>")` for `export`
with anything but one argument, with `FeatureError::usage("import", "expected no
arguments")` for `import` with any, and with `FeatureError::unknown_command` for
another command. Every other error is `FeatureError::failed(<command>, <text>)`.

#### Scenario: Export feature commands
- **WHEN** a test reads `ExportFeature`'s name and commands
- **THEN** the name is `export`, and the commands are the two the requirement describes

#### Scenario: Export argument errors
- **WHEN** a test runs the row's command and arguments in an empty folder
- **THEN** it fails with the row's error, and the folder is still empty:

| Command | Arguments | Error |
|---|---|---|
| `export` | none | `usage of export: expected <folder>` |
| `export` | `a`, `b` | `usage of export: expected <folder>` |
| `import` | `a` | `usage of import: expected no arguments` |
| `move` | none | the one of `FeatureError::unknown_command("move")` |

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

### Requirement: Import command
`osq import` SHALL copy the project's state files with rust-storage
`import_state` into the new database `<HOME>/.osq/projects/<id>/osq.db`, and
change no file of the project. The id is the project's folder name in small
letters, with a hyphen for every other character than a letter or digit of
ASCII, then a hyphen and 16 random hexadecimal digits. It prints:

```
Copied <n> changes and <m> files to <file>
Every file came back as it was. osq still uses the files.

To move the project, add this to osq.toml before anything else changes:

[state]
database = "<id>"
```

with `1 change` and `1 file` in the singular. It SHALL refuse and make no
database, in this order, when:

- a database keeps the state already: `a database keeps this project's state already`;
- a service or watcher record names a live process: `a watcher runs for this project (pid <pid>); stop it with osq watch --stop`;
- a change is approved and not finished, or lies in a worktree or a stacked folder and has not landed: `<folder> is under way; land it, or reject it`.

A copy that fails SHALL say `nothing was moved: ` and the error of
`import_state`.

#### Scenario: A project imported
- **WHEN** a project in the folder `My osq` with an archived change, a draft and a queue approval is imported, the printed lines are written to `osq.toml`, and its state files are removed
- **THEN** the import printed the text above for `1 change and 3 files` and changed no file, the id starts with `my-osq-`, `osq export` gives the same files as before the import, another import is refused, and two imports of one project have different ids

#### Scenario: A project that cannot move yet
- **WHEN** `import` runs in a project with an approved change, with a live service or watcher record, with an `osq.toml` that does not load, and with a change that is archived in its worktree only
- **THEN** each gives its error and makes no database, and the import works once the cause is gone

#### Scenario: A file that cannot be imported
- **WHEN** a done record is a link to nothing and `import` runs
- **THEN** the error starts with `nothing was moved: ` and the link's path, and no database file is left
