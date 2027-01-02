# rust-plan

## MODIFIED Requirements

### Requirement: Plan run checks
`plan <id> --run`, with or without `--worker`, SHALL first load the root's
rust-config and then refuse with `FeatureError::failed` for the command
`plan`, checking in this order:

1. `vcs.enabled` is `false`: `` `osq plan --run` needs vcs.enabled ``;
2. rust-config `planner_named` is `false`:
   `` `osq plan --run` needs a [planner] table with harness and model in osq.toml ``,
   as ADR 033 decision 2 says;
3. rust-config "Startable harnesses" says osq cannot start the planner's harness:
   `` `osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names <harness> ``;
4. no active change folder in the checkout, `<root>/openspec/changes/`,
   matches the id as rust-core `parse_change_id` reads it:
   `` No change matching "<id>" in the checkout for osq plan --run ``;
5. the folder holds `.run/approved`:
   `` <folder> is approved; osq plan --run plans an unapproved change only ``;
6. the folder holds no `plan-prompt.md`:
   `` <folder> has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first ``.

A change folder that needs steering is approved, so the fifth check refuses
it, and steering it stays the handoff of "Steering lookup".

#### Scenario: Plan run refusals
- **WHEN** a test runs `plan` with `001`, `--run` and, in a second run, `--worker` as well, on a scratch git repository whose `osq.toml` and active change `001-a` are the row's
- **THEN** both runs give `Failed` for `plan` with the row's message, and neither writes `.run/plan-run.md` or starts a process:

| `osq.toml` | `001-a` | Message |
|---|---|---|
| `[planner]` pi with a model, no `[vcs]` | unapproved, with `plan-prompt.md` | `` `osq plan --run` needs vcs.enabled `` |
| `[vcs]` enabled, `[executor]` pi | unapproved, with `plan-prompt.md` | `` `osq plan --run` needs a [planner] table with harness and model in osq.toml `` |
| `[vcs]` enabled, `[planner]` codex with a model | unapproved, with `plan-prompt.md` | `` `osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names codex `` |
| `[vcs]` enabled, `[planner]` pi with a model | no such folder | `` No change matching "001" in the checkout for osq plan --run `` |
| `[vcs]` enabled, `[planner]` pi with a model | approved | `` 001-a is approved; osq plan --run plans an unapproved change only `` |
| `[vcs]` enabled, `[planner]` pi with a model | unapproved, no `plan-prompt.md` | `` 001-a has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first `` |

### Requirement: Plan run worker
`plan <id> --run --worker [--notes <text>]` SHALL run one headless planner
for the change "Plan run checks" accepts, in this process, as ADR 019
decisions 4 to 7 say for a change in the checkout. It SHALL:

1. write `.run/plan-run.md` through rust-storage `write_plan_run` with the
   outcome `running`, no changed paths, `at` now and this process's pid, and
   append the `plan_asked` event of "Planner talk";
2. make the scratch tree `.planning/<folder>` in the folder that holds
   rust-vcs `stacked_root`'s folder: remove any folder there and prune
   git's worktree records, add a worktree of the checkout's `HEAD` there
   with `worktree_add(<path>, "HEAD")`, run `vcs.prepare` in it when set,
   as approve does, with the harnesses kernel's `run_verify`, and replace
   `openspec/changes/<folder>/` in it with the change folder's files
   outside `.run/`;
3. start the planner with the runners kernel's `run_task`, role `Planner`,
   task `planner`, the change's `plan-prompt.md` text followed, when
   `--notes` is given, by what "Planner talk" adds, the scratch tree's root as the working directory, the harness rust-harnesses
   `named_harness` builds for the planner, which for opencode runs the planner's `agent`, the planner's harness and model, the task
   timeout and stall of `timeouts`, and each event the harness gives
   appended, when it comes and with the time it came, as one line to the change folder's
   planner's event stream through rust-storage `ChangeState::append_event`;
4. copy back every file under the scratch change folder outside `.run/`
   whose bytes differ from the change folder's, and remove every file of
   the change folder outside `.run/` the scratch folder no longer has.
   `changed` is their change-folder-relative paths, sorted, written with
   `/`;
5. remove the scratch tree's folder and prune git's worktree records,
   whatever happened after it was made;
6. decide the outcome: `failed` when a step above failed or the planner
   could not start, was paused or exited non-zero, `timed_out` when it hit
   its timeout, `unchanged` when `changed` is empty, and `planned`
   otherwise, with the failure's message or the harness's error as
   `output`;
7. append a `plan_ran` event to the change folder's
   own event stream through `append_event`, with that outcome,
   the planner's harness and model, the run's whole seconds as
   `duration`, the exit code when the planner exited, `changed` and any
   `output`;
8. for `planned`, leave the `running` record for rust-lint "Plan run lint
   reaction", which `run_command` delivers the event to when this command
   ends; for any other outcome, write the record with that outcome,
   `changed`, `at` now, no pid, the text of rust-storage
   `change_folder_seal` as `hash`, and `output` as the detail.

A file is outside `.run/` when rust-storage `is_state_path` says that its path
from the change folder is not osq's state, so a deeper folder named `.run` is
copied like any other.

It SHALL return an `Output` of the one line
`Planner for <folder>: <outcome>` whatever the outcome, and an error only
for a check of "Plan run checks". The changed files stay whatever the
outcome. It never approves, commits or runs a task.

#### Scenario: Worker outcomes
- **WHEN** a test runs `plan` with `001`, `--run` and `--worker` on a scratch git repository whose `osq.toml` names `[planner]` pi with model `m`, `[vcs]` enabled with `worktreeRoot` a scratch folder, and `[pi]` `bin` a fake pi that acts out the row's mode in its working directory, with an unapproved change `001-a` holding `plan-prompt.md`
- **THEN** the output line, the change folder, its `plan_ran` line and its record are the row's, the scratch tree's folder no longer exists, and `git worktree list` names the checkout only:

| Fake pi mode | Output | Change folder after | `plan_ran` | Record |
|---|---|---|---|---|
| writes `tasks/2.md` and changes `proposal.md` | `Planner for 001-a: planned` | holds the new `tasks/2.md` and `proposal.md` | `planned`, changed `proposal.md`, `tasks/2.md`, exit code 0 | `running` with this process's pid |
| changes nothing and exits 0 | `Planner for 001-a: unchanged` | unchanged | `unchanged`, no changed paths | `unchanged`, hash the folder's seal text |
| changes `proposal.md` and exits 1 | `Planner for 001-a: failed` | holds the changed `proposal.md` | `failed`, changed `proposal.md`, exit code 1 | `failed`, changed `proposal.md` |
| removes `tasks/1.md` | `Planner for 001-a: planned` | has no `tasks/1.md` | `planned`, changed `tasks/1.md` | `running` with this process's pid |

#### Scenario: Notes reach the planner
- **WHEN** the worker runs as in "Worker outcomes" with `--notes` `keep it small` and a fake pi that writes the prompt it was given to a file outside the repository
- **THEN** that prompt is the change's `plan-prompt.md` text followed by `\n\n## Notes from the human\n\nkeep it small\n\n` and the closing line of "Planner talk"

#### Scenario: A planner on another harness
- **WHEN** the worker runs as in "Worker outcomes" with a `[planner]` of `opencode` and then of `claude`, with the model `m` and a fake program that writes its arguments to `asked.txt` in the change folder
- **THEN** both give `Planner for 001-a: planned`, a `plan_ran` line with that harness, the model `m` and the changed path `asked.txt`, and no scratch tree, and only opencode's arguments hold `--agent` and `osq-planner`
