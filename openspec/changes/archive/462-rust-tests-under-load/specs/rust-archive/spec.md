# Spec Delta: rust-archive

## MODIFIED Requirements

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
