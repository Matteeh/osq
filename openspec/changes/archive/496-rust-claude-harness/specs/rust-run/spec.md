# rust-run

## MODIFIED Requirements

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
