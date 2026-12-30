# Spec Delta: rust-plan

## MODIFIED Requirements

### Requirement: Plan file operations
The plan feature SHALL offer five operations on one file or on the list of files
of a change that waits for approval, each marked as a tool and without a path,
before those of "Plan file set operations". Each takes a
`change`, the change's id or full folder name, and answers with a text:

| Operation | Access | Further inputs | Answer |
|---|---|---|---|
| `list_files` | `Read` | none | one path per line, sorted |
| `read_file` | `Read` | `path` | the file's text |
| `write_file` | `Plan` | `path`, `text` | `wrote <path> (<bytes> bytes)` |
| `edit_file` | `Plan` | `path`, `old_text`, `new_text` | `edited <path>` |
| `delete_file` | `Plan` | `path` | `deleted <path>` |

They SHALL reach files only through rust-storage "Plan files".
`edit_file` SHALL replace `old_text` only when it occurs exactly once, and
otherwise change nothing. The change SHALL be an active one in the root that
rust-storage `find_change` finds and `awaits_approval`. Each refusal below
changes no file:

| Case | Error |
|---|---|
| an input is missing or not a text | `usage`, `<name> must be a string` |
| `old_text` is empty | `usage`, `old_text is empty` |
| the change is approved or archived, in the root, a worktree or a stacked folder | `conflict`, `change <folder> is approved; only an unapproved change's files move` |
| no change matches, or only a rejected one | `not_found`, rust-storage `ChangeLookupError`'s text |
| storage finds no file | `not_found`, its text |
| storage refuses in another way | `conflict`, its text |
| `old_text` does not occur | `conflict`, `old_text not found in <path>` |
| `old_text` occurs more than once | `conflict`, `old_text occurs <n> times in <path>` |

#### Scenario: Plan file operation data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** the first five are those of the first table, in that order, each a tool with the access and inputs of its row and no path

#### Scenario: Plan files of a change that waits
- **WHEN** `write_file` writes `hå` to `tasks/1.md` of `001-demo`, and `list_files`, `read_file`, `delete_file` and `read_file` again run for it by the ids `001` and `1`
- **THEN** they answer `wrote tasks/1.md (3 bytes)`, `proposal.md` and `tasks/1.md`, `hå`, `deleted tasks/1.md`, and the error `file not found: tasks/1.md`

#### Scenario: Plan file edits
- **WHEN** `proposal.md` holds `a b b` and `edit_file` runs with the row's `old_text` and the `new_text` `c`
- **THEN** it gives the row's result:

| `old_text` | Result | `proposal.md` after |
|---|---|---|
| `a` | `edited proposal.md` | `c b b` |
| `z` | `old_text not found in proposal.md` | `a b b` |
| `b` | `old_text occurs 2 times in proposal.md` | `a b b` |
| empty | `old_text is empty` | `a b b` |

#### Scenario: Plan file refusals
- **WHEN** `write_file` runs for the approved `002-sealed`, the archived `003-old`, the rejected `004-no` and the id `x]`, with the path `../x.md`, and with the path `7`, a number, and the operation `move_file` is called
- **THEN** each gives the error of its case, `move_file` gives `unknown_operation`, and no file changes

#### Scenario: Plan files of a change in a worktree
- **WHEN** `read_file` runs in a git project for a change that sits approved in a worktree only
- **THEN** it gives `change 005-away is approved; only an unapproved change's files move`

## ADDED Requirements

### Requirement: Plan file set operations
The plan feature SHALL offer two more operations, which move every file of a
change that waits for approval at once. They have no path and are no tools:

| Operation | Access | Inputs | Answer |
|---|---|---|---|
| `read_files` | `Read` | `change` | `{"folder": <name>, "files": {<path>: <text>}}` |
| `replace_files` | `Plan` | `change`, `files` | `{"folder": <name>, "files": <count>}` |

They SHALL reach files only through rust-storage "Plan file sets", and find the
change and refuse as "Plan file operations" does. A `files` that is not an
object of texts SHALL give a `usage` error, `files must be an object of path to
text`.

#### Scenario: Plan file set data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** both are there with the access and inputs of their row, no path and no tool

#### Scenario: A plan read and replaced
- **WHEN** a test reads the files of `001-a` by the id `1`, replaces them by its folder name with one other file, and reads them again
- **THEN** it gets the two files, then `{"folder":"001-a","files":1}`, then that one file, and the change's `.run/manifest.json` is still there

#### Scenario: Refused plan file sets
- **WHEN** a test makes the row's call in a project where `002-b` is approved
- **THEN** it gives the row's error, and no file changes:

| Call | Error ends with |
|---|---|
| `read_files` with no change | `change must be a string` |
| `read_files` or `replace_files` for `2` | `change 002-b is approved; only an unapproved change's files move` |
| `replace_files` with no `files`, a list, or a number as a text | `files must be an object of path to text` |
| `replace_files` with the path `../x` | `path outside the change folder: ../x` |
