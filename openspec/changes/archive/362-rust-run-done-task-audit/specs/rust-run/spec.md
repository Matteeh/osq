## ADDED Requirements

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

## MODIFIED Requirements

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
