# rust-run Specification

## Purpose
The run feature hands one task at a time of an approved change to an executor and verifies it. It holds the feature's logic, its command, its route and its loop hooks, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/run/** -->
The rust-run capability SHALL own the `osq-feature-run` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Run crate ownership
- **WHEN** file ownership is resolved for the run feature
- **THEN** system maps `crates/features/run/**` to rust-run

### Requirement: Executor prompt
`executor_prompt(project_root: &Path, change: &Path, task: &str, prior:
&PriorAttempt) -> Result<String, SpecsError>` in `osq-feature-run` SHALL
return the prompt TypeScript's `buildExecutorPrompt` builds for task `task`
of the change folder `change` under `project_root`, with the default
config. It reads `tasks/<task>.md` with `read_task_file`, failing with its
error, and joins the lines by `\n` with no final newline, every path
relative to `project_root`.

#### Scenario: Executor prompts equal TypeScript's
- **WHEN** `executor_prompt` runs on a fresh copy of `crates/features/run/tests/fixtures/prompt-project/` as the project root, with the row's change folder under `openspec/changes/`, task and prior attempt, after writing `## Changed\n\n- Earlier attempt.\n\nTouched: none\n` to `.run/results/<task>.md` of the change folder when the row says so; the long output is the lines `line <i>: é verify failed` for `i` from 1 to 120, joined by `\n`
- **THEN** it returns exactly the text of the row's golden file in `crates/features/run/tests/fixtures/prompt-golden/`, which TypeScript's `buildExecutorPrompt` printed for the same inputs:

| Golden | Change | Task | Attempt | Reason | Output | Result file |
|---|---|---|---|---|---|---|
| `sample-1-first.txt` | `001-sample` | `1` | 1 | none | none | no |
| `sample-2-retry.txt` | `001-sample` | `2` | 3 | `verify_red` | the long output | yes |
| `sample-1-blank-output.txt` | `001-sample` | `1` | 2 | none | `  \n\t` | no |
| `bare-1-result.txt` | `002-bare` | `1` | 1 | none | none | yes |
| `bare-1-short-output.txt` | `002-bare` | `1` | 2 | `change_verify_red` | `error: one\nerror: two` | no |

#### Scenario: Missing task file
- **WHEN** `executor_prompt` runs on a fresh copy of the prompt fixture with the change `001-sample`, the task `9` and the default prior attempt
- **THEN** it returns the `SpecsError` that `read_task_file` gives for `openspec/changes/001-sample/tasks/9.md`

### Requirement: Prompt spec lists
The prompt SHALL list, as `deltaSpecPaths` and `livingSpecPaths` do, under
`Delta Specs:` each directory directly under `<change>/specs` as
`<change>/specs/<name>/spec.md`, and under `Living Capability Specs:` each
existing `openspec/specs/<name>/spec.md` for the trimmed, non-blank
`features.reads` names and the delta names, each once. Names are in byte
order. An empty list is left out with its blank line and heading. A
proposal `read_proposal` refuses gives no reads.

#### Scenario: Spec lists of the prompt fixture
- **WHEN** `executor_prompt` runs on the prompt fixture for task `1` of each row's change with the default prior attempt; `001-sample` reads `beta`, ` gamma ` and `beta`, writes the deltas `alpha` and `zeta` and holds the file `specs/notes.md`, and the living specs are `alpha`, `beta` and `omega`
- **THEN** the prompt lists the row's paths:

| Change | Delta Specs | Living Capability Specs |
|---|---|---|
| `001-sample` | `openspec/changes/001-sample/specs/alpha/spec.md`, `openspec/changes/001-sample/specs/zeta/spec.md` | `openspec/specs/alpha/spec.md`, `openspec/specs/beta/spec.md` |
| `002-bare` | none, the section left out | none, the section left out |

### Requirement: Prompt capability rules
The prompt SHALL give `Capability Rules:` after the seven executor steps,
as `extractCapabilityRules` does: one `- <capability>: <title> —
<statement>` line, or `- <capability>: <title>` for an empty statement,
per `### Requirement:` line of each delta `spec.md`, capabilities in byte
order and requirements in file order. A requirement whose living spec has
one of the same title and statement is left out, and with no line the
section is left out.

#### Scenario: Capability rules of the prompt fixture
- **WHEN** `executor_prompt` runs on the prompt fixture for task `1` of `001-sample` with the default prior attempt
- **THEN** its `Capability Rules:` section holds exactly these lines, in this order, `Shared rule` being left out since its statement equals the living one:

| Line |
|---|
| `- alpha: New rule — The alpha capability SHALL do the new thing across lines.` |
| `- alpha: Bare rule` |
| `- alpha: Changed rule — The alpha capability SHALL do the new thing instead.` |
| `- alpha: Old rule — **Reason**: New rule replaces it. **Migration**: Use New rule.` |
| `- zeta: Code ownership — The zeta capability SHALL own the \`zeta\` crate.` |

### Requirement: Prompt requirement statements
A requirement's statement SHALL be its text after the header line, up to
the next line starting `### ` or `##` and whitespace other than `#`, cut
before the first line starting `####`, with every HTML comment removed,
each run of JavaScript `\s` whitespace made one space, and the ends
trimmed. Its title is the header line's text after `Requirement:`,
trimmed. The living spec read is `openspec/specs/<capability>/spec.md`;
when it is missing, every rule of the capability is kept.

#### Scenario: Requirement statements
- **WHEN** the capability rules are built from a delta `spec.md` holding the row's requirement
- **THEN** the rule's statement is the row's:

| Requirement text after `### Requirement: New rule` | Statement |
|---|---|
| `\n<!-- source: a/** -->\nThe rule SHALL do\nthe thing   across\tlines.\n\n#### Scenario: S\n- x` | `The rule SHALL do the thing across lines.` |
| `\n#### Scenario: S\n- x` | empty |
| `\nFirst <!-- a\nb --> part.\n\n## REMOVED Requirements` | `First part.` |
| `\nOne\u{a0}two\u{feff}three` | `One two three` |

### Requirement: Prompt prior context
`PriorAttempt` SHALL hold `attempt: u32`, `reason` and `output`, both
`Option<String>`, by default attempt 1 with neither. As
`priorContextLines` does, the prompt gives a blank line, `Prior Context:`
and `- Prior Attempt: <n>` when the attempt is over 1, the reason is not
empty, the output is not blank or the task's result file exists; then
`- Prior Failure: <reason>`, `- Prior Failure Output:` with each output
line indented two spaces, and `- Prior Result: <path>`, each when it
applies.

#### Scenario: Prior context of the prompt fixture
- **WHEN** `executor_prompt` runs as the rows of "Executor prompts equal TypeScript's" say
- **THEN** the prompt's prior context is the row's:

| Golden | Prior context lines |
|---|---|
| `sample-1-first.txt` | none |
| `sample-1-blank-output.txt` | `Prior Context:`, `- Prior Attempt: 2` |
| `bare-1-result.txt` | `Prior Context:`, `- Prior Attempt: 1`, `- Prior Result: openspec/changes/002-bare/.run/results/1.md` |
| `bare-1-short-output.txt` | `Prior Context:`, `- Prior Attempt: 2`, `- Prior Failure: change_verify_red`, `- Prior Failure Output:`, `  error: one`, `  error: two` |

### Requirement: Prompt output bound
The prior failure output SHALL be bounded as TypeScript bounds it: an
output longer than 2000 UTF-16 code units keeps its first 2000 code units
followed by `…`, and a shorter one is kept whole.

#### Scenario: Output bounds
- **WHEN** the prompt's prior failure output is the row's text, given with attempt 2
- **THEN** the lines after `- Prior Failure Output:` hold the row's kept text:

| Output | Kept text |
|---|---|
| 2000 `a` characters | the 2000 characters |
| 2001 `a` characters | 2000 `a` characters and `…` |
| 1999 `a` characters and `é` | the whole output |
| 1999 `a` characters, `é` and `b` | 1999 `a` characters, `é` and `…` |

### Requirement: Task checkbox tick
`tick_task_checkbox(content: &str, task: &str) -> String` in
`osq-feature-run` SHALL tick a task's checkbox in `tasks.md` text as
TypeScript's `tickTaskCheckboxContent` does. A `- [ ]` item ticks when its
leading `<n>.` or `<n>)` equals the task's number, or, with no number, when
the nearest `## ` heading above starts with that number. A `## ` heading not
starting with a number ends the section. Ticked items, a task that is not a
number, and no match leave the text unchanged.

#### Scenario: Ticked task lists
- **WHEN** `tick_task_checkbox` runs on the row's text and task, where `\n` is a newline
- **THEN** it returns the row's text:

| Text | Task | Result |
|---|---|---|
| `# Tasks\n\n- [ ] 1. A\n- [ ] 2. B\n` | `2` | `# Tasks\n\n- [ ] 1. A\n- [x] 2. B\n` |
| `- [ ] 1) A\n` | `1` | `- [x] 1) A\n` |
| `  - [ ] 01. A` | `1` | `  - [x] 01. A` |
| `## 1. Setup\n\n- [ ] A\n- [ ] B\n## 2. More\n- [ ] C\n` | `1` | `## 1. Setup\n\n- [x] A\n- [x] B\n## 2. More\n- [ ] C\n` |
| `## 1. Setup\n## Notes\n- [ ] A\n` | `1` | `## 1. Setup\n## Notes\n- [ ] A\n` |
| `- [X] 1. A\n- [ ] 1. again\n` | `1` | `- [X] 1. A\n- [x] 1. again\n` |
| `- [ ] 1. A\n` | `x` | `- [ ] 1. A\n` |
| `- [ ] 2. A\n` | `1` | `- [ ] 2. A\n` |

### Requirement: Run feature
`osq-feature-run` SHALL expose `RunFeature`, a unit struct implementing
core's `Feature`, named `run`, with one command named `run`, the summary
`run one task of an approved change once` and the usage `<id> <task>`.
`run` refuses another command with `FeatureError::unknown_command`, and an
argument count other than two with `FeatureError::usage("run", "expected
<id> <task>")`, before it reads any file.

#### Scenario: Run feature calls
- **WHEN** a test reads `RunFeature`'s name and commands, and runs the row's invocation on a root with no `openspec/` folder
- **THEN** the name is `run`, the one command is `run` with that summary and usage, and the invocation gives the row's error:

| Invocation | Error |
|---|---|
| `run` with args `1` | `usage of run: expected <id> <task>` |
| `run` with args `1`, `1`, `x` | `usage of run: expected <id> <task>` |
| `approve` with args `1` | `unknown command: approve` |

### Requirement: Run refusals
Before it writes anything, `run` SHALL load `osq.toml`, then find the first
active change matching the id as rust-approve "Approve lookup" does, and
refuse with `FeatureError::failed("run", ..)` and the text "Run refusal
texts" gives: a config error, no matching change, no `tasks/<task>.md`, an
executor harness that rust-config "Startable harnesses" says osq cannot start, and a root outside git. For a change in
an osq worktree it then runs "Commit catch-up" and "Worktree checks".
It then refuses, with the texts "Run refusal texts" gives, a task holding
`.run/done/<task>`, `.run/dead/<task>.md` or `.run/regressed/<task>.md`,
and a lock another run holds. An adoptable task (rust-run "Run lock") SHALL
skip the catch-up, the worktree checks and these marker refusals, as "Task
adoption" says. `run` SHALL find the change with rust-storage
`find_change` with `slug` false and the active location, as rust-storage
"Change id lookup" says, in its worktree's listing or the root's, and the
no-matching-change refusal SHALL have the `find_change` error's display as
its text: rust-core "Change not found"'s text for the id as given, or, when
rust-core `parse_change_id` refuses the id, the `ChangeIdError`'s display.

#### Scenario: Run refusal texts
- **WHEN** `run` runs with the arguments `1`, `1` on a copy of the run fixture made as "Run outcomes" says, changed as the row says
- **THEN** it fails with the row's text after `run failed: `, and the change folder's files and the git status are as they were before the run:

| Change | Text |
|---|---|
| `osq.toml` holds `[vcs]` with `enabled = "yes"` | `vcs.enabled must be a boolean` |
| arguments `9`, `1` | `no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` |
| arguments `1`, `7` | `Task 7 not found in 001-a` |
| `osq.toml` names the executor harness `codex` | `Rust run supports only the pi, opencode and claude harnesses, not codex` |
| `.git` removed | `Rust run needs a git repository at <root>` |
| `.run/done/1` exists | `Task 1 of 001-a is done; nothing to run` |
| `.run/dead/1.md` exists | `Task 1 of 001-a is dead; nothing to run` |
| `.run/regressed/1.md` exists | `Task 1 of 001-a is regressed; nothing to run` |
| `.run/running/1.pid` exists | `Task 1 of 001-a is already running` |

#### Scenario: Run refuses an id that is not a change id
- **WHEN** `run` runs with the row's arguments on a copy of the run fixture made as "Run outcomes" says
- **THEN** it fails with the row's text after `run failed: `, and the change folder's files and the git status are as they were before the run:

| Arguments | Text |
|---|---|
| `1]`, `1` | `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `001-a-x`, `1` | `no change matches "001-a-x"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Run lock
Once the refusals pass, `run` SHALL create `.run/running/<task>.pid`
holding `{"pid":<process id>,"startedAt":<epoch ms>}` only when the file
does not exist, as TypeScript's `acquireLock` does, and SHALL remove it
when the run ends, unless the run keeps the task.

A run keeps the task when it gives an error after the harness exited while
the task has no `.run/dead/<task>.md` and the change no
`.run/regressed/change.md`: a git command passed its limit, for example. It
then leaves the lock and the task's output files as they are, writes no
marker, and gives the error. The next `run` of the task takes the lock over
and finishes the task from its files, without starting the harness again.
Every other ending removes the lock: a done or dead task, a halted change, and
an error before the harness exited or when it never started. A kept lock still
ages as "Lock reaping" of rust-loop says, so a task whose end never succeeds
dies as `timeout`.

When the file exists, `run` SHALL take the lock over only when the task is
adoptable: the lock reads as that object, its `pid` is this process's own
or `/proc/<pid>` does not exist, and `.run/output/<task>.jsonl` exists in
the change folder. It takes the lock over so that only one of two runs can:
it renames the file to `.run/running/<task>.pid.adopting`, writes its own
lock as a new file, and removes the renamed one. It then adopts the task as
rust-run "Task adoption" says. Every other existing lock, and a rename that
finds no file, SHALL fail as before with `Task <task> of <folder> is
already running`, changing nothing.

#### Scenario: Lock removed after a run
- **WHEN** a test runs each "Run outcomes" row
- **THEN** after every run, `.run/running/1.pid` does not exist

#### Scenario: Locks that are not taken over
- **WHEN** a test writes the row's `.run/running/1.pid` and `.run/output/1.jsonl` and runs task 1
- **THEN** the run fails as `run failed: Task 1 of 001-a is already running`, the lock's bytes are unchanged, and no event file is written:

| Lock | `.run/output/1.jsonl` |
|---|---|
| `{"pid":<the pid of a program the test runs>,"startedAt":<now>}` | an empty file |
| `{"pid":<a pid that has exited>,"startedAt":<now>}` | missing |
| `not json` | an empty file |

#### Scenario: Slow git keeps a finished task
- **WHEN** a test builds the repository "Worktree run finds its tree" builds with `gitSeconds = 3` under `[timeouts]` and `core.fsmonitor` naming a script that sleeps 8 seconds once, when the row's file exists in the worktree, then runs task 1 twice
- **THEN** the first run fails with a message that holds `status`, `.run/running/1.pid` and `.run/output/1.jsonl` stay, and `.run/done/1` exists as the row says; the second run gives `Task 1 of 001-a done\n`; `.run/events/1.jsonl` holds one `started`, one `exited` and one `done` line; the lock and the output file are gone; `.run/regressed` does not exist; and the branch `osq/001-a` gained a commit:

| Slow once this exists | `.run/done/1` after the first run |
|---|---|
| `.run/results/1.md` | no |
| `.run/done/1` | yes |

#### Scenario: Refused commit lets go
- **WHEN** a test runs task 1 as "Verified task commit fails" does
- **THEN** `.run/regressed/change.md` exists, and `.run/running/1.pid` and `.run/output/1.jsonl` do not

### Requirement: Run approval check
Before it starts the executor, `run` SHALL compare the trimmed
`.run/approved` with the change folder's seal from rust-storage
`change_folder_seal`. A missing marker or a different seal kills the task
with the reason `spec_conflict` and TypeScript's `runTask` marker texts.

#### Scenario: Approval conflicts
- **WHEN** `run` runs on the run fixture with the row's `.run/approved`
- **THEN** it fails with `task 1 of 001-a died: spec_conflict` after `run failed: `, starts no executor, and `.run/dead/1.md` is the row's text, where `<s>` is the folder's seal and `\n` a newline:

| `.run/approved` | `.run/dead/1.md` |
|---|---|
| missing | `---\nreason: spec_conflict\n---\nSpec has not been approved (missing .run/approved).\n` |
| `sha256:old` and a newline | `---\nreason: spec_conflict\napproved_hash: "sha256:old"\ncurrent_hash: "<s>"\n---\nChange folder modified after approval. Expected sha256:old, computed <s>.\n` |

### Requirement: Dead record
A task that dies SHALL get `.run/dead/<task>.md` with the reason in its
frontmatter, then one `dead` event `{"task":"<task>","reason":"<reason>"}`
appended to `.run/events/<task>.jsonl` through core's `event_line`, with
the UTC time as `YYYY-MM-DDTHH:MM:SS.mmmZ`. `run` then fails with `task
<task> of <folder> died: <reason>`. Events reach TypeScript's readers as
they are (ADR 025).

#### Scenario: Dead event
- **WHEN** a test runs each "Run outcomes" row whose result is a reason
- **THEN** the last line of `.run/events/1.jsonl` parses with core's `parse_event_line` as a `dead` event for task `1` with the row's reason

### Requirement: Executor start
`run` SHALL start the executor's harness once through the runners kernel's
`run_task` with the harness "Executor harness" picks, the executor role, no
start retries, the task timeout, the process environment and
`executor_prompt` for the attempt "Run attempts" gives. It appends `started` with that attempt, each harness
event, then `exited`. A failed start or a nonzero exit kills it as
`crashed`, a timeout as `timeout`, unless the result file was written
during the start. A usage limit pauses it as "Run usage pause" says.

#### Scenario: Executor exits
- **WHEN** a test runs the "Run outcomes" rows `crash` and `crash-after-result`
- **THEN** `.run/events/1.jsonl` holds a `started` event with the harness `pi` and attempt 1, then an `exited` event with exit code 3; `crash` dies as `crashed`, and `crash-after-result` has an `exit_continued` event after `exited` and is done

### Requirement: Run scope audit
`run` SHALL read git status before and after the start, with a `GitVcs` that
has the config's `timeouts`, hash each listed
file, and audit, with core's `audit_scope`, each path whose code or hash
changed. The test folders are `tests` and `benches` beside the nearest
`Cargo.toml` of each path, and the lock rules are Rust's and TypeScript's.
An outside path gives a `scope_violation` event and death; otherwise a
frozen test kills the task as `undeclared_test_change`.

#### Scenario: Scope outcomes
- **WHEN** a test runs the "Run outcomes" rows `outside` and `frozen`
- **THEN** `outside` dies as `scope_violation`, with a `scope_violation` event whose files are `other.txt` and a dead marker whose body is `other.txt`, and `frozen` dies as `undeclared_test_change`, with a dead marker listing `- src/tests/old.rs`

### Requirement: Run verdict
After the audit, `run` SHALL kill the task as `no_result` without
`.run/results/<task>.md`, as `blocked` when its `## Blocked` section has
text, then run the task's verify and the proposal's verify with
rust-harnesses `run_verify`, appending a `verify_ran` event to the task's
and to `change.jsonl`, and kill it as `verify_red` or `change_verify_red`
when one fails.

Each verify's whole output SHALL go to the next free
`.run/logs/<target>-<n>.log` of the change folder, where `<target>` is the
task for the task's verify and `change` for the proposal's, and `<n>` is
one more than the count of `<target>-<digits>.log` files already there,
with a `.gitignore` holding `*` and a newline written in `.run/logs/` when
it is missing, as TypeScript's `writeVerifyLog` does. The `verify_ran`
event SHALL hold that path as `log`, and as `output` the tail TypeScript's
`tailVerifyOutput` keeps with `limits.markerOutputLines` and
`limits.markerLineChars` from the config, with no `output` when the tail
is empty. On a first attempt the "Pre-spawn verify" log is already there,
so the task's verify writes the task's second log.

A dead marker's body SHALL hold the excerpt TypeScript's
`excerptVerifyOutput` builds with the same two limits and the log path as
its source: the lines from the last line that starts with `✖ failing
tests:` after its leading whitespace, or else the last
`limits.markerOutputLines` lines, after trailing whitespace is dropped,
each cut to `limits.markerLineChars` characters followed by `… (<rest>
more characters)`, then `Full output: <log>`. Empty output gives `(no
output)` in place of the lines. A red task verify that did not time out
and printed nothing gives the excerpt of `Process exited with code
<code>`, as TypeScript does. A timed-out task verify keeps the excerpt of
its output under `Watcher independent verify timed out:`. No tail size is
a constant in the run crate.

The marker's frontmatter SHALL hold the verify's command as a JSON string
after `command: `, so it reads back as the task or the proposal gives it,
whatever characters it holds. This also holds for the marker of "Pre-spawn
verify".

#### Scenario: Run outcomes
- **WHEN** `run` runs with the arguments `1`, `1` on a git repository made in a new folder under `CARGO_TARGET_TMPDIR` from `crates/features/run/tests/fixtures/run-project/`, all committed, with an `osq.toml` naming the executor harness `pi` and the crate's fake pi as `pi.bin`, `.run/approved` holding the change folder's seal, and `fake-pi-mode` holding the row's mode
- **THEN** the task ends as the row says:

| Mode | The fake pi | Result |
|---|---|---|
| `done` | writes `src/a.txt` and the result file | done |
| `no-file` | writes the result file | `verify_red` |
| `breaks-change` | writes `src/a.txt`, `src/broken.txt` and the result file | `change_verify_red` |
| `no-result` | writes `src/a.txt` | `no_result` |
| `blocked` | writes `src/a.txt` and a result file with `## Blocked` holding `need a key` | `blocked` |
| `outside` | writes `src/a.txt`, `other.txt` and the result file | `scope_violation` |
| `frozen` | writes `src/a.txt`, changes `src/tests/old.rs` and writes the result file | `undeclared_test_change` |
| `crash` | exits 3 | `crashed` |
| `crash-after-result` | writes `src/a.txt` and the result file, then exits 3 | done |

#### Scenario: Verify output from the config
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose `osq.toml` also holds the row's settings, whose task 1 or proposal has the row's shell command as its `verify`, and whose `.run/approved` holds the change folder's new seal
- **THEN** the task dies with the row's reason, the dead marker's text after its closing `---` line is the row's body, the last `verify_ran` event of the row's stream holds the row's `output`, or none, and `log` `.run/logs/<log>`, that log holds the command's whole output, and `.run/logs/.gitignore` holds `*` and a newline, where `\n` stands for a newline and every body ends with one:

| Settings | Verify | Command | Reason | Body | Stream | `output` | Log |
|---|---|---|---|---|---|---|---|
| `markerOutputLines = 2`, `markerLineChars = 5` under `[limits]` | task | `printf 'one\ntwo\nthree-long\n'; exit 1` | `verify_red` | `Watcher independent verify failed:\ntwo\nthree… (5 more characters)\nFull output: .run/logs/1-2.log\n` | `1.jsonl` | `two\nthree… (5 more characters)` | `1-2.log` |
| none | task | `printf 'ok\n'; exit 1` | `verify_red` | `Watcher independent verify failed:\nok\nFull output: .run/logs/1-2.log\n` | `1.jsonl` | `ok\n` | `1-2.log` |
| none | task | `exit 1` | `verify_red` | `Watcher independent verify failed:\nProcess exited with code 1\nFull output: .run/logs/1-2.log\n` | `1.jsonl` | none | `1-2.log` |
| `markerOutputLines = 1` under `[limits]` | task | `printf 'a\n✖ failing tests:\nb\nc\n'; exit 1` | `verify_red` | `Watcher independent verify failed:\n✖ failing tests:\nb\nc\nFull output: .run/logs/1-2.log\n` | `1.jsonl` | `c` | `1-2.log` |
| `markerOutputLines = 2` under `[limits]`, `taskTimeoutSeconds = 1` under `[timeouts]` | task | `printf 'x\ny\nz\n'; sleep 5` | `verify_red` | `Watcher independent verify timed out:\ny\nz\nFull output: .run/logs/1-2.log\n` | `1.jsonl` | `y\nz` | `1-2.log` |
| `markerOutputLines = 2` under `[limits]` | proposal | `printf 'one\ntwo\nthree\n'; exit 2` | `change_verify_red` | `Change-level verification failed after task verification passed.\ntwo\nthree\nFull output: .run/logs/change-1.log\n` | `change.jsonl` | `two\nthree` | `change-1.log` |

#### Scenario: Marker command reads back
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose task 1 has the row's `verify_starts` and verify, whose proposal has the row's verify, whose `osq.toml` also holds the row's settings, and whose `.run/approved` holds the change folder's new seal
- **THEN** the task dies with the row's reason, and rust-specs `parse_frontmatter` reads `.run/dead/1.md` with that `reason` and with the command of the row's red verify as `command`:

| Red verify | `verify_starts` | Task verify | Proposal verify | Settings | Reason |
|---|---|---|---|---|---|
| task | `any` | `test "a\b" = "c"` | `true` | none | `verify_red` |
| task | `any` | `echo "a: b"; sleep 5` | `true` | `taskTimeoutSeconds = 1` under `[timeouts]` | `verify_red` |
| proposal | `any` | `true` | `node -e "process.exit(1)"` | none | `change_verify_red` |
| pre-spawn | `green` | `test "a" = "c"` | `true` | none | `verify_precondition` |

### Requirement: Done record
A task whose verdict passes SHALL get `.run/done/<task>` written with
rust-storage `write_done_marker`, with rust-storage `task_scope_hash` of the
tree's root and the task file's `scope` and the UTC time as
`YYYY-MM-DDTHH:MM:SS.mmmZ`, then a `done` event `{"task":"<task>"}` in
`.run/events/<task>.jsonl`, and its checkbox ticked in `tasks.md` with
`tick_task_checkbox`. `run` then returns `Task <task> of <folder> done` and
a newline.

#### Scenario: Done task
- **WHEN** a test runs the "Run outcomes" row `done`
- **THEN** the output is `Task 1 of 001-a done\n`, `.run/done/1` ends with `---\n`, one time and a newline, rust-storage `read_done_scope` of it gives the `hash` of `task_scope_hash` of the project and the scope `src/**`, the last event of `.run/events/1.jsonl` is `done` for task `1`, `change.jsonl` holds a `verify_ran` event, and `tasks.md` reads `- [x] 1. When run, it works`

### Requirement: Run attempts
Before it starts pi, `run` SHALL read the task's retry context with
rust-storage `read_retry_context` of the change folder and the task, as
TypeScript's `spawnTaskAgent` does, and hand `executor_prompt` a
`PriorAttempt` holding that attempt, capped at `u32::MAX`, its reason and
its output. The `started` event's `attempt` is that attempt.

#### Scenario: Prior context handed to pi
- **WHEN** a test runs task `1` of a committed scratch copy of the run fixture, with `pi.bin` naming a fake pi that saves the prompt it is given outside the project and then does what the fake pi's `done` mode does, after writing the row's `.run/events/1.jsonl` lines and `.run/dead/` markers as "Retry contexts" in rust-storage writes them
- **THEN** the task is done, its `started` event has the row's attempt, the saved prompt equals `executor_prompt` of the fixture change and task `1` with a `PriorAttempt` of the row's attempt, reason and output, and the prompt's prior context is the row's:

| Run | Lines | Markers | Attempt | Prior context lines |
|---|---|---|---|---|
| first | no event file | none | 1 | none |
| after a retry | `retry 2` | `1.1.md` holding `<marker>` | 2 | `Prior Context:`, `- Prior Attempt: 2`, `- Prior Failure: verify_red`, `- Prior Failure Output:`, `  error: one` |
| after a requeued recertification | `requeued {"attempt":3,"reason":"scope_regression","output":"fail\n"}` | none | 3 | `Prior Context:`, `- Prior Attempt: 3`, `- Prior Failure: scope_regression`, `- Prior Failure Output:`, `  fail` |

### Requirement: Run usage pause
`run` SHALL give the runner a `usage_limit_wait` of 1800 seconds,
TypeScript's default `gates.usageLimitWaitSeconds`. When `run_task`
returns `Paused`, `run` SHALL append the start's events, the runner's
`paused` event last among them, and write `<change folder>/.run/paused.md`
as TypeScript's `writeUsagePause` does:
`---\ntask: "<task>"\nuntil: "<until>"\nsource: "<source>"\n---\n<body>\n`,
with the pause's task, until and source, and a body of the limit's error,
or `usage limit reached` without one. It SHALL write no `exited` event, no
dead marker and no done marker, run no audit and no verify, release the
task's lock, and fail with `task <task> of <folder> paused on a usage
limit`. A paused run writes no `retry` or `recertification` event, so the
next run of the task starts the same attempt.

#### Scenario: Paused on a usage limit
- **WHEN** a test runs `run` with the arguments `1`, `1` twice, one run after the other, on a copy of the run fixture made as "Run outcomes" says, except that `pi.bin` names a fake pi that prints the line `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"429 Monthly usage limit reached"}}` and exits 1
- **THEN** each run fails with `run failed: task 1 of 001-a paused on a usage limit`; after each run the events after the last `started` event in `.run/events/1.jsonl` are exactly a `usage_limit` event with `error` `429 Monthly usage limit reached` and then a `paused` event with task `1`, source `wait`, that error and an `until` no earlier than rust-runners `pause_until` of a limit without a reset time, the time just before the run and 1800 seconds, and no later than the same for the time just after it; both `started` events have attempt 1; `.run/paused.md` equals `---\ntask: "1"\nuntil: "<until>"\nsource: "wait"\n---\n429 Monthly usage limit reached\n` with the last `paused` event's until, and rust-storage `read_usage_pause` reads that task, until, source and error from it; and `.run/dead/1.md`, `.run/done/1` and `.run/running/1.pid` do not exist

### Requirement: Worktree run
After it loads the config, `run` SHALL find the change as "Run refusals"
says when git is off, and with git on SHALL instead match the id, as
rust-approve "Approve lookup" matches it, against the active changes of
rust-storage `list_tree_changes` of rust-storage `change_trees` of the
root, with one candidate per entry of rust-vcs `worktree_list` of a
`GitVcs` at the root with the config's `timeouts`, and no stacked folders,
in that order. A git error fails with its display. Git is on when
`vcs.enabled` is true and rust-vcs `GitVcs::root`, run in the root, gives
a folder that is the root itself once both are canonicalized. The change
sits in the tree whose root its path starts with, and that tree's root is
the root every other run requirement names: the git check, the executor's
folder, the prompt, the scope audit's status, the verify runs and the
paths they write use it. With git off, and for a change in the root, `run`
behaves as the other run requirements say and makes no commit.

The scratch repository the run tests build for a worktree run SHALL carry
its own git identity in its local config, so `run`'s commits get a
committer on a machine with no global or system git config. Its default
branch SHALL be `main`, and `main` SHALL never hold the change: the
worktree's branch is cut from `main`'s tip and the change is committed
only there, so "Run sync" merges nothing unless a test moves `main`.

#### Scenario: Worktree run finds its tree
- **WHEN** a test builds a scratch git repository from the run fixture whose `osq.toml` turns git on with the author `Osq Bot <bot@example.com>`, adds the worktree `<scratch>/trees/001-a` on a new branch `osq/001-a` holding the change, approved there with its seal and committed, removes the change from the checkout, runs the fake pi in the `done` mode, and runs `run` with `1` and `1`
- **THEN** it gives the output `Task 1 of 001-a done\n`, the worktree holds `src/a.txt` and `openspec/changes/001-a/.run/done/1`, and the checkout holds neither

#### Scenario: Worktree test repository identity
- **WHEN** a test builds the scratch repository "Worktree run finds its tree" builds
- **THEN** `git config --local` run in the checkout and in the worktree gives `Osq Test` for `user.name` and `osq@example.com` for `user.email`

### Requirement: Verified task commit
When a task of a change in an osq worktree passes its verdict, `run`
SHALL, after "Done record", commit it in that worktree as TypeScript's
`commitWorktreeVerifiedTask` does, with a `GitVcs` at the tree's root with
the config's `timeouts`. The paths are, relative to the tree's root with
`/`, sorted and without repeats:

- each `path` and `from` of rust-vcs `status` that the scope audit counts
  as in the task's scope, its lock rules included;
- each untracked `path` that lies in a test folder the scope audit names
  for it;
- whichever of the change's `.run/done/<task>`, `.run/results/<task>.md`,
  `.run/events/<task>.jsonl` and `tasks.md` exist.

It commits them with rust-vcs `commit`, the author `vcs.author` and the
message rust-run "Task commit message" gives for the subject
`osq: <id> task <task> verified` and the outcome line
`[ok] task <task> verified (elapsed: <s>s)`. When the commit fails, `run`
SHALL leave the done marker and the task's files as they are, halt the
change with `commit_failed` and the `VcsError`'s display as "Worktree
halt" says, and fail with `task <task> of <folder> is done, but osq could
not commit it: <error>`, `<error>` being that display.

#### Scenario: Verified task commit
- **WHEN** a test runs `run` as "Worktree run finds its tree" does
- **THEN** the tip of `osq/001-a` is the commit the run made, its message, with the elapsed seconds written `<s>`, is `osq: 001 task 1 verified\n\n<title>\n[ok] task 1 verified (elapsed: <s>s)\n\nOsq-Change: 001-a\nOsq-Task: 1\nOsq-Model: pi <model>\nOsq-Version: <version>\n`, where `<title>` is task 1's title and `<model>` and `<version>` are the `model` and `osqVersion` of the task's `started` event, and `git show --no-renames --name-status --format=` of it prints `A` for `openspec/changes/001-a/.run/done/1`, `openspec/changes/001-a/.run/events/1.jsonl`, `openspec/changes/001-a/.run/results/1.md` and `src/a.txt`, and `M` for `openspec/changes/001-a/tasks.md`, and nothing else

#### Scenario: Verified task commit fails
- **WHEN** a test runs `run` as "Worktree run finds its tree" does, with an executable `.git/hooks/pre-commit` in the repository that prints `refused by hook` and exits 1
- **THEN** it gives a `Failed` error for the command `run` whose message starts with `task 1 of 001-a is done, but osq could not commit it: ` and holds `refused by hook`, the worktree holds `openspec/changes/001-a/.run/done/1`, and the tip of `osq/001-a` is still the approval commit

### Requirement: Task commit message
A task commit's message SHALL be TypeScript's `formatCommitMessage` with
`readCommitTrailers`: the subject, an empty line, the task's title from
its task file, the outcome line, an empty line, `Osq-Change: <folder>`,
`Osq-Task: <task>`, then, when the task's `.run/events/<task>.jsonl` holds
a `started` event whose `data` has string `harness`, `model` and
`osqVersion` fields, `Osq-Model: <harness> <model>` and
`Osq-Version: <osqVersion>` from the last such event, each line followed
by a newline. Lines that are not JSON objects are passed over. `<id>` is
the folder's leading digits, or the whole folder name when it has none.
`<s>` is the whole seconds from the `timestamp` of the task's last
`started` event to now, never below 0, and 0 without one.

#### Scenario: Trailers from the last started event
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, writes the worktree's `openspec/changes/001-a/.run/events/1.jsonl` holding `not json\n` and `{"type":"started","timestamp":"2020-01-01T00:00:00.000Z","data":{"harness":"old","model":"m0","osqVersion":"0.0.1"}}\n` before the run, runs the fake pi in the `done` mode, and runs `run` with `1` and `1`
- **THEN** the tip of `osq/001-a`'s message ends with `Osq-Model: pi <model>\nOsq-Version: <version>\n` from the run's own `started` event, not `old`, `m0` or `0.0.1`, and its outcome line's elapsed seconds are below 60

### Requirement: Dead task commit
When a task of a change in an osq worktree dies, `run` SHALL, after "Dead
record", record it in that worktree as TypeScript's `commitDeadTask` in
`src/core/run/dead-commit.ts` does, with a `GitVcs` at the tree's root
with the config's `timeouts`:

1. write the output of rust-vcs `patch(None)` to the change's
   `.run/dead/<task>.patch`, replacing any file there;
2. run rust-vcs `discard` with every `path` and `from` of `status` that
   neither equals nor lies under the change folder, relative to the tree's
   root with `/`, without repeats, in status order;
3. commit whichever of `.run/dead/<task>.md`, `.run/dead/<task>.patch` and
   `.run/events/<task>.jsonl` exist, with the author `vcs.author` and the
   message "Task commit message" gives for the subject `osq: <id> task
   <task> dead, reason <reason>` and the outcome line `[dead] task <task>
   dead (reason: <reason>, elapsed: <s>s)`.

When a step fails, `run` SHALL halt the change with `commit_failed` and
the error's display as "Worktree halt" says, and fail with `task <task>
of <folder> died: <reason>; osq could not commit it: <error>`, `<error>`
being that display, leaving the files as that step left them; otherwise
it fails as "Dead record" says.

#### Scenario: Dead task commit
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, runs the fake pi in the `outside` mode, and runs `run` with `1` and `1`
- **THEN** it gives a `Failed` error for the command `run` with the message `task 1 of 001-a died: scope_violation`, the worktree no longer holds `src/a.txt` or `other.txt`, its `openspec/changes/001-a/.run/dead/1.patch` holds `+outside` and `+a`, the tip of `osq/001-a`'s message, with the elapsed seconds written `<s>`, starts with `osq: 001 task 1 dead, reason scope_violation\n\n<title>\n[dead] task 1 dead (reason: scope_violation, elapsed: <s>s)\n\nOsq-Change: 001-a\nOsq-Task: 1\n`, and `git show --no-renames --name-status --format=` of it prints `A` for `openspec/changes/001-a/.run/dead/1.md`, `openspec/changes/001-a/.run/dead/1.patch` and `openspec/changes/001-a/.run/events/1.jsonl` and nothing else

#### Scenario: Dead task commit fails
- **WHEN** a test runs the "Dead task commit" case with an executable `.git/hooks/pre-commit` in the repository that prints `refused by hook` and exits 1
- **THEN** it gives a `Failed` error for the command `run` whose message starts with `task 1 of 001-a died: scope_violation; osq could not commit it: ` and holds `refused by hook`, and the worktree holds `openspec/changes/001-a/.run/dead/1.md` and `openspec/changes/001-a/.run/dead/1.patch`

### Requirement: Paused worktree discard
When a task of a change in an osq worktree pauses on a usage limit, `run`
SHALL, after writing `.run/paused.md`, run rust-vcs `discard` in that
worktree with every `path` and `from` of `status` that neither equals nor
lies under the change folder, as TypeScript's
`discardPausedWorktreeChanges` does, and nothing when there is none. A
`VcsError` fails `run` with its display; otherwise it fails as "Run usage
pause" says. It commits nothing.

#### Scenario: Paused worktree discards outside files
- **WHEN** a test builds the repository "Worktree run finds its tree" builds and runs `run` with `1` and `1` with a fake pi that writes `src/a.txt` and then reports a usage limit
- **THEN** it gives a `Failed` error for the command `run` with the message `task 1 of 001-a paused on a usage limit`, the worktree holds `openspec/changes/001-a/.run/paused.md` but no `src/a.txt`, and the tip of `osq/001-a` is still the approval commit

### Requirement: Pre-spawn verify
When the attempt "Run attempts" reads is 1, `run` SHALL run the task's
verify once with rust-harnesses `run_verify` after the approval check and
before it snapshots the tree for the scope audit and starts pi, in the
tree the task runs in, with the timeout and environment the task's verify
gets in "Run verdict", as TypeScript's `runPreSpawnVerify` does with
`gates.preSpawnVerify` set to `fail`. It writes that run's log and
appends its `verify_ran` event to `.run/events/<task>.jsonl` as "Run
verdict" does, with `phase` `pre_spawn`, `expected` the task's
`verify_starts`, `missingPaths` when the verify names paths the tree
lacks, and `mismatch`.

The named paths are the operands TypeScript's `listNamedPaths` picks from
the command, each once in command order: tokens split at whitespace
outside quotes with the quotes dropped, keeping a token that holds `/` or
`\` and does not start with `-` or `/`, hold `=`, or start with a URL
scheme. A named path is missing when nothing exists at it, or, for a
pattern holding `*` or `?`, when rust-loop `scope_files` resolves it to
no regular file. A run passes when it exits 0 without timing out. The
start mismatches when `verify_starts` is `red` and the run passes with no
missing path, or when it is `green` and the run fails; `any` never
mismatches.

A mismatch SHALL kill the task as `verify_precondition` before pi starts,
with the dead marker `---\nreason: verify_precondition\ncommand:
<verify>\nexpected: <verify_starts>\nexit_code: <code>\n---\nPre-spawn
verify precondition not met (expected <verify_starts>, exit code
<code>):\n<excerpt>\n`, where `<verify>` is the
command as a JSON string and `<excerpt>` is the "Run verdict" excerpt of
the run's output with its log as the source. A later attempt runs no
pre-spawn verify; the first attempt's event stays the task's record.

#### Scenario: Pre-spawn verify outcomes
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose task 1 has the row's `verify_starts` and `verify`, and whose `.run/approved` holds the change folder's new seal
- **THEN** the task ends as the row says, and the first `verify_ran` event of `.run/events/1.jsonl` has `phase` `pre_spawn`, `expected` the row's start, the row's `mismatch`, the row's `missingPaths` or none, and `log` `.run/logs/1-1.log`:

| Start | Verify | `mismatch` | `missingPaths` | Result |
|---|---|---|---|---|
| `red` | `test -f src/a.txt` | false | none | done |
| `red` | `true` | true | none | `verify_precondition` |
| `red` | `true src/a.txt` | false | `src/a.txt` | done |
| `red` | `true src/*.txt` | true | none | `verify_precondition` |
| `red` | `true src/gen/*.rs` | false | `src/gen/*.rs` | done |
| `green` | `true` | false | none | done |
| `green` | `test -f src/a.txt` | true | none | `verify_precondition` |
| `green` | `true src/a.txt` | false | `src/a.txt` | done |
| `any` | `true` | false | none | done |
| `any` | `test -f src/a.txt` | false | none | done |

#### Scenario: Pre-spawn marker
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose task 1 has the row's `verify_starts` and `verify`, and whose `.run/approved` holds the change folder's new seal
- **THEN** the task dies as `verify_precondition`, `.run/events/1.jsonl` holds no `started` event, and `.run/dead/1.md` is the row's marker, where `\n` stands for a newline:

| Start | Verify | Marker |
|---|---|---|
| `red` | `true` | `---\nreason: verify_precondition\ncommand: "true"\nexpected: red\nexit_code: 0\n---\nPre-spawn verify precondition not met (expected red, exit code 0):\n(no output)\nFull output: .run/logs/1-1.log\n` |
| `green` | `echo no; exit 3` | `---\nreason: verify_precondition\ncommand: "echo no; exit 3"\nexpected: green\nexit_code: 3\n---\nPre-spawn verify precondition not met (expected green, exit code 3):\nno\nFull output: .run/logs/1-1.log\n` |

#### Scenario: Pre-spawn named paths
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose task 1 has `verify_starts: any` and the row's `verify`, and whose `.run/approved` holds the change folder's new seal
- **THEN** the first `verify_ran` event of `.run/events/1.jsonl` has the row's `missingPaths`, or none, however the task ends:

| Verify | `missingPaths` |
|---|---|
| `true src/a.txt src/a.txt` | `src/a.txt` |
| `true "src/b c.txt" 'src/d.txt'` | `src/b c.txt`, `src/d.txt` |
| `true --out=src/x.txt -o src/keep.txt /src/a.txt https://h/p.txt` | none |
| `bin/check src/keep.txt` | `bin/check` |
| `true src/tests src/*.txt src/gen/*.rs` | `src/gen/*.rs` |

#### Scenario: Pre-spawn verify on a later attempt
- **WHEN** `run` runs with the arguments `1`, `1` on the "Run outcomes" repository with `fake-pi-mode` holding `done`, whose task 1 has `verify_starts: red` and the verify `true`, after writing the `retry 2` line of rust-run "Prior context handed to pi" to `.run/events/1.jsonl` and its `1.1.md` marker to `.run/dead/`, and whose `.run/approved` holds the change folder's new seal
- **THEN** the task is done, no `verify_ran` event of `.run/events/1.jsonl` has a `phase`, and the last one has `log` `.run/logs/1-1.log`

### Requirement: Worktree halt
A halt of a change in an osq worktree SHALL be recorded as TypeScript's
`haltWorktreeChange` records it: `.run/regressed/change.md` of the change
holding `---\nreason: <reason>\n---\n<detail>\n`, then one `regressed`
event appended to `.run/events/change.jsonl` with the `task` `change`,
the `reason` and the `output` `<detail>`, where `<detail>` is the tail
TypeScript's `tailVerifyOutput` keeps of the halt's detail with the
config's `limits.markerOutputLines` and `limits.markerLineChars`. The
reasons are rust-core's `worktree_off_branch`, `worktree_dirty` and
`commit_failed`, and, from "Run sync", `sync_conflict`,
`requirement_changed`, `sync_verify_red` and `sync_failed`. `run` then
fails with `spec <id> halted (<reason>)`, `<id>` being the folder's
leading digits, unless the requirement that halts gives another text.

#### Scenario: Failed commits halt the change
- **WHEN** a test runs the "Verified task commit fails" and "Dead task commit fails" cases
- **THEN** each also leaves the worktree's `openspec/changes/001-a/.run/regressed/change.md` starting with `---\nreason: commit_failed\n---\n` and holding `refused by hook`, and the last line of its `.run/events/change.jsonl` parses with core's `parse_event_line` as a `regressed` event whose `task` is `change`, whose `reason` is `commit_failed` and whose `output` holds `refused by hook`

### Requirement: Worktree checks
For a change in an osq worktree, `run` SHALL, after the git check of "Run
refusals" and before its marker refusals, with a `GitVcs` at the tree's
root with the config's `timeouts`:

1. commit each pending verified task, as TypeScript's
   `commitPendingVerifiedTasks` does: each `.run/done/<n>` of the change
   whose `<n>` is all digits and that rust-vcs `status` lists with the
   code `??` or a code starting with `A`, in numeric order, skipping one
   whose frontmatter holds `manual: true`, committed as "Verified task
   commit" commits task `<n>`; a failed commit halts the change with
   `commit_failed` and git's error as "Worktree halt" says, and `run`
   fails with the text "Verified task commit" gives for task `<n>`;
2. halt the change with `worktree_off_branch` when rust-vcs `head` names
   a branch other than `osq/<folder>`, with the branch as the detail, or
   `detached HEAD` when it names none;
3. halt it with `worktree_dirty` when any `path` or `from` of `status` is
   neither the change's `tasks.md` nor under its `.run/`, with those paths,
   sorted and without repeats, one per line, as the detail.

A halt here happens before the lock, the approval check and the start, as
TypeScript's `checkWorktree` does.

#### Scenario: Worktree halts before the start
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, with `fake-pi-mode` listed in the repository's `.git/info/exclude`, changes the worktree as the row says, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives a `Failed` error for the command `run` with the message `spec 001 halted (<reason>)`, the worktree's `openspec/changes/001-a/.run/regressed/change.md` is `---\nreason: <reason>\n---\n<detail>\n`, the last line of its `.run/events/change.jsonl` is a `regressed` event whose `task` is `change`, whose `reason` is the row's and whose `output` is the row's detail, no `.run/events/1.jsonl` line is a `started` event, and the tip of `osq/001-a` is still the approval commit, where `\n` stands for a newline:

| Change | Reason | Detail |
|---|---|---|
| runs `git checkout -q --detach` | `worktree_off_branch` | `detached HEAD` |
| runs `git checkout -q -b other` | `worktree_off_branch` | `other` |
| writes `src/b.txt` and `other.txt` | `worktree_dirty` | `other.txt\nsrc/b.txt` |
| changes the committed `src/keep.txt` | `worktree_dirty` | `src/keep.txt` |

#### Scenario: Worktree check allows the change's records
- **WHEN** a test builds the repository "Worktree halts before the start" builds, writes `openspec/changes/001-a/.run/notes.txt` in the worktree, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 1 of 001-a done\n`

#### Scenario: Pending verified commit
- **WHEN** a test builds the repository "Worktree halts before the start" builds, adds to the worktree's change `tasks/2.md`, a copy of `tasks/1.md`, writes the change's new seal to `.run/approved` and commits both, then writes the row's `.run/done/1`, `.run/results/1.md` holding `## Changed\n\nA file.\n` and `other.txt`, and runs `run` with `1` and `2`
- **THEN** it gives a `Failed` error for the command `run` with the message `spec 001 halted (worktree_dirty)`, and the tip of `osq/001-a` is the row's:

| Done marker | Tip |
|---|---|
| `2026-01-01T00:00:00.000Z\n` | a commit whose message starts with `osq: 001 task 1 verified\n` and whose `git show --no-renames --name-status --format=` prints `A` for `openspec/changes/001-a/.run/done/1` and `openspec/changes/001-a/.run/results/1.md` and nothing else |
| `---\nmanual: true\n---\n` | the commit that added `tasks/2.md` |

### Requirement: Commit catch-up
For a change in an osq worktree whose `.run/regressed/change.md` exists,
`run` SHALL, before "Worktree checks", act as TypeScript's
`catchUpWorktreeCommits` does with config's `gates.commitRetries`:

- when the marker's frontmatter `reason` is not `commit_failed`, or when
  `.run/events/change.jsonl` holds more `regressed` events with the reason
  `commit_failed` after its last `retry` event whose `target` is `change`
  and that has no `automatic` key than `gates.commitRetries`, refuse with
  `Change <folder> is halted (<reason>); run osq retry <id> change`,
  writing nothing;
- otherwise commit each pending dead task: each `.run/dead/<n>.md` whose
  `<n>` is all digits and that `status` lists with the code `??` or a code
  starting with `A`, in numeric order, recorded as "Dead task commit"
  records task `<n>` with its marker's frontmatter `reason`, or
  `no_result` when it has none, except that a `.run/dead/<n>.patch` that
  already exists is kept; a failure halts the change again with
  `commit_failed` as "Worktree halt" says, and `run` fails with the text
  "Dead task commit" gives;
- then clear the halt as rust-retry "Retry record" clears it for the
  target `change` with the reason `commit_failed`, with the `retry` event's
  `automatic` set to true, and go on to "Worktree checks".

#### Scenario: Commit catch-up
- **WHEN** a test builds the repository "Worktree halts before the start" builds with a refusing `.git/hooks/pre-commit`, runs `run` with `1` and `1` with the fake pi in the row's mode, removes the hook, and runs `run` with `1` and `1` again
- **THEN** the second run gives a `Failed` error for the command `run` with the row's message, the worktree holds `openspec/changes/001-a/.run/regressed/change.1.md` and no `.run/regressed/change.md`, the last line of `.run/events/change.jsonl` is a `retry` event with the data `{"target":"change","reason":"commit_failed","attempt":2,"automatic":true}`, the message of the tip of `osq/001-a` starts with the row's subject and a newline, and the row's file holds the row's text:

| Mode | Message | Subject | File | Text |
|---|---|---|---|---|
| `done` | `Task 1 of 001-a is done; nothing to run` | `osq: 001 task 1 verified` | `src/a.txt` at the tip | `a` |
| `outside` | `Task 1 of 001-a is dead; nothing to run` | `osq: 001 task 1 dead, reason scope_violation` | `openspec/changes/001-a/.run/dead/1.patch` at the tip | `+outside` |

#### Scenario: Catch-up runs out
- **WHEN** a test builds the repository "Worktree halts before the start" builds with a refusing `.git/hooks/pre-commit` and the row's `commitRetries` under `[gates]` in the checkout's `osq.toml`, runs `run` with `1` and `1` with the fake pi in the `done` mode, then runs `run` with `1` and `1` the row's number of further times with the hook still there
- **THEN** the last run gives a `Failed` error for the command `run` whose message is the row's, or starts with it when the row says so, and the worktree's `openspec/changes/001-a/.run/regressed/change.md` starts with `---\nreason: commit_failed\n---\n`:

| `commitRetries` | Further runs | Message |
|---|---|---|
| 0 | 1 | `Change 001-a is halted (commit_failed); run osq retry 001 change` |
| 1 | 1 | starts with `task 1 of 001-a is done, but osq could not commit it: ` |
| 1 | 2 | `Change 001-a is halted (commit_failed); run osq retry 001 change` |

#### Scenario: Other halts refuse
- **WHEN** a test builds the repository "Worktree halts before the start" builds, writes the worktree's `openspec/changes/001-a/.run/regressed/change.md` as `---\nreason: worktree_dirty\n---\nother.txt\n`, and runs `run` with `1` and `1`
- **THEN** it gives a `Failed` error for the command `run` with the message `Change 001-a is halted (worktree_dirty); run osq retry 001 change`, and the worktree's files and git status are as they were before the run

### Requirement: Run sync
For a change in an osq worktree, `run` SHALL, after "Run approval check"
and before "Pre-spawn verify", take the default branch into the change's
branch with rust-sync `sync_change`, as watcher-and-harness "Watcher sync"
does before a spawn, when no task of the change has a `.run/done/<n>`
marker or the task's attempt, as "Run attempts" reads it, is above 1. The
request names the worktree's root, the change's folder, `SyncKind::Active`,
the default branch rust-vcs `default_branch` gives with the config's
`vcs.defaultBranch`, or `main`, as its fallback, the config's `vcs`,
`timeouts` and `limits`, and `SyncOptions` with `records: false`,
`verify: true` and `tasks: None`. It SHALL not sync while any folder
rust-storage `read_land_facts` lists in `stacked_on` is missing from the
default branch under `openspec/changes/archive/`, since a stacked
dependent's branch holds its dependency's archive until the dependency
lands. A `SyncStop` SHALL halt the change as "Worktree halt" says, with
the regression reason named like the stop's reason and the stop's message
as the detail, and the task does not start. `run` SHALL read the task file
after the sync.

#### Scenario: Sync before the first task
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits `src/other.txt` holding `main\n` on `main` in the checkout, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 1 of 001-a done\n`, the worktree holds `src/other.txt`, and the subjects of `osq/001-a` after the approval commit are, in order, `osq: 001 sync main` and `osq: 001 task 1 verified`

#### Scenario: Sync by attempt
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits in the worktree the change's `tasks/2.md`, a copy of `tasks/1.md` with `verify_starts: any`, the change's new seal in `.run/approved`, `src/a.txt` holding `a\n` and `.run/done/1`, writes the row's `.run/events/2.jsonl`, commits `src/other.txt` holding `main\n` on `main`, and runs `run` with `1` and `2` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 2 of 001-a done\n`, and the row says whether the worktree holds `src/other.txt` and the branch has an `osq: 001 sync main` commit before `osq: 001 task 2 verified`:

| Events of task 2 | Synced |
|---|---|
| none | no |
| a `retry` event for attempt 2, as rust-storage "Retry context" writes it | yes |

#### Scenario: Sync stop halts the run
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits `src/keep.txt` holding `branch\n` in the worktree and `src/keep.txt` holding `main\n` on `main` in the checkout, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives a `Failed` error for the command `run` with the message `spec 001 halted (sync_conflict)`, the worktree's `openspec/changes/001-a/.run/regressed/change.md` starts with `---\nreason: sync_conflict\n---\n` and holds `src/keep.txt`, the last line of its `.run/events/change.jsonl` is a `regressed` event whose `task` is `change` and whose `reason` is `sync_conflict`, no `.run/events/1.jsonl` line is a `started` event, and the tip of `osq/001-a` is the worktree's `src/keep.txt` commit

#### Scenario: Stacked dependent waits for its dependency
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits in the worktree the change's `.run/stacked-on` holding `000-base sha256:0\n`, commits `src/other.txt` holding `main\n` on `main` with the row's other files, and runs `run` with `1` and `1` with the fake pi in the `done` mode
- **THEN** it gives the output `Task 1 of 001-a done\n`, and the row says whether the worktree holds `src/other.txt` and the branch has an `osq: 001 sync main` commit:

| `main` also holds | Synced |
|---|---|
| nothing else | no |
| `openspec/changes/archive/000-base/proposal.md` | yes |

### Requirement: Done task audit
Before every attempt, after "Run sync" and before "Pre-spawn verify", `run`
SHALL check each done task of the change, in numeric order, whose done
marker rust-storage `read_done_scope` reads, with rust-storage
`task_scope_hash` of the tree's root and the task file's `scope`. A task
whose hash equals its recorded `scope_hash` passes. For any other, each path
rust-storage `differing_scope_paths` gives, taken without its ` (<kind>)`
suffix, is labelled with its writer, the first that holds:

1. the highest-numbered later done task whose task file's `scope` covers the
   path, by rust-core `scope_covers_path`, and whose recorded `scope_files`
   give it the hash it has now, a path missing from `scope_files` counting
   as a missing file, labelled with that task's number;
2. `manual`, when a rust-storage `read_manual_edits` record of the tree's
   root lists the path;
3. `sync`, when git is on, `.run/events/change.jsonl` holds a `synced`
   event, and the default branch's version of the path, read with rust-vcs
   `show`, equals its bytes in the tree, a missing file matching a missing
   one;
4. `unknown`.

`run` then runs the task's verify as "Run verdict" runs a task verify, on
the task's own stream. When no path is `unknown` and the verify passes, it
SHALL refresh the marker with rust-storage `refresh_done_marker` and append
to the task's stream one `recertification` event with `outcome` `passed`,
`automatic` `true`, the differing paths, an `attribution` list of
`{"path": <path>, "attribution": <label>}`, the verify's command, exit code,
timed-out flag and output tail, and the recorded and current hashes. Otherwise
it SHALL write `.run/regressed/<task>.md` as TypeScript's
`buildScopeRegressionMarker` writes it and append the `regressed` event
TypeScript's `auditScopeRegressions` appends, with the reason
`scope_regression`, and fail with `task <task> of <folder> regressed
(scope_regression)`, starting nothing. A done task whose
`.run/regressed/<task>.md` already exists SHALL fail the same way before any
verify, writing nothing.

#### Scenario: Done task writers
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, commits in the worktree `src/a.txt` holding `a\n`, the change's `tasks/2.md` and `tasks/3.md`, copies of `tasks/1.md` with `verify_starts: any`, and its new seal, writes `.run/done/1` with rust-storage `write_done_marker` and the tree's scope hash, makes and commits the row's edit, and runs `run` with `1` and `3` with the fake pi in the `done` mode
- **THEN** the result and task 1's records are the row's:

| Edit | Result | Task 1 |
|---|---|---|
| none | `Task 3 of 001-a done\n` | `.run/done/1` unchanged, no `recertification` event |
| `src/a.txt` holds `b\n`, then `.run/done/2` written with `write_done_marker` | `Task 3 of 001-a done\n` | one `recertification` event attributing `src/a.txt (modified)` to `2`; `read_done_scope` gives the tree's scope hash |
| `src/a.txt` holds `b\n`, and `openspec/manual/0001-edit.md` records `kept_at: "2026-01-01T00:00:00.000Z"` and `paths: [src/a.txt]` | `Task 3 of 001-a done\n` | one `recertification` event attributing `src/a.txt (modified)` to `manual` |
| `src/keep.txt` holds `main\n` in the worktree and on `main`, and `.run/events/change.jsonl` holds a `synced` event | `Task 3 of 001-a done\n` | one `recertification` event attributing `src/keep.txt (modified)` to `sync` |
| `src/a.txt` holds `b\n` | `Failed` error `run failed: task 1 of 001-a regressed (scope_regression)` | `.run/regressed/1.md` starts with `---\nreason: scope_regression\n` and lists `- src/a.txt (modified)`; the last `regressed` event of `.run/events/1.jsonl` has the reason `scope_regression` and attributes the path to `unknown`; no `.run/events/3.jsonl` line is a `started` event |
| `src/a.txt` removed, then `.run/done/2` written with `write_done_marker` | `Failed` error `run failed: task 1 of 001-a regressed (scope_regression)` | the `regressed` event attributes `src/a.txt (deleted)` to `2` and has `verificationPassed` `false` |

#### Scenario: Active regression refuses
- **WHEN** a test builds the "Done task writers" repository with the row `src/a.txt` holds `b\n` and no other writer, runs `run` with `1` and `3` once, and then again
- **THEN** the second run gives the same `Failed` error, and `.run/events/1.jsonl` holds one `regressed` event and one `verify_ran` event

### Requirement: Stalled task
`run` SHALL start pi with the config's `timeouts.task_stall` as the
runner's `stall` and `.run/running/<task>.process.json` in the change
folder as the task's `record`, beside the run lock, so the process record
is ignored by git as the lock is. A stalled exit SHALL die as `timeout`,
as rust-run "Executor start" says for a timeout, unless the result file was
written during the start, and its dead marker SHALL name the stall:
`---\nreason: timeout\n---\nTask stalled: no output for <n> seconds; osq
stopped its process group.\n`, with `<n>` the stall in whole seconds.
Every other dead marker keeps its text.

#### Scenario: A silent task stalls
- **WHEN** a test runs the "Run outcomes" mode `hang`, a fake pi that writes nothing for 10 seconds, with `osq.toml` holding `[timeouts]\ntaskStallSeconds = 1\ntaskTimeoutSeconds = 60`
- **THEN** the run fails as `run failed: task 1 of 001-a died: timeout` in under 8 seconds, `.run/dead/1.md` is the stall marker with `<n>` 1, and `.run/running/1.process.json` does not exist afterwards

### Requirement: Reaped lock
`RunFeature` SHALL react to `lock_reaped` and to no other event: its
`reacts_to` gives `EventKind::LockReaped` alone. For a `lock_reaped` event
of a task, in the change folder the reaction names, the reaction SHALL:

1. do nothing when `.run/running/<task>.pid` is missing, or holds a `pid`
   or `startedAt` other than the event's; a lock whose text does not read
   as rust-loop "Lock reaping" reads it matches only an event with pid 0;
2. finish the record as "Ended task recovery" says when the task is done,
   `.run/done/<task>` exists, or dead, `.run/dead/<task>.md` exists; then
   remove the lock, whether or not that failed, and fail with its error when
   it did;
3. otherwise record the task dead with the event's reason as "Dead record"
   writes it, with TypeScript's `formatReapedMarker` text as the marker:
   `---\nreason: <reason>\npid: <pid>\nstarted_at: <startedAt>\nreaped_at:
   <timestamp>\n---\nTask execution terminated by watcher reaper
   (<reason>).\n`, `<startedAt>` written as UTC `YYYY-MM-DDTHH:MM:SS.mmmZ`
   and `<timestamp>` the event's own; in an osq worktree commit it as
   "Dead task commit" says, the tree being the folder that holds
   `openspec/changes/<folder>`; then remove the lock.

A recorded death gives empty output. A failed dead commit halts the change
as "Dead task commit" says and the reaction fails with the error that
requirement gives, leaving the lock. A rerun after a recorded death finds
the task dead, adds only what its record lacks and removes the lock, so the
reaction is safe to deliver again (ADR 030).

#### Scenario: Run reacts to reaped locks
- **WHEN** a test reads `RunFeature`'s `reacts_to`
- **THEN** it is `EventKind::LockReaped` alone

#### Scenario: Reaped lock reaction
- **WHEN** a test calls `RunFeature`'s `react` on a checkout root with approved `001-a` holding the row's files, for the event `{"type":"lock_reaped","timestamp":"2026-11-05T10:05:00.000Z","data":{"task":"1","reason":<reason>,"pid":<pid>,"startedAt":1793872800000}}` with the row's reason and pid
- **THEN** it gives empty output and the change's files are the row's:

| Files | Reason, pid | Result |
|---|---|---|
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` | `crashed`, 4243 | `.run/dead/1.md` is `---\nreason: crashed\npid: 4243\nstarted_at: 2026-11-05T10:00:00.000Z\nreaped_at: 2026-11-05T10:05:00.000Z\n---\nTask execution terminated by watcher reaper (crashed).\n`, `.run/events/1.jsonl` ends with a `dead` line for task `1` with reason `crashed`, and the lock is gone |
| `.run/running/1.pid` holding `not json` | `timeout`, 0 | `.run/dead/1.md` is the marker with `reason: timeout`, `pid: 0` and `(timeout).`, and the lock is gone |
| no lock | `crashed`, 4243 | no file is written or removed |
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1}` | `crashed`, 4243 | the lock is unchanged and no dead marker is written |
| `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `.run/done/1` | `crashed`, 4243 | the lock is gone, `.run/events/1.jsonl` holds one line, a `done` line for task `1`, `tasks.md` reads `- [x] 1. When run, it works`, and no dead marker is written |

#### Scenario: Reaped lock in a worktree
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, writes `.run/running/1.pid` holding `{"pid":4243,"startedAt":1793872800000}` and `src/a.txt` in its worktree, and calls `react` with the project root and the worktree's change folder for the "Reaped lock reaction" event with `crashed` and 4243
- **THEN** it gives empty output, the worktree no longer holds `src/a.txt`, the lock is gone, and the tip of `osq/001-a`'s message starts with `osq: 001 task 1 dead, reason crashed\n\n`

### Requirement: Task output files
`run` SHALL start pi with the task request's `output` set to
`.run/output/<task>` in the change folder, so pi's stdout goes to
`.run/output/<task>.jsonl`, its stderr to `.run/output/<task>.stderr` and
its exit code to `.run/output/<task>.exit` (rust-harnesses "Pi output
files"), and pi keeps running when osq stops, as ADR 032 section 3 decides.

Before it starts pi, `run` SHALL create `.run/output/` with a `.gitignore`
holding `*\n` when it has none, as `.run/logs/` has, so git never lists the
folder; remove the task's four output files left by an earlier run; and
write the scope audit's before snapshot to `.run/output/<task>.before.json`
as one JSON object that maps each status path to its status code and its
file hash or `null`. After pi exits, the scope audit SHALL read its before
snapshot back from that file, so a run that started the task and a run that
adopted it audit the same way.

When the run ends without keeping the task (rust-run "Run lock"), it SHALL
remove the task's `.jsonl`, `.stderr`, `.exit` and `.before.json` output files before it
removes the lock, and the reaped lock reaction (rust-run "Reaped lock")
SHALL remove them before it removes a lock. So `.run/output/<task>.jsonl`
exists only while a started task has not ended, which is what makes its
lock adoptable (rust-run "Run lock", rust-loop "Lock reaping").

#### Scenario: Output files while pi runs
- **WHEN** a test runs task 1 with the committed fake pi `output-pi`, which lists `openspec/changes/001-a/.run/output` and whether its own stdout is a regular file into `<root>.output` beside the project, then writes `src/a.txt` and the result
- **THEN** the run is done, `<root>.output` holds `1.before.json\n1.jsonl\n1.stderr\nfile\n`, afterwards `.run/output/` holds only `.gitignore` with `*\n`, and `git status --porcelain` names no path under `.run/output`

#### Scenario: Output files removed after a death
- **WHEN** a test runs the "Run outcomes" rows `crash` and `outside`
- **THEN** each dies as its row says, and afterwards `.run/output/` holds only `.gitignore`

### Requirement: Recorded verifies
Every verify command `run` starts, for the pre-spawn verify, the done task
audit, the task's own verify and the proposal's verify, SHALL go through
rust-harnesses `run_verify_recorded` with the record
`.run/running/<id>.verify.process.json` in the change folder, where `<id>`
is the task the verify's `verify_ran` event names, or the running task for
the proposal's verify. The record sits beside the run lock, so git ignores
it, and the loop stops the verify's group when its run is gone (rust-loop
"Stray groups").

#### Scenario: Verifies are recorded while they run
- **WHEN** a test runs task 1 with the fake pi's `done` mode on a change whose row's verify is `sleep 0.3 && test -f src/a.txt && test -f openspec/changes/001-a/.run/running/1.verify.process.json`, sealed again after the edit
- **THEN** the run is done, and afterwards `.run/running/` holds no file:

| Verify that holds the command |
|---|
| the task's, with `verify_starts: red` |
| the proposal's |

### Requirement: Task adoption
A `run` that took a lock over (rust-run "Run lock") SHALL finish the task
the earlier run started instead of starting it again, as ADR 032 section 3
decides. The refusals SHALL leave out the commit catch-up and the worktree
checks for an adoptable task, since the executor's files are expected in
its worktree, and the done and dead marker refusals, since a task that
ended before its run did is finished as "Ended task recovery" says. For
every other task the adopting run:

1. Checks the approval as "Run approval check" says, and reads the before
   snapshot from `.run/output/<task>.before.json`. A snapshot that does not
   read fails the run as `task <task> of <folder> cannot be adopted:
   .run/output/<task>.before.json does not read`.
2. Does not sync, audit done tasks, run the pre-spawn verify, build a
   prompt or append `started`.
3. When `.run/events/<task>.jsonl` holds an `exited` line after its last
   `started` line, the harness's part is over and it appends nothing for
   it. Otherwise it SHALL call `run_task` as "Executor start" says with
   `adopt` true and the same `output`, `record`, stall and timeout, append
   each harness event and then `exited`, and judge the exit as "Executor
   start" and "Stalled task" say, where the result file counts as written
   during the start when it was written at or after the taken-over lock's
   `startedAt`. A pi that is still running is followed until it ends; a pi
   that ended while no osq watched is judged from its files: by its exit
   code when `.run/output/<task>.exit` holds one, and as exit code 1, so
   `crashed` without a result, when it holds none.
4. Goes on as any run: the scope audit against that snapshot, the verdict
   with both verifies run anew, the done record and, in a worktree, the
   verified task commit.

It SHALL end as any run ends: the output files and the lock are removed,
unless it keeps the task again, as "Run lock" says.

#### Scenario: Adopted task finishes
- **WHEN** a test starts `run` of task 1 in a child process with the committed fake pi `adopt-pi` in its `slow` mode, which appends a line to `<root>.runs` beside the project, prints one pi `message_end` line, waits 1.5 seconds in a counted `sleep` loop and then writes `src/a.txt` and the result; kills the child with `SIGKILL` once `.run/running/1.process.json` exists; and then runs task 1 again in its own process
- **THEN** the second run gives `Task 1 of 001-a done\n`; `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, with exit code 0, and the event types from `started` to `done` equal those an undisturbed run of the same fake pi gives in another scratch project; `<root>.runs` holds one line; `.run/done/1` exists; `.run/running/` holds no file; and `.run/output/` holds only `.gitignore`

#### Scenario: Ended pi is finished from its files
- **WHEN** a test starts and kills the first run as "Adopted task finishes" does, then does what the row says, and then runs task 1 again
- **THEN** the second run ends as the row says, and afterwards `.run/running/` holds no file and `.run/output/` holds only `.gitignore`:

| After the first run is killed | Second run |
|---|---|
| the test waits until `.run/output/1.exit` holds `0\n` | `Task 1 of 001-a done\n`, with one `started` line and one `exited` line with exit code 0 |
| the test kills the process group the record names with `SIGKILL` and waits until it is gone | `run failed: task 1 of 001-a died: crashed`, `.run/dead/1.md` is `---\nreason: crashed\n---\nTask execution ended abnormally (exit code 1).\n`, with one `started` line and one `exited` line with exit code 1 |

#### Scenario: Run killed during verify is adopted
- **WHEN** a test starts `run` of task 1 in a child process with `adopt-pi` in its `quick` mode, which writes at once, on a change whose task verify is `sleep 2 && test -f src/a.txt` with `verify_starts: red`; kills the child with `SIGKILL` once `.run/events/1.jsonl` holds an `exited` line and `.run/running/1.verify.process.json` exists; and then runs task 1 again
- **THEN** the second run gives `Task 1 of 001-a done\n`, `<root>.runs` holds one line, `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, and `.run/done/1` exists

#### Scenario: Adopted task in a worktree commits
- **WHEN** a test does what "Adopted task finishes" does for a change in its osq worktree
- **THEN** the second run gives `Task 1 of 001-a done\n`, the branch `osq/001-a` gains one commit that holds `src/a.txt`, and the change has no `.run/regressed/` marker

#### Scenario: Adoption without a snapshot fails
- **WHEN** a test writes `.run/running/1.pid` holding a pid that has exited started now and an empty `.run/output/1.jsonl`, with no `.run/output/1.before.json`, and runs task 1
- **THEN** the run fails as `run failed: task 1 of 001-a cannot be adopted: .run/output/1.before.json does not read`, writes no dead marker, and afterwards `.run/running/` holds no file and `.run/output/1.jsonl` does not exist

### Requirement: Manifest dependency names
The run feature SHALL read the dependency names a manifest's text declares,
by the manifest's file name, as TypeScript's `readManifestPackageNames` in
`src/watcher/dependencies.ts` and `cargoManifestDependencies` in
`src/kernel/languages/cargo-manifest.ts` do. A file with another name is
not a manifest.

- `package.json`: the sorted, distinct keys of the objects under
  `dependencies`, `devDependencies`, `peerDependencies` and
  `optionalDependencies` of the top-level JSON object. Text that is not a
  JSON object, and a section that is not an object, give no names and no
  error.
- `Cargo.toml`: the text is parsed with the workspace's `toml` crate. A
  dependency table is the table at the key path `dependencies`,
  `dev-dependencies`, `build-dependencies`, `dev_dependencies` or
  `build_dependencies`, either at the top, under `workspace` for
  `dependencies` only, or under `target.<platform>`. Each key of a
  dependency table declares a crate, named by the string under `package`
  in the key's table when it has one, and by the key otherwise. The names
  are sorted and distinct. Text the parser refuses gives the error
  `line <n>: cannot read this TOML`, where `<n>` is the 1-based line of the
  first byte of the parser error's span, or 1 when it has none.

#### Scenario: Crates a Cargo manifest declares
- **WHEN** a test reads the row's `Cargo.toml` text, written with `\n` for each line break
- **THEN** it gives the row's names, or the row's error:

| Manifest | Result |
|---|---|
| `[package]\nname = "app"\nversion = "0.1.0"\n\n[dependencies]\nserde = "1.0"\n` | `serde` |
| `[dependencies]\nserde = { version = "1", features = ["derive"] }\n\n[dev-dependencies]\ninsta = "1"\n\n[build-dependencies]\ncc = "1"\n` | `cc`, `insta`, `serde` |
| `[target.'cfg(unix)'.dependencies]\nlibc = "0.2"\n[target.x86_64-pc-windows-msvc.dev-dependencies]\nwinapi = "0.3"\n` | `libc`, `winapi` |
| `[workspace]\nmembers = [\n  "crates/core", # core\n  "crates/cli",\n]\n\n[workspace.dependencies]\nanyhow = "1"\n` | `anyhow` |
| `[workspace.dev-dependencies]\nanyhow = "1"\n` | none |
| `[dependencies.tokio]\nversion = "1"\nfeatures = ["full"]\n` | `tokio` |
| `[dependencies]\njson = { package = "serde_json", version = "1" }\n` | `serde_json` |
| `[dependencies.yaml]\npackage = "serde_yaml"\nversion = "0.9"\n` | `serde_yaml` |
| `[dependencies]\nanyhow.workspace = true\n"quoted-name" = "1"\n` | `anyhow`, `quoted-name` |
| `[dependencies]\nserde = "1"\n[dev-dependencies]\nserde = "1"\n` | `serde` |
| `[package]\ndescription = """\n[dependencies]\nfake = "1"\n"""\n[dependencies]\nreal = "1" # comment\n` | `real` |
| `[package]\nname = "app"\n[features]\ndefault = ["serde"]\n` | none |
| `[dependencies]\nserde = "1.0\n` | `line 2: cannot read this TOML` |
| `[dependencies]\nserde = { version = "1"\n` | `line 2: cannot read this TOML` |
| `[dependencies\nserde = "1"\n` | `line 1: cannot read this TOML` |
| `[dependencies]\nserde "1"\n` | `line 2: cannot read this TOML` |
| `[dependencies]\nserde = "1" extra\n` | `line 2: cannot read this TOML` |

#### Scenario: Packages a package manifest declares
- **WHEN** a test reads the row's `package.json` text
- **THEN** it gives the row's names and no error:

| Manifest | Names |
|---|---|
| `{"dependencies":{"yaml":"1","chokidar":"4"},"devDependencies":{"tsx":"4"}}` | `chokidar`, `tsx`, `yaml` |
| `{"peerDependencies":{"a":"1"},"optionalDependencies":{"b":"1"},"dependencies":{"a":"2"}}` | `a`, `b` |
| `{"name":"app","scripts":{"vue":"x"}}` | none |
| `{"dependencies":["vue"]}` | none |
| `not json` | none |
| `[1]` | none |

### Requirement: Dependency gate
After "Run scope audit" passes and before "Run verdict", `run` SHALL record
the dependencies the task added and kill the task when an accepted ADR
denies one, as TypeScript's `checkDependencies` in
`src/watcher/dependencies.ts` does. With `<tree>` the root the task ran
in, it SHALL:

1. take the manifests: each file rust-loop `scope_files` gives for `<tree>`
   and the task's `scope` whose file name is `package.json` or
   `Cargo.toml`, as `/`-separated paths relative to `<tree>`, in byte
   order;
2. for each manifest, take as its earlier names the names "Manifest
   dependency names" gives for the text rust-vcs `show` gives for `HEAD`
   and the path, through a `GitVcs` at `<tree>` with the config's
   `timeouts`, and no names when `HEAD` has no such file or its text gives
   an error; then read the file's text now, passing over a manifest that
   is not a file now. An error now lists the manifest as unreadable with
   that error; otherwise each name now that is not an earlier name is an
   added pair of the file and the name;
3. go on to the verdict when no pair is added and no manifest is
   unreadable;
4. when a pair is added, append to `.run/events/<task>.jsonl` one
   `dependencies_added` event line, with the time now, whose `added` is
   the pairs as `{"file":"<path>","name":"<name>"}` objects in byte order
   of the file, then of the name;
5. read the decisions with rust-specs `read_decisions` at `<tree>` with
   the folders `decisions` and `openspec`. For each added pair in order,
   and each ADR in the order read whose `status` is `accepted` and whose
   `denies` holds the name, take the line
   `- <name> in <file>: ADR <number>: <rule>`. With any such line, kill the
   task as `denied_dependency`, as "Dead record" says, with the marker
   `---\nreason: denied_dependency\n---\nThe task added packages an accepted ADR denies:\n`
   followed by each line and a `\n`;
6. otherwise, when a manifest is unreadable and any accepted ADR has a
   name in `denies`, kill the task as `denied_dependency` with the marker
   `---\nreason: denied_dependency\n---\nosq cannot read the dependency tables of these manifests:\n`
   followed by `- <file>: <error>` and a `\n` for each unreadable
   manifest, in order;
7. otherwise go on to the verdict.

The earlier names come from `HEAD` because a task starts from its tree's
last commit: in an osq worktree every verified task is committed and a
dead task's edits are discarded, so `HEAD` holds the manifest as the task
found it, and an adopting run reads the same baseline. A removed name and
a name moved between sections are not added. A `VcsError` SHALL fail the
run as a `Failed` error with its display. No package name and no manifest
name SHALL come from config: the deny list is the accepted ADRs' `denies`.

#### Scenario: Dependency outcomes
- **WHEN** `run` runs with the arguments `1`, `1` on a git repository built as "Run outcomes" builds its repository, where before the first commit the project also holds `src/package.json` with `{"dependencies":{"left":"1"}}`, `src/Cargo.toml` with `[dependencies]\nserde = "1"\n`, and `decisions/009-no-vue.md`, an ADR whose `status` is the row's, whose `rule` is `No Vue.` and whose `denies` are `vue` and `tokio`, with a committed fake pi that writes the row's file and then does what the `done` mode of "Run outcomes" does
- **THEN** the task ends as the row says, the `dependencies_added` lines of `.run/events/1.jsonl` are the row's, each before any `dead` line, and a dead task's `.run/dead/1.md` is `---\nreason: denied_dependency\n---\n` followed by the row's body:

| ADR status | The fake pi writes | Result | `added` | Marker body |
|---|---|---|---|---|
| `accepted` | nothing more | done | no event | |
| `accepted` | `src/package.json` with `{"dependencies":{"left":"1","chokidar":"4"}}` | done | `src/package.json` `chokidar` | |
| `accepted` | `src/package.json` with `{"dependencies":{"left":"1"},"devDependencies":{"vue":"3","axios":"1"}}` | `denied_dependency` | `src/package.json` `axios`, `src/package.json` `vue` | `The task added packages an accepted ADR denies:\n- vue in src/package.json: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\nserde = "1"\ntokio = "1"\n` | `denied_dependency` | `src/Cargo.toml` `tokio` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\nserde = "1"\nrt = { package = "tokio", version = "1" }\n` | `denied_dependency` | `src/Cargo.toml` `tokio` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\ntokio = "1"\n` and `src/package.json` with `{"dependencies":{"vue":"3"}}` | `denied_dependency` | `src/Cargo.toml` `tokio`, `src/package.json` `vue` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n- vue in src/package.json: ADR 009: No Vue.\n` |
| `superseded` | `src/package.json` with `{"dependencies":{"left":"1","vue":"3"}}` | done | `src/package.json` `vue` | |
| `accepted` | `src/package.json` with `{"dependencies":{}}` | done | no event | |
| `accepted` | `src/package.json` with `{"devDependencies":{"left":"1"}}` | done | no event | |
| `accepted` | `src/package.json` with `not json` | done | no event | |
| `accepted` | `src/Cargo.toml` with `[dependencies\n` | `denied_dependency` | no event | `osq cannot read the dependency tables of these manifests:\n- src/Cargo.toml: line 1: cannot read this TOML\n` |
| `superseded` | `src/Cargo.toml` with `[dependencies\n` | done | no event | |

#### Scenario: New manifest counts every name
- **WHEN** `run` runs on the repository of "Dependency outcomes" with the `accepted` ADR, where the first commit holds no `src/Cargo.toml` and the fake pi writes `src/Cargo.toml` with `[dependencies]\nserde = "1"\n`
- **THEN** the task is done, and `.run/events/1.jsonl` holds one `dependencies_added` line whose `added` is the one pair of `src/Cargo.toml` and `serde`

### Requirement: Format step
After "Run scope audit" passes and before "Dependency gate" and "Run
verdict", `run` SHALL format the task's changed scoped files with the
command of the language that owns each, as TypeScript's `runFormatFiles`
in `src/watcher/format-files.ts` formats them with one command, so a
formatter never touches a file of another language (ADR 017):

1. The files are the paths of the audit's changes that were added or
   modified, not deleted, that are files in the task's working tree, and
   that rust-core `scope_covers_path` gives true for with the task's
   `scope`, sorted, written with `/`.
2. Each file's language is rust-core `language_of` of the file with the
   manifests found on disk: for each folder from the file's folder up to
   the working tree's root, the file of each name a `Language`'s
   `manifests()` lists that exists there. A file belongs to its language
   only when that language's `extensions()` hold its extension, so a
   manifest or lock file is never formatted.
3. For each language in `Language::ALL` order that owns at least one file
   and whose rust-config `format.command` is set, `run` SHALL run that
   command once, with every `{files}` replaced by that language's files,
   each in single quotes, joined by single spaces, in the task's working
   tree's root, as the task's own verify runs: through rust-harnesses
   `run_verify_recorded`, with the verify role's environment, the record
   `.run/running/<task>.format.process.json` in the change folder, the
   config's `timeouts.verify_timeout` and `timeouts.harness_kill_grace`.
4. After each run it SHALL append one `format_ran` event to the change
   folder's `.run/events/<task>.jsonl` with the run command, that
   language's files, the exit code, the whole seconds the run took as
   `duration`, whether it timed out, and the output's tail as
   `tail_verify_output` keeps it with the config's limits, left out when
   it is empty.

A file no language owns, or whose language has no command, is left alone,
and no command runs when no file has one. A run that fails, times out or
cannot start never changes the task's outcome: a run that cannot start
writes no event, and the verify that follows decides the task. Each
tool's own ignore settings hold, since osq only names the files.

#### Scenario: Files formatted by their language
- **WHEN** a test runs task 1 on a change whose task scope is `**`, in a project holding `package.json` and `crates/x/Cargo.toml`, whose `osq.toml` sets `[format]` `typescript` and `rust` to a fake formatter that appends the line `<language> formatted` to each file it is given, and whose fake pi writes the row's files
- **THEN** the run is done, and each file holds the row's last line:

| File | Last line |
|---|---|
| `src/a.ts` | `typescript formatted` |
| `crates/x/src/lib.rs` | `rust formatted` |
| `crates/x/tests/fixtures/golden.ts` | as the fake pi wrote it |
| `notes.md` | as the fake pi wrote it |

#### Scenario: Format events
- **WHEN** a test runs the task of "Files formatted by their language"
- **THEN** `.run/events/1.jsonl` holds two `format_ran` events, in this order: one whose files are `src/a.ts` and whose command is the `typescript` command with `{files}` replaced by `'src/a.ts'`, then one whose files are `crates/x/src/lib.rs` and whose command is the `rust` command with `{files}` replaced by `'crates/x/src/lib.rs'`, each with exit code 0 and not timed out

#### Scenario: Files the format step leaves alone
- **WHEN** a test runs task 1 as in "Files formatted by their language" with the row's change
- **THEN** the run is done, and the row's outcome holds:

| Change | Outcome |
|---|---|
| no `[format]` table | no file is changed after the fake pi, and no `format_ran` event is written |
| `[format]` sets only `rust` | `src/a.ts` is as the fake pi wrote it, and one `format_ran` event is written, for `crates/x/src/lib.rs` |
| the fake pi also adds the line `# x` to `crates/x/Cargo.toml` | the `rust` event's files are `crates/x/src/lib.rs` only, and `crates/x/Cargo.toml` ends with `# x` |
| the fake pi deletes the committed `crates/x/src/old.rs` and writes nothing else | no `format_ran` event is written |

#### Scenario: A failing formatter does not decide the task
- **WHEN** a test runs task 1 as in "Files formatted by their language" with `[format]` `rust` set to `sh -c 'exit 3' {files}`
- **THEN** the run is done, and its `format_ran` event for `crates/x/src/lib.rs` has exit code 3

### Requirement: Prompt restored work
`RestoredWork`, exported from `osq-feature-run`'s root, SHALL hold
`patch: String`, the project-relative path of the patch a retry restored,
and `left_out: Vec<String>`, the paths it left out. `executor_prompt_restored(project_root, change, task, prior, restored: &RestoredWork)`
SHALL give `executor_prompt`'s text for the same arguments, with these
lines placed right after the prior context and before `Delta Specs:`:

- an empty line and `Restored Work:`;
- `- Patch: <patch>`;
- `- Left Out: <path>` for each of `left_out`, in its order;
- `- The working tree already holds the patch's changes to every path it does not leave out. Keep what serves the task, finish it within Scope, and change no left-out path.`

`executor_prompt` is unchanged.

#### Scenario: Restored work in the prompt
- **WHEN** a test builds `executor_prompt_restored` for the prompt fixture's change `002-bare`, task 1, a `PriorAttempt` of attempt 2 with the reason `scope_violation` and the output `other.txt`, and a `RestoredWork` of the patch `openspec/changes/002-bare/.run/dead/1.patch` and the left-out paths `other.txt` and `z.txt`
- **THEN** removing the five lines `Restored Work:` and the four after it, and the empty line before them, gives `executor_prompt` of the same change, task and `PriorAttempt`; and those five lines are `Restored Work:`, `- Patch: openspec/changes/002-bare/.run/dead/1.patch`, `- Left Out: other.txt`, `- Left Out: z.txt` and the note line, and the next line after them is empty and the one after that is `Delta Specs:`

### Requirement: Restore from the dead patch
When rust-config `retry.from_dead_patch` is true, a run of a task of a
change in an osq worktree SHALL start from its last dead attempt's work
when that attempt died only on the scope gate or the test gate. It does
so exactly when "Run attempts"'s retry context has an attempt over 1 and
the reason `scope_violation` or `undeclared_test_change`, and the
change's `.run/dead/<task>.patch` is a file that is not empty. The patch
is the one "Dead task commit" saved, which a retry keeps.

The restore SHALL happen after the before snapshot of "Run scope audit"
is written and before pi starts, and is not done for an adopted run:

1. rust-vcs `apply` of the patch's text, with the exclude
   `<change folder>/*`, the change folder relative to the tree's root
   with `/`, so the patch's dead records and result file stay as they
   are;
2. rust-core `audit_scope` of the changes between the before snapshot
   and a new snapshot, with the task's `scope`, `tests.modify` and the
   audit facts "Run scope audit" uses, gives the paths that would break
   the gate again;
3. rust-vcs `discard` of those paths, sorted, which are the left-out
   paths.

When `apply` fails, or no path of the patch is left after the discard,
`run` SHALL start pi with the attempt's usual prompt and the tree as the
failed step left it. Otherwise it SHALL start pi with
`executor_prompt_restored` of the attempt's `PriorAttempt` and a
`RestoredWork` of the patch's path relative to the tree's root and the
left-out paths. A failed `discard` fails the run with its display, as a
failed snapshot does.

The restored files are changes of this attempt, so the scope audit, the
verify, and the commit of "Verified task commit" treat them as the
executor's own. With the setting false, or in the checkout, a run does
as the other run requirements say.

#### Scenario: Retry from the dead patch
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, with `[retry]` `fromDeadPatch` set to the row's value in its `osq.toml`, runs `run` with `1` and `1` once with a fake pi that writes the row's first files and the result file, then writes the retry `retry` event of attempt 2 with the row's reason and moves `.run/dead/1.md` to `.run/dead/1.1.md` as rust-retry does, and runs `run` again with a fake pi that saves its prompt outside the project, notes whether `src/a.txt` exists, and writes only the result file
- **THEN** the first run dies as the row's death, and the second run's outcome is the row's:

| `fromDeadPatch` | First files | Death | Retry reason | Second run |
|---|---|---|---|---|
| true | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `scope_violation` | `src/a.txt` exists when pi starts; the task is done; `other.txt` does not exist; the prompt is `executor_prompt_restored` with the patch `openspec/changes/001-a/.run/dead/1.patch` and the left-out path `other.txt`; and the done commit holds `src/a.txt` |
| true | `src/a.txt` (`a\n`), a changed `src/tests/old.rs` | `undeclared_test_change` | `undeclared_test_change` | `src/a.txt` exists when pi starts; the task is done; `src/tests/old.rs` is as committed; and the left-out path is `src/tests/old.rs` |
| false | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `scope_violation` | `src/a.txt` does not exist when pi starts, the prompt is `executor_prompt`'s, and the task dies as `verify_red` |
| true | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `verify_red` | `src/a.txt` does not exist when pi starts, the prompt is `executor_prompt`'s, and the task dies as `verify_red` |

#### Scenario: Dead patch that no longer fits
- **WHEN** a test runs the first row of "Retry from the dead patch", except that before the second run it commits `src/a.txt` holding `z\n` on the worktree's branch
- **THEN** `src/a.txt` holds `z\n` when pi starts, the prompt is `executor_prompt`'s, and the task is done

### Requirement: Executor harness
`run` SHALL start the harness `executor.harness` names: the one
rust-harnesses `named_harness` builds from the config and the process
environment. The runner settings and the `started` event SHALL hold that
harness's name and `executor.model`; the model holds no variant, so records
of one model stay comparable. Every requirement of this capability that
names pi as the running executor SHALL hold for opencode and claude the same way.

#### Scenario: Run on opencode
- **WHEN** `run` runs with the arguments `1`, `1` on a copy of the run fixture made as "Run outcomes" says, whose `osq.toml` instead names the executor harness `opencode` with the model `a/b`, `opencode.variant` `high` and the crate's fake opencode as `opencode.bin`, and whose `fake-opencode-mode` file holds the row's mode; for a `run` call the fake writes its arguments one per line to `<root>.args` beside the project and prints `{"type":"step_finish","sessionID":"s1","part":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":0,"cache":{"read":0,"write":0}}}}`, then in `done` writes `src/a.txt` and the result file, in `crash` prints `{"type":"error","sessionID":"s1","error":{"type":"unknown","message":"Agent not found: \"osq-coder\""}}` and exits 1, and in `quota` prints `{"type":"error","sessionID":"s1","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}` and exits 1; for a `session` call it prints `{"info":{"cost":0.75,"tokens":{"input":15,"output":3,"reasoning":0,"cache":{"read":0,"write":0}}}}`
- **THEN** the run ends as the row says; `<root>.args` holds `--model` followed by `a/b#high`; the `started` event has the harness `opencode` and the model `a/b`; and the task's stream holds two `tokens` events, with prompt tokens 10 and 5 and costs 0.5 and 0.25:

| Mode | Result |
|---|---|
| `done` | `Task 1 of 001-a done\n`, and `.run/done/1` exists |
| `crash` | `run failed: task 1 of 001-a died: crashed`, and `.run/dead/1.md` names the reason `crashed` |
| `quota` | `run failed: task 1 of 001-a paused on a usage limit`, `.run/paused.md` ends with `Monthly quota exceeded\n`, and neither `.run/dead/1.md` nor `.run/done/1` exists |

#### Scenario: Run on Claude Code
- **WHEN** `run` runs with the arguments `1`, `1` on a copy of the run fixture whose `osq.toml` names the executor harness `claude` with the model `a-model` and the crate's fake Claude Code as `claude.bin`, once in the mode `done`, where the fake writes its file, its result and a `result` line with 10 input tokens of the model `m`, and once in `limit`, where it prints a refused rate limit and exits 1
- **THEN** the first ends with `Task 1 of 001-a done\n`, was given `--model` and `a-model`, and has a `started` event with the harness `claude` and the model `a-model` and a `tokens` event of `m` with 10 prompt tokens
- **AND** the second fails with `run failed: task 1 of 001-a paused on a usage limit`, writes `.run/paused.md` and no `.run/dead/1.md`

### Requirement: Ended task recovery
A task has ended once `.run/done/<task>` or `.run/dead/<task>.md` exists, but
its run writes more after that marker: the event, a done task's checkbox and,
in an osq worktree, the commit. When osq stops in between, `run` with an
adoptable lock (rust-run "Task adoption") and the reaped lock reaction
(rust-run "Reaped lock") SHALL write what is missing and nothing else:

1. The task's `done` event, or its `dead` event with the marker's frontmatter
   `reason`, `no_result` when that names no dead reason, unless
   `.run/events/<task>.jsonl` holds one after its last `started` line.
2. For a done task, the checkbox in `tasks.md`, as "Done record" ticks it.
3. In an osq worktree, when rust-vcs `status` lists the task's marker, so no
   commit holds it, the commit "Verified task commit" or "Dead task commit"
   makes, except that a `.run/dead/<task>.patch` that already exists is kept.
   A commit git refuses halts the change and fails as that requirement says.

It SHALL not check the approval, start a harness, audit the scope or run
verify again, since the marker says all of that is over. A `run` then ends as
the task did: with "Done record"'s output, or failing with "Dead record"'s
text. It removes the output files and the lock as every run does, so the
change goes on, and `osq retry` finds no lock of a dead task in its way.

"A crash after `<step>`" is the repository "Worktree run finds its tree"
builds, whose worktree holds `src/a.txt` with the text `a`, a
`.run/events/1.jsonl` with one `started` and one `exited` line, an empty
`.run/output/1.jsonl`, a `.run/output/.gitignore` with `*`, a
`.run/running/1.pid` holding a pid that has exited, and what the run of task 1
writes up to and including the step: `marker` is `.run/done/1`, or
`.run/dead/1.md` with the reason `verify_red`; `event` adds the `done` or
`dead` line; `commit` adds the ticked checkbox and commits everything.

#### Scenario: Run finishes an ended task
- **WHEN** a test makes a crash after the row's step and runs `run` with `1` and `1` from the checkout
- **THEN** a done task gives `Task 1 of 001-a done\n` and a dead one fails as `run failed: task 1 of 001-a died: verify_red`; `.run/events/1.jsonl` holds one `started` line and one line of the ending's type; the branch `osq/001-a` gained the row's number of commits; the worktree's git status is empty; `.run/running/1.pid`, `.run/output/1.jsonl` and `.run/regressed/` do not exist; after a done task `src/a.txt` exists and `tasks.md` reads `- [x] 1. When run, it works`; and after a dead task whose step is not `commit`, `src/a.txt` is gone and `.run/dead/1.patch` holds `+a`:

| Marker | Step | New commits |
|---|---|---|
| done | `marker` | 1 |
| done | `event` | 1 |
| done | `commit` | 0 |
| dead | `marker` | 1 |
| dead | `event` | 1 |
| dead | `commit` | 0 |

#### Scenario: Reaction finishes an ended task
- **WHEN** a test makes each row of "Run finishes an ended task" and calls `RunFeature`'s `react` with the checkout's root and the worktree's change folder for a `lock_reaped` event with the reason `timeout` and the lock's pid and start time
- **THEN** it gives empty output for every row, and everything the row expects of the files and the branch holds

#### Scenario: Refused recovery commit lets go of the lock
- **WHEN** a test makes a crash after `marker` of a done task with an executable `.git/hooks/pre-commit` in the repository that prints `refused by hook` and exits 1, and calls `react` as "Reaction finishes an ended task" does
- **THEN** it fails with a message that starts with `task 1 of 001-a is done, but osq could not commit it: ` after `run failed: `, `.run/regressed/change.md` names `commit_failed`, and the lock is gone

### Requirement: Runs on a database
With a database, a run SHALL commit a task's code as with files and note the
commit of its done or dead record. A task that ended and has no such note misses
its commit, which the next run makes wherever git status shows it today: before
the worktree checks, when it catches up, and when it finishes a task that had
ended. A commit that has nothing to hold is no failure.

#### Scenario: A done task on a database
- **WHEN** a task writes `src/a.txt` and passes in a project with a database
- **THEN** its commit holds that file and `tasks.md`, no task misses its commit, and git status is empty

#### Scenario: A dead task on a database
- **WHEN** a task dies because it wrote outside its scope
- **THEN** the branch has no new commit, the change is not halted, and no task misses its commit

#### Scenario: A missing commit on a database
- **WHEN** a done record and `src/a.txt` are there without a commit and the next task runs, and when a commit was refused and the task runs again
- **THEN** both runs make the commit `osq: 001 task 1 verified`, and the second clears the halt

#### Scenario: An ended run on a database
- **WHEN** a dead process holds task 1, whose done record and `src/a.txt` are there without a commit, and task 1 runs again
- **THEN** osq says the task is done, makes the commit `osq: 001 task 1 verified`, and no task misses its commit
