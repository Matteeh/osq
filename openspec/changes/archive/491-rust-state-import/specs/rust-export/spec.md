# Spec Delta: rust-export

## MODIFIED Requirements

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

## ADDED Requirements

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
