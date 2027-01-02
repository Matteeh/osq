# rust-plan

## MODIFIED Requirements

### Requirement: Plan from a brief
`plan <name> --brief <file>` SHALL plan a new change from a brief as
TypeScript's `osq plan <name> --brief <file>` in `src/cli/plan.ts` does
under `DEFAULT_CONFIG` with no planner model, in this order:

1. When an active change of the "Steering lookup" candidates matches the
   name, `plan` SHALL do what `plan <name>` without `--brief` does, and
   read no brief.
2. When an archived change of those candidates matches the name, `plan`
   SHALL fail with TypeScript's `refuseFinishedChange` message,
   `<folder> has <state>, so osq plan <name> has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.`,
   `<state>` being `landed` when `vcs.enabled` is on and the default branch
   rust-vcs `GitVcs::default_branch` gives holds
   `openspec/changes/archive/<folder>` by `GitVcs::path_exists`, and
   `archived` otherwise.
3. When the name is all ASCII digits and no change of `list_changes`,
   active, archived or rejected, matches it, `plan` SHALL fail with
   TypeScript's `refuseNumberName` message,
   `osq plan <name> names no change, and a number is not a name for a new change. Plan the next queue item with osq plan --next, or start a change with osq plan <name> --brief <file> and a descriptive name.`
4. The brief is read: all of the process's standard input for `-`, else
   the file at the root joined with `<file>`. When it cannot be read,
   `plan` SHALL fail with `Cannot read brief <file>: <error>`, `<file>` as
   given and `<error>` the IO error's display.
5. The slug is the name as TypeScript's `slugify` makes it: lowercased,
   each run of characters other than `a` to `z` and `0` to `9` replaced by
   one `-`, and leading and trailing `-` removed. An empty slug fails
   `plan` with `Spec name cannot be empty`.
6. The change number is the one "Next change number" gives, and the folder
   is `<number>-<slug>` in `<root>/openspec/changes`.

`plan` SHALL write into that folder the `proposal.md`, `tasks.md` and
`tasks/1.md` "Change folder files" names, with the proposal's title line
`title: <name>`, or `title: ` and the name as a JSON text when rust-storage
`frontmatter_string` does not read the plain line back as the name, and its
`depends_on: []` line unchanged; the `brief.md`
"Brief file text" names; and, as "Plan prompt" says, `plan-prompt.md` with
no landed dependencies, its `<title>` being the proposal's `title` as
rust-storage `frontmatter_string` reads it, or the name when it gives
none, as TypeScript falls back to the name. It writes no `.run/` folder.
It SHALL return the "Plan handoff" text for the new folder, with the next
step `unplanned` and the change number as its id. The name in each of these
steps is trimmed.

#### Scenario: Golden brief change
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the row's args on a fresh scratch copy of `tests/fixtures/plan-repo` that also holds `brief-in.md`, a copy of `tests/fixtures/brief-created/brief-in.md`
- **THEN** the root's `openspec/changes/` holds the new folder `005-add-dark-mode`, which holds exactly the row's files of `tests/fixtures/brief-created/005-add-dark-mode`, which TypeScript wrote for the same fixture, each equal byte for byte, and the output equals the row's golden in `tests/fixtures/brief-created/` with each `<root>` replaced by the scratch copy's path shown with `display()`:

| Args | Files | Golden |
|---|---|---|
| `Add dark mode!`, `--brief`, `brief-in.md` | every file | `handoff.txt` |
| `Add dark mode!`, `--brief`, `brief-in.md`, `--print` | every file but `plan-prompt.md` | `print.txt` |

#### Scenario: Brief from standard input
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the args `Add dark mode!`, `--brief`, `-` in a process whose standard input holds the bytes of `tests/fixtures/brief-created/brief-in.md`, on a fresh scratch copy of `tests/fixtures/plan-repo`
- **THEN** the new folder `005-add-dark-mode` holds exactly the files of `tests/fixtures/brief-created/005-add-dark-mode`, each equal byte for byte, and the output equals `tests/fixtures/brief-created/handoff.txt` with each `<root>` replaced by the scratch copy's path

#### Scenario: Brief refusals
- **WHEN** `plan` runs with the row's args on a new scratch root that holds the row's files and `b.md` holding `Do it.\n`
- **THEN** it gives a `Failed` error for the command `plan` whose message is the row's, or starts with it when the row says so, and `openspec/changes/` holds no new folder:

| Args | Files | Message |
|---|---|---|
| `001`, `--brief`, `b.md` | `openspec/changes/archive/001-a/proposal.md` holding `---\ntitle: A\n---\n` | `001-a has archived, so osq plan 001 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |
| `001`, `--brief`, `b.md` | the same, and `osq.toml` holding `[vcs]\nenabled = true\nauthor = "osq <osq@example.com>"\n`, all committed on `main` of a new git repository at the root | `001-a has landed, so osq plan 001 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |
| `7`, `--brief`, `b.md` | none | `osq plan 7 names no change, and a number is not a name for a new change. Plan the next queue item with osq plan --next, or start a change with osq plan <name> --brief <file> and a descriptive name.` |
| `!!!`, `--brief`, `b.md` | none | `Spec name cannot be empty` |
| `x`, `--brief`, `nope.md` | none | starts with `Cannot read brief nope.md: ` |

#### Scenario: Brief name of an active change
- **WHEN** `plan` runs with the args `001`, `--brief`, `nope.md` on a new copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** the output is `blocked-001.out.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, with the copy's root written `<root>`, as `plan` with the args `001` gives

#### Scenario: Brief change names
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the row's name, `--brief` and `b.md` on a new scratch root that holds only `b.md` holding `Do it.\n`
- **THEN** it creates the row's folder in `openspec/changes/`, whose `proposal.md` line 2 is the row's title line and whose `plan-prompt.md` holds the row's change line:

| Name | Folder | Title line | Change line |
|---|---|---|---|
| `  Fix the Login page ` | `001-fix-the-login-page` | `title: Fix the Login page` | `# Change: 001 - Fix the Login page` |
| `Fix: login` | `001-fix-login` | `title: "Fix: login"` | `# Change: 001 - Fix: login` |

### Requirement: Plan file set operations
The plan feature SHALL offer two more operations, before those of "Start change operation" and "Planner
talk", which move every file of a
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

## ADDED Requirements

### Requirement: Start change operation
The plan feature SHALL offer the operation `start_change`, before `talk`, with
the summary `Start a new change from a title and a brief`, `Access::Plan`, the
path `new-change`, the inputs `title` and `brief`, and the mark of a tool. It is
for a caller without a terminal or a brief file: the dashboard and AI clients.

It SHALL write the folder that `plan <title> --brief <file>` writes for a file
with the brief's text, as "Plan from a brief" says, `plan-prompt.md` among it,
with each run of whitespace in the title as one space. It starts no planner, and
answers `{"folder": <name>}`. Each refusal below writes nothing:

| Case | Error |
|---|---|
| an input is missing or not a text | `usage`, `<name> must be a string` |
| the title's slug has no letter | `usage`, `title needs a letter from a to z` |
| the brief is only whitespace | `usage`, `brief is empty` |
| an active change of the "Steering lookup" candidates has the slug | `conflict`, `change <folder> has this title already` |

The last one keeps a form that is sent twice from starting two changes.

#### Scenario: Start change data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** `start_change` has the summary, access, path, inputs and mark above

#### Scenario: A change from the browser
- **WHEN** `start_change` runs on an empty root with the title `  Gateway:\n first  route ` and the brief `Do it.\n`, and `plan` with the name `Gateway: first route` and a brief file with that text on another, both with the same clock; and then `start_change` with the title `Second` on the first root
- **THEN** it answers `{"folder":"001-gateway-first-route"}`, both folders hold the same `proposal.md`, `tasks.md`, `tasks/1.md`, `brief.md` and, apart from the root's path, `plan-prompt.md`, whose change line is `# Change: 001 - Gateway: first route`, and the second answers `{"folder":"002-second"}`

#### Scenario: Changes that do not start
- **WHEN** `start_change` runs with no title, with no brief, with the titles ` 42 ` and `!!`, with a brief of whitespace, and with the title `Dark mode!`, in a project with the active change `003-dark-mode` and the archived `002-old-look`; and then with the title `Old look`
- **THEN** each of the first gives the error of its case and writes nothing, and the last answers `{"folder":"004-old-look"}`
