## ADDED Requirements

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
`duration` in whole milliseconds, `log` the log's path relative to the
change folder, and `output` the tail TypeScript's `tailVerifyOutput` keeps
with `limits.marker_output_lines` and `limits.marker_line_chars`, left out
when it is empty; every other field is none. These logs and `verify_ran`
lines are the archive's *verify records*.

A run that exits non-zero or times out SHALL stop the archive. `archive`
then runs no later command, puts the living specs back and removes the
record as "Archive put-back" does, leaves the change folder where it is,
writes `.run/regressed/<target>.md` with rust-storage `write_durable`,
appends one `regressed` event to `.run/events/<target>.jsonl` with `task`
the target, `exit_code`, `duration`, `command` and `reason` `verify_red`,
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
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, `calls.txt` in the copy holds the lines `one true <change>`, `two true <change>`, `change true <change>` and `check true <change>` in that order, `<change>` being the absolute path of `openspec/changes/007-sample` in the copy, and the archived folder's `.run/` holds the verify records of the table: each log holds its text, `.run/logs/.gitignore` holds `*` and a newline, and each event file's last lines are one `verify_ran` event per log, in the table's order, whose `command` is the row's, whose `exitCode` is 0, whose `log` is the row's, whose `output` is the log's text, whose `duration` is a number, and which has no `task`:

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
- **WHEN** a test writes `osq.toml` holding `[timeouts]` and `verifyTimeoutSeconds = 1`, each followed by a newline, to a fresh scratch copy of `tests/fixtures/project`, sets the verify of task 1 to `sleep 5`, seals the change again, and runs `archive` with the argument `007`
- **THEN** within four seconds it gives a `Failed` error displayed `archive failed: 007-sample: verify of task 1 failed`, the change's `.run/regressed/1.md` holds `---\nreason: verify_red\ncommand: "sleep 5"\nexit_code: 1\n---\nArchive-time task 1 verification failed.\n(no output)\nFull output: .run/logs/1-1.log\n`, the last `verify_ran` event of `.run/events/1.jsonl` has no `output`, and `.run/events/2.jsonl` is the fixture's

#### Scenario: Empty commands are not run
- **WHEN** a test removes the `verify` line from the frontmatter of both tasks and of the proposal in a fresh scratch copy of `tests/fixtures/project`, seals the change again, removes the copy's `verify.cjs`, and runs `archive` with the argument `007`
- **THEN** it gives the `Output` `openspec/changes/archive/007-sample`, and the archived folder holds no `.run/logs` and no `.run/events/change.jsonl`

### Requirement: Missing verify paths
Before it runs a command of "Archive verify", `archive` SHALL list the
paths the command names that the tree's root does not hold, as TypeScript's
`missingNamedPaths` does and rust-run "Pre-spawn verify" describes: the
command is split at whitespace outside single or double quotes, the quote
characters dropped; a token names a path when it holds `/` or `\`, does not
start with `-` or `/`, holds no `=` and starts with no URL scheme; a named
path holding `*` or `?` is present when rust-loop `scope_files` gives a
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

## MODIFIED Requirements

### Requirement: Archive parity
The files `archive` leaves under `<root>` SHALL be the files TypeScript's
`archiveSpecFolder` in `src/watcher/archiver.ts` leaves for the same
project, byte for byte, apart from the `archived` event that
`archiveSpecFolder` appends to `.run/events/change.jsonl` and the verify
records "Archive verify" writes.

#### Scenario: Golden archive
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`, which holds `verify.cjs` holding `process.exit(0);` and a newline
- **THEN** the copy's files, by path relative to it, are exactly the files of `tests/golden/project`, each byte for byte, once the verify records are taken out of the copy: the archived folder's `.run/logs` folder and every `verify_ran` line of its `.run/events/*.jsonl`, an event file left with no line counting as absent; and the copy has no `openspec/specs/beta` and no `openspec/changes/007-sample` folder

### Requirement: Archive move
After the sidecars, `archive` SHALL remove the change's `plan-prompt.md`,
create `<root>/openspec/changes/archive/`, and rename the change folder to
`<folder>` there, or to the first free one of `<folder>-1`, `<folder>-2`
and so on, as `relocateArchivedSpec` does. Its `Output` text SHALL be the
archived folder's path relative to `<root>` with `/` separators. It SHALL
NOT append an `archived` event.

#### Scenario: Archived folder
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`
- **THEN** the output text is `openspec/changes/archive/007-sample`, the copy has no `openspec/changes/007-sample`, the archived folder holds no `plan-prompt.md`, and its `.run/events/change.jsonl` holds no `archived` event

#### Scenario: Archive name taken
- **WHEN** a test creates the empty folders in the row under `openspec/changes/archive/` of a fresh scratch copy of `tests/fixtures/project` and runs `archive` with the argument `007`
- **THEN** the output text is the row's, and that folder holds `proposal.md`:

| Existing folders | Output text |
|---|---|
| none | `openspec/changes/archive/007-sample` |
| `007-sample` | `openspec/changes/archive/007-sample-1` |
| `007-sample` and `007-sample-1` | `openspec/changes/archive/007-sample-2` |

### Requirement: Worktree archive
With `vcs.enabled` on and a change that sits in a tree naming its folder,
`archive` SHALL, after the move and the ticked task lines, commit the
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
- **THEN** it gives an `Output` with the row's text, and the row's tree gives, after `name: ` and the archived folder's name, the same `tip:`, `commit:` and `status:` lines as the row's golden in `tests/fixtures/worktree-golden/`, a copy of `openspec/changes/295-rust-archive-worktree/golden/`, once each line that ends with the archived folder's `.run/events/change.jsonl` is taken out; for the `worktree` case, the files under the tree's `openspec/` are also exactly the files under `tests/golden/project/openspec/`, each byte for byte, once the verify records are taken out as "Golden archive" takes them out:

| Case | Tree | Output text | Golden |
|---|---|---|---|
| `worktree` | `<scratch>/trees/007-sample` on `osq/007-sample` | `openspec/changes/archive/007-sample on osq/007-sample` | `worktree-007.txt` |
| `taken` | `<scratch>/trees/007-sample` on `osq/007-sample` | `openspec/changes/archive/007-sample-1 on osq/007-sample` | `taken-007.txt` |
| `root` | `<scratch>/repo` on `main` | `openspec/changes/archive/007-sample` | `root-007.txt` |

#### Scenario: Worktree archive commit fails
- **WHEN** a test builds the scratch repository of the `hook-fails` case, with `verify.cjs` holding `process.exit(0);` and a newline in the first commit on `main`, whose `pre-commit` hook prints `refused by hook` and exits 1, and runs `archive` with the argument `007` on `<scratch>/repo`
- **THEN** it gives a `Failed` error whose display starts with `archive failed: osq could not commit the archive of 007-sample: ` and contains `refused by hook`, and `<scratch>/trees/007-sample` on `osq/007-sample` gives the same `name:`, `tree:`, `tip:`, `commit:` and `status:` lines as `archive-fails-007.txt` in `tests/fixtures/commit-failed-golden/`, a copy of `openspec/changes/310-rust-archive-commit-failed/golden/`, written as that folder's script writes them, each event's `timestamp` written `<timestamp>`, with the `tree:` lines leaving out the verify records: every file under `.run/logs` and every `verify_ran` line

#### Scenario: Config that does not load
- **WHEN** a test writes `osq.toml` holding `[vcs]`, `enabled = true`, each followed by a newline, to a fresh scratch copy of `tests/fixtures/project`, and runs `archive` with the argument `007`
- **THEN** it gives a `Failed` error displayed `archive failed: ` followed by the display of the error rust-config `load_config` gives for that copy, and every other file and folder of the copy is the fixture's, byte for byte
