# rust-archive Specification

## Purpose
The archive feature applies an approved change's deltas to the living specs and moves the change to the archive. It holds the feature's logic, its command, its route and its loop hooks, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/archive/** -->
The rust-archive capability SHALL own the `osq-feature-archive` crate:
its manifest, its source, its tests and their fixtures.

#### Scenario: Archive crate ownership
- **WHEN** file ownership is resolved for the archive feature
- **THEN** system maps `crates/features/archive/**` to rust-archive

### Requirement: Archive feature
`osq-feature-archive` SHALL expose one public item, the unit struct
`ArchiveFeature`, which implements rust-core's `Feature` and holds no
state, as ADR 028 says. Its `name` SHALL be `archive`, and its `commands`
SHALL be exactly one `Command` named `archive`, with the summary
`apply a done change's deltas to the living specs and move it to the archive`
and the usage `<change>`.

#### Scenario: Archive feature commands
- **WHEN** a test reads `ArchiveFeature`'s name and commands
- **THEN** the name is `archive`, and the commands are one command with the name `archive`, the summary `apply a done change's deltas to the living specs and move it to the archive` and the usage `<change>`

### Requirement: Archive arguments
`ArchiveFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `archive`, and
`FeatureError::usage("archive", "expected one change, got <n> arguments")`
for an `archive` invocation whose argument count `n` is not one. Every
other failure of `archive` SHALL be `FeatureError::failed` with the command
`archive` and the message the other archive requirements name.

#### Scenario: Archive argument errors
- **WHEN** a test runs the invocation in the row on a fresh scratch copy of `tests/fixtures/project`
- **THEN** it gives the row's error, displayed as the row says, and the copy's files and folders are the fixture's, byte for byte:

| Invocation | Error |
|---|---|
| `archive` with no args | `Usage` error displayed `usage of archive: expected one change, got 0 arguments` |
| `archive` with args `007`, `008` | `Usage` error displayed `usage of archive: expected one change, got 2 arguments` |
| `land` with args `007` | `UnknownCommand` error displayed `unknown command: land` |

### Requirement: Change lookup
`archive` SHALL first read the root's config with rust-config
`load_config`, failing with the config error's display. The one argument of
`archive` SHALL name the change: the first active change folder that
rust-core `parse_change_id` reads the argument, with `slug` false, into an
id naming, as rust-core "Change ids" says, found with rust-storage
`find_change` with the active location, as rust-storage "Change id lookup"
says; an argument core refuses names no folder. With
`vcs.enabled` off, the folders are rust-storage `list_changes` of the root,
in its order, so only folders directly under `<root>/openspec/changes/`.
With it on, they are rust-storage `list_tree_changes` of rust-storage
`change_trees` of the root, in its order, with one candidate per entry of
rust-vcs `worktree_list` of a `GitVcs` at the root with the config's
`timeouts`, and no stacked folders; a git error fails with its display.
With no such folder, `archive` SHALL fail with the `find_change` error's
display: rust-core "Change not found"'s text for the argument as given with
`slug` false, or, when `parse_change_id` refuses the argument, the
`ChangeIdError`'s display.

The change sits in the tree whose root its path starts with. That tree's
root is the `<root>` every other archive requirement names: the merge, the
living files, the record's paths, the move and the output use it.

#### Scenario: Change named by id or folder
- **WHEN** a test runs `archive` with the argument in the row, each on its own fresh scratch copy of `tests/fixtures/project`
- **THEN** it gives the row's result; a row that fails leaves the copy's files and folders the fixture's, byte for byte, and a row that gives an `Output` leaves no `openspec/specs/beta`:

| Argument | Result |
|---|---|
| `007` | an `Output` |
| `007-sample` | an `Output` |
| `008` | `Failed` error displayed `archive failed: no change matches "008"; give the change's number, such as 7 or 007, or its full folder name` |
| `007-other` | `Failed` error displayed `archive failed: no change matches "007-other"; give the change's number, such as 7 or 007, or its full folder name` |

#### Scenario: Change ids archive reads
- **WHEN** a test runs `archive` with the argument in the row, each on its own fresh scratch copy of `tests/fixtures/project`
- **THEN** it gives the row's result; a row that fails leaves the copy's files and folders the fixture's, byte for byte:

| Argument | Result |
|---|---|
| `7` | an `Output` |
| `  007  ` | an `Output` |
| `07-sample` | `Failed` error displayed `archive failed: no change matches "07-sample"; give the change's number, such as 7 or 007, or its full folder name` |
| `007]` | `Failed` error displayed `archive failed: "007]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Archive gates
Before it writes anything, `archive` SHALL turn `Change::draft` of the
`read_change` snapshot's id and task ids into a `Change<Approved>` with
`approve`, given `Seal::parse` of `.run/approved` and `change_folder_seal`,
then into a `Change<Archived>` with `archive` and the snapshot's state, and
require every task's `.run/done/<n>` marker. It SHALL fail with
`<folder> is not approved`, `<folder> changed since it was approved` on
`SealMismatch`, or `<folder> is not done`.

#### Scenario: Change that is not done
- **WHEN** a test makes the row's edit to the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives the row's `Failed` error, and every other file and folder of the copy is the fixture's, byte for byte:

| Edit | Error displayed |
|---|---|
| remove `.run/done/2` | `archive failed: 007-sample is not done` |
| remove `.run/events/2.jsonl` | `archive failed: 007-sample is not done` |
| remove `.run/approved` | `archive failed: 007-sample is not approved` |
| write `approved` to `.run/approved` | `archive failed: 007-sample is not approved` |
| append the line `More.` to `proposal.md` | `archive failed: 007-sample changed since it was approved` |

### Requirement: Archive merge
`archive` SHALL merge every delta spec with rust-specs `merge_change` into
`<root>/openspec/specs` before it writes anything, and write nothing when
the merge fails, where TypeScript's `applyOpenSpecDeltas` writes the deltas
before the failing one. A `MergeChangeError::Merge` SHALL fail with its
`MergeError`'s text, the message of TypeScript's `DeltaMergeError`; any
other `MergeChangeError` or `StorageError` with its `Display` text.

#### Scenario: Delta that does not apply
- **WHEN** a test replaces `specs/gamma/spec.md` of the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` with a delta whose only section is `## MODIFIED Requirements`, holding `### Requirement: Gamma missing`, the line `The system SHALL not exist.` and one scenario, reseals the change by writing its rust-storage `change_folder_seal` text to `.run/approved`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: Cannot apply MODIFIED: requirement "Gamma missing" not found in base spec`, and every file and folder of the copy but those two, `openspec/specs/alpha/spec.md` and `openspec/specs/beta` included, is the fixture's, byte for byte

### Requirement: Living spec writes
After the merge, `archive` SHALL write each `MergedSpec`'s text to
`<root>/openspec/specs/<capability>/spec.md`, creating its folder, or, for
one with no text, remove that `spec.md`, the folder's `osq.yml` and then the
folder when empty, as `applyOpenSpecDeltas` does. Then it writes the
sidecars. A failed write SHALL fail with `cannot write <path>: <error>`:
the living file's path relative to `<root>` with `/`, even when its folder
could not be created, and the `std::io::Error`'s text.

#### Scenario: Living specs after an archive
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`
- **THEN** it gives an `Output`, and the copy's living specs are as the row says:

| Path under `openspec/specs/` | After the archive |
|---|---|
| `alpha/spec.md` | holds `### Requirement: Alpha one`, `The system SHALL do alpha one, twice.`, `### Requirement: Alpha second` and `### Requirement: Alpha three`, and not `### Requirement: Alpha two` |
| `alpha/osq.yml` | `group: core` and a newline |
| `beta` | absent |
| `gamma/spec.md` | holds `### Requirement: Gamma one` |
| `gamma/osq.yml` | `group: rust` and a newline |
| `epsilon/spec.md` | the fixture's, byte for byte |
| `epsilon/osq.yml` | `group: rust`, `tags:` and `  - moved`, each followed by a newline |

#### Scenario: Living spec write failure
- **WHEN** a test replaces `openspec/specs/gamma` of a fresh scratch copy of `tests/fixtures/project` with a file holding `x`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: cannot write openspec/specs/gamma/spec.md: `, `openspec/specs/gamma` is still the file holding `x`, and the copy still has the folder `openspec/changes/007-sample`

### Requirement: Archive sidecars
After the specs, `archive` SHALL write sidecars as `applyArchiveSidecars`
does. For each `creates` entry with a group, in order, it writes
`group: <group>` and a newline to `<name>/osq.yml` when `<name>/spec.md` is
a file and that `osq.yml` does not exist. An entry is a string, with no
group, or a mapping of string `name` and `group`, both `js_trim`med; any
other entry or a non-list gives none. Then each `osq.yml` under the
change's `specs/<folder>/` is copied to `<folder>/osq.yml`.

#### Scenario: Created sidecars
- **WHEN** a test replaces the `creates` block of the `007-sample` proposal's frontmatter in a fresh scratch copy of `tests/fixtures/project` with the row's YAML, reseals the change by writing its rust-storage `change_folder_seal` text to `.run/approved`, and runs `archive` with the argument `007`
- **THEN** it gives an `Output`, and the row's path under `openspec/specs/` is as the row says:

| `creates` YAML | Path | After the archive |
|---|---|---|
| `creates:` then `  - name: gamma` and `    group: rust` | `gamma/osq.yml` | `group: rust` and a newline |
| `creates:` then `  - name: " gamma "` and `    group: " rust "` | `gamma/osq.yml` | `group: rust` and a newline |
| `creates:` then `  - gamma` | `gamma/osq.yml` | absent |
| `creates:` then `  - name: gamma` | `gamma/osq.yml` | absent |
| `creates:` then `  - gamma` and `  - name: gamma` and `    group: rust` | `gamma/osq.yml` | `group: rust` and a newline |
| `creates:` then `  - 7` and `  - name: gamma` and `    group: rust` | `gamma/osq.yml` | absent |
| `creates: gamma` | `gamma/osq.yml` | absent |
| no `creates` key | `gamma/osq.yml` | absent |
| `creates:` then `  - name: alpha` and `    group: rust` | `alpha/osq.yml` | `group: core` and a newline |
| `creates:` then `  - name: beta` and `    group: rust` | `beta` | absent |
| `creates:` then `  - name: zeta` and `    group: rust` | `zeta` | absent |

### Requirement: Archive move
After the sidecars, `archive` SHALL remove the change's `plan-prompt.md`,
create `<root>/openspec/changes/archive/`, and rename the change folder to
`<folder>` there, or to the first free one of `<folder>-1`, `<folder>-2`
and so on, as `relocateArchivedSpec` does. Its `Output` text SHALL be the
archived folder's path relative to `<root>` with `/` separators.

After the move and the ticked task lines, and before any commit, `archive`
SHALL append one `archived` event to the archived folder's
`.run/events/change.jsonl`, creating the folder and the file when missing,
through rust-core's `Envelope` and `event_line` with the current time, as
`relocateArchivedSpec` does. Its data is `archivePath`, the path the `Output`
names without ` on osq/<folder>`, and nothing else. No other step of osq
appends an `archived` event, so a retried archive commit adds none.

#### Scenario: Archived folder
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`
- **THEN** the output text is `openspec/changes/archive/007-sample`, the copy has no `openspec/changes/007-sample`, the archived folder holds no `plan-prompt.md`, and its `.run/events/change.jsonl` ends with an `archived` event

#### Scenario: Archived event
- **WHEN** a test runs `archive` with the argument `007` on the row's project, built from a fresh scratch copy of `tests/fixtures/project` or as "Worktree archive equals TypeScript's" and "Worktree archive commit fails" build theirs
- **THEN** the row's `.run/events/change.jsonl` holds exactly one `archived` event, whose data is `{"archivePath":"<path>"}` with the row's path and whose timestamp is an ISO 8601 UTC time to the millisecond, at the row's place:

| Project | File read | Path | Place |
|---|---|---|---|
| the copy | the archived folder's | `openspec/changes/archive/007-sample` | last line |
| the copy, with the empty folder `openspec/changes/archive/007-sample` | the archived folder's | `openspec/changes/archive/007-sample-1` | last line |
| the `worktree` case | the one in the tip commit of `osq/007-sample` | `openspec/changes/archive/007-sample` | last line |
| the `hook-fails` case | the archived folder's, uncommitted | `openspec/changes/archive/007-sample` | the line before the last, which is the `regressed` event |

#### Scenario: Archive name taken
- **WHEN** a test creates the empty folders in the row under `openspec/changes/archive/` of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** the output text is the row's, and that folder holds `proposal.md`:

| Existing folders | Output text |
|---|---|
| none | `openspec/changes/archive/007-sample` |
| `007-sample` | `openspec/changes/archive/007-sample-1` |
| `007-sample` and `007-sample-1` | `openspec/changes/archive/007-sample-2` |

### Requirement: Archive task checkboxes
After the move, `archive` SHALL tick only the archived folder's root
`tasks.md`, and only the checkboxes the rust-storage `change_folder_seal`
clears, as TypeScript's archiver does: where a line starts with any spaces
and tabs, a `-`, one or more spaces or tabs and `[ ]`, that space becomes
`x`. A line starts at the text's start and after each LF, CR, U+2028 and
U+2029, as JavaScript's multiline `^`. A `*` bullet, a `tasks.md` in any
subfolder and every other file SHALL keep their bytes. A root `tasks.md`
whose text does not change, or that does not exist, is not written. So
`change_folder_seal` of the archived folder SHALL equal the seal in its
`.run/approved`.

#### Scenario: Ticked task lines
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`
- **THEN** the archived `tasks.md` holds each row's line after the archive, and `notes/tasks.md` and `notes/todo.md` are as their rows say:

| Line before | Line after |
|---|---|
| `- [ ] 1. When alpha changes, alpha does it twice` | `- [x] 1. When alpha changes, alpha does it twice` |
| `  - [ ] an indented item` | `  - [x] an indented item` |
| `* [ ] a star item` | `* [ ] a star item` |
| `-`, a tab, `[ ] a tab after the dash` | `-`, a tab, `[x] a tab after the dash` |
| `- [x] an item already ticked` | `- [x] an item already ticked` |
| `- [ ]no space after the box` | `- [x]no space after the box` |
| `not a list [ ] item` | `not a list [ ] item` |
| `-[ ] no space after the dash` | `-[ ] no space after the dash` |
| `notes/tasks.md`: `- [ ] a nested tasks file keeps its bytes` | `- [ ] a nested tasks file keeps its bytes` |
| `notes/todo.md`: `- [ ] a file not named tasks.md keeps its box` | `- [ ] a file not named tasks.md keeps its box` |

#### Scenario: Line starts
- **WHEN** a test writes the row's text, with no newline at the end, as the `007-sample` change's `tasks.md` in a fresh scratch copy of `tests/fixtures/project`, reseals the change by writing its rust-storage `change_folder_seal` text to `.run/approved`, and runs `archive` with the argument `007`
- **THEN** the archived `tasks.md` holds the row's text after:

| Text before | Text after |
|---|---|
| `- [ ] a` CR LF `- [ ] b` | `- [x] a` CR LF `- [x] b` |
| `- [ ] a` CR `- [ ] b` | `- [x] a` CR `- [x] b` |
| `- [ ] a` U+2028 `- [ ] b` | `- [x] a` U+2028 `- [x] b` |
| `- [ ] a` U+2029 `- [ ] b` | `- [x] a` U+2029 `- [x] b` |
| `x - [ ] a` | `x - [ ] a` |

#### Scenario: Archived seal matches approval
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`, whose change's `.run/approved` holds `sha256:9e4011d19d8c95e04f274c6f9cbdbbea2ae81869c997edd3b30687be72ce2a37`
- **THEN** `change_folder_seal` of `openspec/changes/archive/007-sample` is that same text, and so is the archived `.run/approved`

#### Scenario: Missing root tasks file
- **WHEN** a test deletes the `007-sample` change's root `tasks.md` in a fresh scratch copy of `tests/fixtures/project`, reseals the change, and runs `archive` with the argument `007`
- **THEN** the archive succeeds, the archived folder has no root `tasks.md`, and `notes/tasks.md` is `- [ ] a nested tasks file keeps its bytes` followed by a newline

### Requirement: Archive parity
The files `archive` leaves under `<root>` SHALL be the files TypeScript's
`archiveSpecFolder` in `src/watcher/archiver.ts` leaves for the same
project, byte for byte, apart from the blank line after `## Purpose` in a
living spec the archive creates (rust-specs "Delta merge"), the `archived`
event, whose time and key order differ, and the verify records "Archive verify" writes.

#### Scenario: Golden archive
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`, which holds `verify.cjs` holding `process.exit(0);` and a newline
- **THEN** the copy's files, by path relative to it, are exactly the files of `tests/golden/project`, each byte for byte, once the verify records are taken out of the copy: the archived folder's `.run/logs` folder and every `verify_ran` and `archived` line of its `.run/events/*.jsonl`, an event file left with no line counting as absent; and the copy has no `openspec/specs/beta` and no `openspec/changes/007-sample` folder

### Requirement: Archive record
Before the living spec writes, `archive` SHALL write the change's
`.run/archive-specs.json` as `applyArchiveSpecs` does: a JSON object mapping
`openspec/specs/<folder>/spec.md` and `.../osq.yml`, for each folder under
the change's `specs/`, to the file's text, or `null` when it cannot be read.
It SHALL remove the record before the move. A record that is already there
is a stopped archive's, which "Archive recovery" puts back first.

#### Scenario: Record left by a stopped archive
- **WHEN** a test writes `{}` to `.run/archive-specs.json` in the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, and the archived folder holds no `.run/archive-specs.json`

### Requirement: Archive put-back
When writing the record or a living file fails, `archive` SHALL read the
record back, write each recorded text to its path, creating its folder,
remove each path recorded as `null` and then its folder when empty, and
remove the record, ignoring errors while it does so, as
`restoreArchiveSpecs` does. It SHALL then fail with
`cannot write <path>: <error>`, with the record's path when the record
could not be written.

#### Scenario: Living file that cannot be written
- **WHEN** a test replaces the row's path in a fresh scratch copy of `tests/fixtures/project` as the row says, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: cannot write `, the row's message path and `: `, the replaced path is still as the row made it, the change folder holds no `.run/archive-specs.json`, and every other file and folder of the copy is the fixture's, byte for byte, so `openspec/specs/alpha/spec.md`, `openspec/specs/beta/spec.md` and `openspec/specs/beta/osq.yml` are back and no `openspec/specs/gamma/spec.md` is left:

| Replaced path | Replaced with | Message path |
|---|---|---|
| `openspec/specs/gamma` | a file holding `x` | `openspec/specs/gamma/spec.md` |
| `openspec/specs/epsilon/osq.yml` | an empty folder | `openspec/specs/epsilon/osq.yml` |

#### Scenario: Record that cannot be written
- **WHEN** a test creates an empty folder `.run/archive-specs.json` in the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: cannot write openspec/changes/007-sample/.run/archive-specs.json: `, and every file of the copy is the fixture's, byte for byte, with that empty folder still there

### Requirement: Worktree archive
With `vcs.enabled` on and a change that sits in a tree naming its folder,
`archive` SHALL, after the move, the ticked task lines and the `archived`
event, commit the
archive in that tree as TypeScript's `commitWorktreeArchive` does. With a
`GitVcs` at the tree's root with the config's `timeouts`, it takes every
`path` and every `from` of rust-vcs `status` that equals, or lies under, the
change folder's old path, `openspec/changes/archive` or `openspec/specs`,
each relative to the tree's root with `/`, sorted and without repeats, and
commits them with rust-vcs `commit`, the author `vcs.author`, and the
message made of these lines, each followed by a newline:

- `osq: <id> archived`
- an empty line
- the change's rust-storage `read_change` `title`, or an empty line when it has none
- `archived to <archive path>`
- an empty line
- `Osq-Change: <folder>`

`<id>` is the folder's leading digits, or the whole folder name when it
has none, and `<archive path>` the archived folder's path relative to the
tree's root with `/`. The `Output` text SHALL then be
`<archive path> on osq/<folder>`.

When the commit fails, `archive` SHALL leave the archived folder and the
living specs as they are, record the failure in the archived folder as
TypeScript's `haltWorktreeChange` does for a `commit_failed` halt, and fail
with `osq could not commit the archive of <folder>: <error>`, `<error>`
being the `VcsError`'s display. The record's detail is git's output, the
`output` of `VcsError::Failed` or the display of any other `VcsError`, cut
as TypeScript's `tailVerifyOutput` cuts it with `limits.markerOutputLines`
and `limits.markerLineChars` from the config. `archive` SHALL write
`.run/regressed/change.md` holding `---\nreason: commit_failed\n---\n<detail>\n`,
creating its folder, then append to `.run/events/change.jsonl` one
`regressed` event with the data `task` `change`, `reason` `commit_failed`
and `output` the detail, through rust-core's `Envelope` and `event_line`,
with the current time in ISO 8601 UTC to the millisecond. Both stay
uncommitted. A record that cannot be written leaves the error as it is.

A change in the project root, with vcs on or off, SHALL be archived with
no git call after the lookup, and its `Output` text stays the archived
folder's path.

The verify records "Archive verify" writes are part of the archived folder:
its event files are committed with it, and its `.run/logs` folder ignores
itself.

#### Scenario: Worktree archive equals TypeScript's
- **WHEN** a test builds the scratch repository `openspec/changes/295-rust-archive-worktree/golden/print-archive-worktree-goldens.mjs.txt` describes for the row's case, from `tests/fixtures/project`, with `verify.cjs` holding `process.exit(0);` and a newline in the first commit on `main`, and runs `archive` with the argument `007` on `<scratch>/repo`
- **THEN** it gives an `Output` with the row's text, and the row's tree gives, after `name: ` and the archived folder's name, the same `tip:`, `commit:` and `status:` lines as the row's golden in `tests/fixtures/worktree-golden/`, a copy of `openspec/changes/295-rust-archive-worktree/golden/`, once each line that ends with the archived folder's `.run/events/change.jsonl` is taken out; for the `worktree` case, the files under the tree's `openspec/` are also exactly the files under `tests/golden/project/openspec/`, each byte for byte, once the verify records and the `archived` event are taken out as "Golden archive" takes them out:

| Case | Tree | Output text | Golden |
|---|---|---|---|
| `worktree` | `<scratch>/trees/007-sample` on `osq/007-sample` | `openspec/changes/archive/007-sample on osq/007-sample` | `worktree-007.txt` |
| `taken` | `<scratch>/trees/007-sample` on `osq/007-sample` | `openspec/changes/archive/007-sample-1 on osq/007-sample` | `taken-007.txt` |
| `root` | `<scratch>/repo` on `main` | `openspec/changes/archive/007-sample` | `root-007.txt` |

#### Scenario: Worktree archive commit fails
- **WHEN** a test builds the scratch repository of the `hook-fails` case, with `verify.cjs` holding `process.exit(0);` and a newline in the first commit on `main`, whose `pre-commit` hook prints `refused by hook` and exits 1, and runs `archive` with the argument `007` on `<scratch>/repo`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: osq could not commit the archive of 007-sample: ` and contains `refused by hook`, and `<scratch>/trees/007-sample` on `osq/007-sample` gives the same `name:`, `tree:`, `tip:`, `commit:` and `status:` lines as `archive-fails-007.txt` in `tests/fixtures/commit-failed-golden/`, a copy of `openspec/changes/310-rust-archive-commit-failed/golden/`, written as that folder's script writes them, each event's `timestamp` written `<timestamp>`, with the `tree:` lines leaving out the verify records: every file under `.run/logs` and every `verify_ran` line, and the `archived` event

#### Scenario: Config that does not load
- **WHEN** a test writes `osq.toml` holding `[vcs]`, `enabled = true`, each followed by a newline, to a fresh scratch copy of `tests/fixtures/project`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: ` followed by the display of the error rust-config `load_config` gives for that copy, and every other file and folder of the copy is the fixture's, byte for byte

### Requirement: Archive sync
For a change in an osq worktree, `archive` SHALL, after "Archive gates" and
"Archive recovery" and before "Archive merge", take the default
branch into the change's branch with rust-sync `sync_change`, as
watcher-and-harness "Watcher sync" does before it archives. The request
names the tree's root, the change's folder, `SyncKind::Active`, the default
branch rust-vcs `default_branch` gives with the config's
`vcs.defaultBranch`, or `main`, as its fallback, the config's `vcs`,
`timeouts` and `limits`, and `SyncOptions` with `records: false`,
`verify: true` and `tasks: None`. It SHALL not sync while any folder
rust-storage `read_land_facts` lists in `stacked_on` is missing from the
default branch under `openspec/changes/archive/`.

After a sync that merged, `archive` SHALL read the change again with
rust-storage `read_change` and pass "Archive gates" again before it merges.
A `SyncStop` SHALL leave the change unarchived, write in the change folder
the record "Worktree archive" writes for a failed commit, with the
regression reason named like the stop's reason in place of
`commit_failed` and the stop's message, cut the same way, as the detail,
and fail with the stop's message. A change in the project root SHALL not
sync.

#### Scenario: Archive after the default branch moved
- **WHEN** a test builds a scratch repository whose `main` holds the fixture's living specs, `osq.toml` turning git on, and `verify.cjs` holding `process.exit(0)`, adds the worktree `<scratch>/trees/007-sample` on `osq/007-sample` holding the fixture's change with `.run/base` holding `main`'s commit, committed, then commits the row's change on the row's branch, and runs `archive` with the argument `007` on `<scratch>/repo`
- **THEN** the result and the tree are the row's:

| Commit | Result | Tree |
|---|---|---|
| `other.txt` on `main` | `Output` `openspec/changes/archive/007-sample on osq/007-sample` | the branch's subjects after the approval commit are `osq: 007 sync main` and `osq: 007 archived`, and the worktree holds `other.txt` |
| `notes.txt` holding `branch\n` on `osq/007-sample` and `notes.txt` holding `main\n` on `main` | `Failed` error whose display starts with `archive failed: 007-sample: notes.txt conflict with main` | `openspec/changes/007-sample/.run/regressed/change.md` starts with `---\nreason: sync_conflict\n---\n` and holds `notes.txt` |
| `openspec/specs/alpha/spec.md` with "Alpha one" rewritten on `main` | `Failed` error whose display starts with `archive failed: 007-sample: main changed requirements this change rewrites` | `openspec/changes/007-sample/.run/regressed/change.md` starts with `---\nreason: requirement_changed\n---\n` |

In each `Failed` row, the last line of the change's `.run/events/change.jsonl` is a `regressed` event whose `task` is `change` and whose `reason` is the marker's, no `openspec/changes/archive/007-sample` exists in the worktree, the living specs are the branch's, and the tip of `osq/007-sample` is the commit before `archive` ran.

#### Scenario: Stacked change archives without a sync
- **WHEN** a test builds the repository "Archive after the default branch moved" builds, with the change's `.run/stacked-on` holding `000-base sha256:0\n` committed on `osq/007-sample`, commits `other.txt` on `main`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample on osq/007-sample`, the branch has no `osq: 007 sync main` commit, and the worktree holds no `other.txt`

### Requirement: Archive verify
After "Living spec writes" and "Archive sidecars" and before the record is
removed ("Archive record"), `archive` SHALL run the commands TypeScript's
`checkAndArchiveSpec` runs, in its order: each task's `verify` in task
order, then the proposal's `verify`, then the proposal's `check`, the
trimmed `check` string of the proposal's frontmatter. An empty or missing
command is not run. The *target* of a task's verify is the task's id; the
target of the proposal's verify and of its check is `change`.

Each command SHALL run through rust-harnesses `run_verify`, never
`run_verify_recorded`, with the tree's root as `cwd`, the process
environment as `source_env`, the change folder's absolute path as `change`,
no `diff`, no configured, agent or extra names, the config's
`timeouts.verify_timeout` as the timeout and `timeouts.harness_kill_grace`
as the grace.

Each run SHALL be recorded in the change folder as TypeScript's
`recordVerifyRan` records it. The whole output goes to
`.run/logs/<target>-<n>.log`, `<n>` being one more than the number of
`<target>-<digits>.log` files there, after `.run/logs/.gitignore` is
written holding `*` and a newline when it is missing. Then one `verify_ran`
event is appended to `.run/events/<target>.jsonl` through rust-core's
`Envelope` and `event_line` with the current time: `command`, `exit_code`,
`duration` in seconds with two decimals, as TypeScript rounds it, `log` the log's path relative to the
change folder, and `output` the tail TypeScript's `tailVerifyOutput` keeps
with `limits.marker_output_lines` and `limits.marker_line_chars`, left out
when it is empty; every other field is none. These logs and `verify_ran`
lines are the archive's *verify records*.

A run that exits non-zero or times out SHALL stop the archive. `archive`
then runs no later command, puts the living specs back and removes the
record as "Archive put-back" does, leaves the change folder where it is,
writes `.run/regressed/<target>.md` with rust-storage `write_durable`,
appends one `regressed` event to `.run/events/<target>.jsonl` with `task`
the target, `exit_code`, the same `duration`, `command` and `reason` `verify_red`,
and fails with `<folder>: <what> failed`, `<what>` being
`verify of task <id>`, `change verify` or `check`. The marker holds these
lines, each followed by a newline:

- `---`
- `reason: verify_red`
- `command: ` and the command as a JSON string
- `exit_code: ` and the exit code
- `---`
- `Archive-time task <id> verification failed.`, or `Archive-time change-level verification failed.` for the target `change`
- the excerpt TypeScript's `excerptVerifyOutput` gives for the run's output, the log's relative path and the same two limits: the output's last lines, or `(no output)`, then `Full output: <log>`

#### Scenario: Archive runs every command in order
- **WHEN** a test writes the verifier below to `verify.cjs` in a fresh scratch copy of `tests/fixtures/project`, sets the verify of task 1 to `node verify.cjs one`, of task 2 to `node verify.cjs two` and of the proposal to `node verify.cjs change`, adds `check: node verify.cjs check` to the proposal's frontmatter, seals the change again, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, `calls.txt` in the copy holds the lines `one true <change>`, `two true <change>`, `change true <change>` and `check true <change>` in that order, `<change>` being the absolute path of `openspec/changes/007-sample` in the copy, and the archived folder's `.run/` holds the verify records of the table: each log holds its text, `.run/logs/.gitignore` holds `*` and a newline, and each event file's last lines, before the `archived` event that ends `change.jsonl`, are one `verify_ran` event per log, in the table's order, whose `command` is the row's, whose `exitCode` is 0, whose `log` is the row's, whose `output` is the log's text, whose `duration` is a number, and which has no `task`:

| Command | Log | Log text | Event file |
|---|---|---|---|
| `node verify.cjs one` | `.run/logs/1-1.log` | `ran one\n` | `.run/events/1.jsonl` |
| `node verify.cjs two` | `.run/logs/2-1.log` | `ran two\n` | `.run/events/2.jsonl` |
| `node verify.cjs change` | `.run/logs/change-1.log` | `ran change\n` | `.run/events/change.jsonl` |
| `node verify.cjs check` | `.run/logs/change-2.log` | `ran check\n` | `.run/events/change.jsonl` |

The verifier appends its argument, whether `openspec/specs/gamma/spec.md` exists and `OSQ_CHANGE` to `calls.txt`, prints `ran <argument>`, and exits 1 when a file `red-<argument>` exists beside it:

```js
const fs = require('fs');
const name = process.argv[2];
const merged = fs.existsSync('openspec/specs/gamma/spec.md');
fs.appendFileSync('calls.txt', `${name} ${merged} ${process.env.OSQ_CHANGE}\n`);
console.log(`ran ${name}`);
process.exit(fs.existsSync(`red-${name}`) ? 1 : 0);
```

#### Scenario: Red command stops the archive
- **WHEN** a test builds the copy "Archive runs every command in order" builds, writes the row's empty file beside `verify.cjs`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: 007-sample: ` and the row's text, `calls.txt` holds one line for each of the row's calls and no other, and the change folder's row's marker holds the row's lines after `---\nreason: verify_red\ncommand: "<command>"\nexit_code: 1\n---\n`, `<command>` being `node verify.cjs` and the last call:

| File | Error text | Calls | Marker | Marker's lines after the frontmatter |
|---|---|---|---|---|
| `red-one` | `verify of task 1 failed` | `one` | `.run/regressed/1.md` | `Archive-time task 1 verification failed.\nran one\nFull output: .run/logs/1-1.log\n` |
| `red-two` | `verify of task 2 failed` | `one`, `two` | `.run/regressed/2.md` | `Archive-time task 2 verification failed.\nran two\nFull output: .run/logs/2-1.log\n` |
| `red-change` | `change verify failed` | `one`, `two`, `change` | `.run/regressed/change.md` | `Archive-time change-level verification failed.\nran change\nFull output: .run/logs/change-1.log\n` |
| `red-check` | `check failed` | `one`, `two`, `change`, `check` | `.run/regressed/change.md` | `Archive-time change-level verification failed.\nran check\nFull output: .run/logs/change-2.log\n` |

In each row, the last line of the marker's target's `.run/events/<target>.jsonl` is a `regressed` event whose `task` is the target, whose `reason` is `verify_red`, whose `exitCode` is 1, whose `command` is the marker's and whose `duration` is a number, the line before it is that command's `verify_ran` event with `exitCode` 1, `openspec/changes/007-sample` is still a folder holding no `.run/archive-specs.json`, the copy has no `openspec/changes/archive`, and every file and folder under the copy's `openspec/specs` is the fixture's, byte for byte.

#### Scenario: Command that times out
- **WHEN** a test writes `osq.toml` holding `[timeouts]` and `verifyTimeoutSeconds = 1`, each followed by a newline, to a fresh scratch copy of `tests/fixtures/project`, sets the verify of task 1 to `sleep 30`, seals the change again, and runs `archive` with the argument `007`
- **THEN** within twenty seconds it gives a `Failed` error displayed `archive failed: 007-sample: verify of task 1 failed`, the change's `.run/regressed/1.md` holds `---\nreason: verify_red\ncommand: "sleep 30"\nexit_code: 1\n---\nArchive-time task 1 verification failed.\n(no output)\nFull output: .run/logs/1-1.log\n`, the last `verify_ran` event of `.run/events/1.jsonl` has no `output`, and `.run/events/2.jsonl` is the fixture's

#### Scenario: Empty commands are not run
- **WHEN** a test removes the `verify` line from the frontmatter of both tasks and of the proposal in a fresh scratch copy of `tests/fixtures/project`, seals the change again, removes the copy's `verify.cjs`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, and the archived folder holds no `.run/logs` and a `.run/events/change.jsonl` whose one line is the `archived` event

#### Scenario: Durations in seconds
- **WHEN** a test sets the verify of task 1 to the row's command in a fresh scratch copy of `tests/fixtures/project`, seals the change again, and runs `archive` with the argument `007`
- **THEN** the row's events in the change's `.run/events/1.jsonl` each hold a `duration` of at least 0.3, at most the seconds the test measured around `archive` plus 0.01, and with no more than two decimals:

| Command | Events |
|---|---|
| `sleep 0.3` | the last `verify_ran` |
| `sleep 0.3; exit 1` | the last `verify_ran` and the `regressed` after it, with the same `duration` |

### Requirement: Missing verify paths
Before it runs a command of "Archive verify", `archive` SHALL list the
paths the command names that the tree's root does not hold, as TypeScript's
`missingNamedPaths` does and rust-run "Pre-spawn verify" describes: the
command is split at whitespace outside single or double quotes, the quote
characters dropped; a token names a path when it holds `/` or `\`, does not
start with `-` or `/`, holds no `=` and starts with no URL scheme; a named
path holding `*` or `?` is present when rust-specs `scope_files` gives a
regular file for it, any other when it exists under the root; each missing
path is listed once, in command order.

When the list is not empty, `archive` SHALL not run the command and SHALL
write no verify record for it. It stops the archive as a red run does, with
the regression reason `verify_path_missing`: the `regressed` event holds
`task`, `command`, `reason` and `missing_paths`, and no exit code or
duration, and `archive` fails with
`<folder>: <what> names missing paths: <paths>`, `<what>` as "Archive
verify" names it and `<paths>` joined with a comma and a space. The marker
holds these lines, each followed by a newline:

- `---`
- `reason: verify_path_missing`
- `command: ` and the command as a JSON string
- `---`
- `Archive-time task <id> verification not run; verify names paths that do not exist:`, with `change-level` in place of `task <id>` for the target `change`
- `- <path>` for each missing path

#### Scenario: Command that names a missing path
- **WHEN** a test sets the row's command in a fresh scratch copy of `tests/fixtures/project`, where `tests/a.txt` is a file it writes and no `gone` folder exists, seals the change again, and runs `archive` with the argument `007`
- **THEN** the result is the row's:

| Command set | Result |
|---|---|
| task 2's verify `node verify.cjs gone/b.txt tests/a.txt "gone/c d.txt" gone/b.txt` | `Failed` error displayed `archive failed: 007-sample: verify of task 2 names missing paths: gone/b.txt, gone/c d.txt` |
| the proposal's verify `node verify.cjs gone/*.txt` | `Failed` error displayed `archive failed: 007-sample: change verify names missing paths: gone/*.txt` |
| the proposal's `check` `node verify.cjs gone/b.txt` | `Failed` error displayed `archive failed: 007-sample: check names missing paths: gone/b.txt` |
| task 2's verify `node verify.cjs tests/*.txt -x/gone a=gone/b /gone/b https://gone/b` | `Output` `openspec/changes/archive/007-sample` |

In the first row, the change's `.run/regressed/2.md` holds `---\nreason: verify_path_missing\ncommand: "node verify.cjs gone/b.txt tests/a.txt \"gone/c d.txt\" gone/b.txt"\n---\nArchive-time task 2 verification not run; verify names paths that do not exist:\n- gone/b.txt\n- gone/c d.txt\n`, the last line of `.run/events/2.jsonl` is a `regressed` event whose `task` is `2`, whose `reason` is `verify_path_missing`, whose `missingPaths` are `gone/b.txt` and `gone/c d.txt`, whose `command` is the row's and which has no `exitCode` and no `duration`, that file holds no `verify_ran` event for the row's command, and the change folder holds no `.run/logs/2-1.log`. In the second and third rows the marker is `.run/regressed/change.md` and its fifth line is `Archive-time change-level verification not run; verify names paths that do not exist:`. In each `Failed` row `openspec/changes/007-sample` is still a folder holding no `.run/archive-specs.json`, the copy has no `openspec/changes/archive`, and every file and folder under the copy's `openspec/specs` is the fixture's, byte for byte.

### Requirement: Done reaction
`ArchiveFeature`'s `reacts_to` SHALL give `EventKind::Done`,
`EventKind::DoneManual` and `EventKind::Retry`, in that order, and its
`react` SHALL archive a change whose tasks are all done, as ADR 031
section 1 says. For an event of one of those kinds delivered to a change
folder, with `<line>` the event as rust-core `event_line` writes it
followed by `\n`, `react` SHALL, in order:

1. give an `Output` with empty text and write nothing when the folder is
   not a directory, when it holds a `tasks/<n>.md` with no `.run/done/<n>`
   marker, or when its `.run/archive-tried` holds exactly `<line>`;
2. fail as `<folder> waits for the run of task <n> to end` and write nothing
   when `.run/running/` holds a `<n>.pid`, `<n>` being the first by name: the
   run that wrote the event still commits its task, or a crash left it to be
   finished (rust-run "Ended task recovery"). Delivery keeps its cursor before
   the event, so the archive is tried again once the lock is gone;
3. remove `.run/archive-tried` when it exists, so an archived folder never
   holds it;
4. archive the change as `archive` with the folder's name as its one
   argument does at the reaction's root, as every other archive requirement
   says, gates, sync and verifies included;
5. give an `Output` with empty text when the archive succeeds. When it
   fails, write `<line>` to `.run/archive-tried` through rust-storage
   `write_durable` when the change folder is still a directory, and fail
   with the archive's `FeatureError`, whether or not that write succeeded.

So a failed archive is a reaction failure once per event: delivery leaves
its cursor before the event, the next delivery finds the event remembered,
gives no failure and moves on, and a later `done`, `done_manual` or `retry`
event tries again. What a failed archive records, such as a `verify_red`
marker, is what `archive` records. For an event of any other kind `react`
SHALL give an `Output` with empty text and write nothing.

The reaction SHALL sit in its own module of the crate, and `archive`'s own
run SHALL not change.

#### Scenario: Archive reacts to done events
- **WHEN** a test reads `ArchiveFeature`'s `reacts_to`
- **THEN** it is `[EventKind::Done, EventKind::DoneManual, EventKind::Retry]`

#### Scenario: Last done archives the change
- **WHEN** `react` runs with a `Reaction` for the row's event, at a fresh scratch copy of `tests/fixtures/project` and its change folder `openspec/changes/007-sample`
- **THEN** it gives an `Output` with empty text, `openspec/changes/007-sample` does not exist, and the copy holds the same paths as a second fresh copy on which `archive` ran with the argument `007`, with the same bytes in every file outside `.run/logs/` and `.run/events/`:

| Event |
|---|
| a `done` event whose `task` is `2` |
| a `done_manual` event whose `task` is `2` |
| a `retry` event whose `target` is `change` |

#### Scenario: Open task and other events
- **WHEN** `react` runs for the row's event on a fresh scratch copy of `tests/fixtures/project` after the row's edit to `007-sample`
- **THEN** it gives an `Output` with empty text, and every file and folder of the copy is as it was before `react` ran, byte for byte:

| Edit | Event |
|---|---|
| remove `.run/done/2` | a `done` event whose `task` is `1` |
| remove `.run/done/1` | a `retry` event whose `target` is `1` |
| none | a `dead` event whose `task` is `2` |
| none | a `rejected` event |

#### Scenario: Failed archive is reported once per event
- **WHEN** a test appends the line `More.` to `proposal.md` of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, and runs `react` for a `done` event `A` whose `task` is `2`, then for `A` again, then for a `done` event `B` that differs from `A` only in its timestamp
- **THEN** the first run fails with the `Failed` error displayed as `archive failed: 007-sample changed since it was approved` and leaves `.run/archive-tried` holding `A`'s line and `\n`; the second run gives an `Output` with empty text and changes no file; the third fails with the same error and leaves `.run/archive-tried` holding `B`'s line and `\n`; and after each run `openspec/changes/007-sample` exists and `openspec/changes/archive` does not

#### Scenario: Red verify is recorded as archive records it
- **WHEN** a test writes `process.exit(1);` and a line break to `verify.cjs` at the root of a fresh scratch copy of `tests/fixtures/project`, and runs `react` for a `done` event whose `task` is `2`, then again for the same event
- **THEN** the first run fails with the `Failed` error displayed as `archive failed: 007-sample: verify of task 1 failed`, `007-sample/.run/regressed/1.md` holds the line `reason: verify_red`, and `.run/archive-tried` holds the event's line and `\n`; the second run gives an `Output` with empty text and changes no file

#### Scenario: Successful try leaves no record
- **WHEN** `react` runs for a `done` event whose `task` is `2` on a fresh scratch copy of `tests/fixtures/project` whose `007-sample/.run/archive-tried` holds the text `earlier\n`
- **THEN** it gives an `Output` with empty text, and `openspec/changes/archive/007-sample/.run/archive-tried` does not exist

#### Scenario: Command delivers the last done
- **WHEN** a test runs rust-loop `run_command` with the features `ArchiveFeature` and a test feature listing the command `noop`, which writes nothing, with the invocation of `noop` at a fresh scratch copy of `tests/fixtures/project`
- **THEN** the command's result is `Ok`, the failures and warnings are empty, `openspec/changes/archive/007-sample` exists, and `openspec/changes/007-sample` does not

#### Scenario: Command reports a failed archive once per event
- **WHEN** a test appends the line `More.` to `proposal.md` of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, whose event streams hold two `done` lines, and runs the `run_command` of "Command delivers the last done" four times
- **THEN** the first and second runs each give exactly one failure, displayed as `archive could not handle done for 007-sample: archive failed: 007-sample changed since it was approved`, the third and fourth give none, and the fourth changes no file

#### Scenario: Pass archives a finished change
- **WHEN** a test runs `Loop::pass` twice, with a registry giving `ArchiveFeature` and `LaneMode::OneTask`, at a fresh scratch copy of `tests/fixtures/project`
- **THEN** the first pass's `started`, `failures` and `warnings` are empty, `openspec/changes/archive/007-sample` exists and `openspec/changes/007-sample` does not; the second pass's `failures` and `warnings` are empty and it changes no file under `openspec/`

#### Scenario: Running lock holds the archive
- **WHEN** a test writes `.run/running/2.pid` and `.run/running/1.process.json` in `007-sample` of a fresh scratch copy of `tests/fixtures/project`, runs `react` for a `done` event whose `task` is `2` twice, removes `2.pid`, and runs `react` for the same event again
- **THEN** the first two runs fail with the `Failed` error displayed as `archive failed: 007-sample waits for the run of task 2 to end` and change no file, and the third gives an `Output` with empty text and archives the change

### Requirement: Archive lock
The `archive` command SHALL hold the change's lock from before "Archive
gates" until it ends, as ADR 031 section 3 says: rust-loop
`take_change_lock` on the change folder with `LockHolder::now` of
`HolderKind::Command` and `WhenBusy::for_command` of the config's `timeouts`.
A `ChangeLockError` SHALL fail with its display and write nothing. When the
change folder is no longer a directory once the lock is held, `archive` SHALL
fail with `<folder> was moved while archive waited for its lock; run osq show
<folder> to see where it is` and write nothing.

`react` SHALL not take the lock, since delivery already holds it for the
change (rust-loop "Delivery lock").

Where a scenario of this capability compares files byte for byte, the
change's `.run/delivery.lock` and `.run/.gitignore`, which the lock writes and
git never holds, are left out.

#### Scenario: Archive of a busy change
- **WHEN** a test holds the lock of `007-sample` in a fresh scratch copy of `tests/fixtures/project`, which a stopped archive left as "Stopped archive runs again" says, with the holder `task`, pid 4242, since 1000, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: 007-sample is busy: a task (pid 4242) has held its lock for `, and every file of the copy is as it was, byte for byte

#### Scenario: Change moved while archive waited
- **WHEN** a test holds the lock of `007-sample` in a fresh scratch copy of `tests/fixtures/project` with a `command` holder, runs `archive` with the argument `007`, and from another thread moves the folder to `openspec/changes/archive/007-sample` after 300 milliseconds and then drops the lock
- **THEN** it gives a `Failed` error displayed `archive failed: 007-sample was moved while archive waited for its lock; run osq show 007-sample to see where it is` after 300 milliseconds or more, and `openspec/changes/007-sample` does not exist

### Requirement: Archive recovery
When `.run/archive-specs.json` is a file once "Archive gates" pass, an earlier
archive of the change was stopped halfway, since whoever archives holds the
change's lock. `archive`, from the command and from `react` alike, SHALL then
undo it before "Archive sync" and go on as for any other change: write each
recorded text to its path, creating its folder, remove each path recorded as
`null` and then its folder when empty, and remove the record.

When the record cannot be read as "Archive record" writes it, or a recorded
text cannot be written, `archive` SHALL keep the record and fail with
`<folder> holds .run/archive-specs.json from a stopped archive, and it could
not be put back: <error>`.

An archive that succeeds SHALL leave no `.run/archive-tried` in the archived
folder, from the command as from `react`.

#### Scenario: Stopped archive runs again
- **WHEN** a test leaves `007-sample` in a fresh scratch copy of `tests/fixtures/project` as an archive killed during its verifies leaves it, with `.run/archive-specs.json` holding the living files' texts and `null` for each missing one, and `openspec/specs` as a whole archive writes it, so with no `beta` folder, and archives it as the row says
- **THEN** it succeeds, and the copy holds the same paths as a second fresh copy on which `archive` ran once with the argument `007`, with the same bytes in every file outside `.run/logs/` and `.run/events/`:

| Archived by |
|---|
| `archive` with the argument `007` |
| `react` for a `done` event whose `task` is `2` |

#### Scenario: Stopped archive fails its verify
- **WHEN** a test leaves `007-sample` stopped as "Stopped archive runs again" says, writes `process.exit(1);` and a newline to `verify.cjs`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: 007-sample: verify of task 1 failed`, every file and folder under `openspec/specs` is the fixture's, byte for byte, and the change folder holds no `.run/archive-specs.json`

#### Scenario: Record that cannot be put back
- **WHEN** a test writes the row's text to `.run/archive-specs.json` in the `007-sample` change of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: 007-sample holds .run/archive-specs.json from a stopped archive, and it could not be put back: `, the record still holds the row's text, and every other file of the copy is the fixture's, byte for byte:

| Record |
|---|
| `not json` |
| `{"openspec/specs/alpha":"x"}`, whose path is a folder |

#### Scenario: Stopped archive in a worktree
- **WHEN** a test builds the repository of "Archive after the default branch moved", commits on `main` a new line in `openspec/specs/epsilon/spec.md`, writes `half written` to the same file in the worktree and the file's text before that to the change's `.run/archive-specs.json`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample on osq/007-sample`, the worktree's `openspec/specs/epsilon/spec.md` is `main`'s, and `git status --porcelain` in the worktree prints nothing

#### Scenario: Command archive forgets a failed try
- **WHEN** `archive` runs with the argument `007` on a fresh scratch copy of `tests/fixtures/project` whose `007-sample/.run/archive-tried` holds `earlier` and a newline
- **THEN** `openspec/changes/archive/007-sample` exists and holds no `.run/archive-tried`
