## MODIFIED Requirements

### Requirement: Plan arguments
A `plan` invocation SHALL read its arguments in order: `--replan`, `--run`,
`--worker`, and `--print` or its short form `-p`, take no value; `--next` takes the argument
right after it as its slug when that argument exists and does not start with
`-`, and otherwise no value; `--brief` and `--notes` take the argument after
them as their value, whatever it is, `-` included; every other argument that
starts with `-` is refused; and every other argument is the name. Each flag
may be given once, `-p` and `--print` counting as one flag, and there may be
at most one name. For an argument that is refused, a flag given twice, a
flag with no value after it or a second name, `PlanFeature::run` SHALL
return
`FeatureError::usage("plan", "expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]")`
before it reads any file.

Then, before it reads any file, `plan` SHALL refuse with
`FeatureError::usage` for the command `plan` and TypeScript's message
without its `Error: ` prefix, checking in this order, the name being
trimmed and an empty name counting as none:

1. `--notes` without `--run`: `` `--notes` is valid only with `--run` ``;
2. `--run` and `--print`: `` `--run` cannot be combined with `--print` ``;
3. `--run` and `--brief`: `` `--run` cannot be combined with `--brief` ``;
4. `--run` and `--next`: `` `--run` cannot be combined with `--next` ``;
5. `--worker` without `--run`: `` `--worker` is valid only with `--run` ``;
6. `--next` and a name: `` `plan --next` cannot be combined with a change name ``;
7. `--next` and `--brief`: `` `plan --next` cannot be combined with --brief ``;
8. `--replan` without `--next`: `` `--replan` is valid only with `plan --next` ``;
9. neither `--next` nor a name: `` Provide a change name or use `plan --next` ``.

`--next` plans the next queue item, or with a slug the item "Named next
item" names, a name with `--brief` plans from a brief as "Plan from a
brief" says, a name with `--run` starts a headless planner as "Plan run
start" says, or with `--run` and `--worker` runs it as "Plan run worker"
says, and any other name is the id "Steering lookup" names. The usage
message above and the command's usage line name neither `--run` nor
`--worker`, which autopilot and `osq plan --run` itself pass.
Every other failure of `plan` SHALL be `FeatureError::failed` with the
command `plan` and the message the other plan requirements name.

#### Scenario: Plan argument errors
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error displayed `usage of plan: expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]`:

| Args |
|---|
| `--next`, `--next` |
| `--next`, `--replan`, `--replan` |
| `a`, `b` |
| `--steer` |
| `--next`, `-p`, `--print` |
| `x`, `--brief` |
| `x`, `--notes` |
| `x`, `--brief`, `a.md`, `--brief`, `b.md` |
| `--next`, `a`, `--next`, `b` |

#### Scenario: TypeScript argument refusals
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error for the command `plan` with the row's message, which TypeScript's `osq plan` gives after `Error: ` for the same args:

| Args | Message |
|---|---|
| `x`, `--notes`, `hi` | `` `--notes` is valid only with `--run` `` |
| `x`, `-p`, `--brief`, `b.md`, `--notes`, `hi` | `` `--notes` is valid only with `--run` `` |
| `x`, `--next` | `` `plan --next` cannot be combined with a change name `` |
| `--next`, `--brief`, `b.md` | `` `plan --next` cannot be combined with --brief `` |
| `--replan` | `` `--replan` is valid only with `plan --next` `` |
| `x`, `--replan` | `` `--replan` is valid only with `plan --next` `` |
| none | `` Provide a change name or use `plan --next` `` |
| `  ` | `` Provide a change name or use `plan --next` `` |
| `--print` | `` Provide a change name or use `plan --next` `` |

#### Scenario: Run argument refusals
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error for the command `plan` with the row's message:

| Args | Message |
|---|---|
| `x`, `--run`, `--print` | `` `--run` cannot be combined with `--print` `` |
| `x`, `--run`, `--brief`, `b.md` | `` `--run` cannot be combined with `--brief` `` |
| `--next`, `--run` | `` `--run` cannot be combined with `--next` `` |
| `x`, `--worker` | `` `--worker` is valid only with `--run` `` |
| `x`, `--notes`, `hi`, `--worker` | `` `--notes` is valid only with `--run` `` |
| `--run` | `` Provide a change name or use `plan --next` `` |
| `x`, `--run`, `--run` | `expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]` |

## ADDED Requirements

### Requirement: Plan run checks
`plan <id> --run`, with or without `--worker`, SHALL first load the root's
rust-config and then refuse with `FeatureError::failed` for the command
`plan`, checking in this order:

1. `vcs.enabled` is `false`: `` `osq plan --run` needs vcs.enabled ``;
2. rust-config `planner_named` is `false`:
   `` `osq plan --run` needs a [planner] table with harness and model in osq.toml ``,
   as ADR 033 decision 2 says;
3. the planner's harness is not `pi`:
   `` Rust `osq plan --run` runs the pi harness only; [planner] names <harness> ``;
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
| `[vcs]` enabled, `[planner]` claude with a model | unapproved, with `plan-prompt.md` | `` Rust `osq plan --run` runs the pi harness only; [planner] names claude `` |
| `[vcs]` enabled, `[planner]` pi with a model | no such folder | `` No change matching "001" in the checkout for osq plan --run `` |
| `[vcs]` enabled, `[planner]` pi with a model | approved | `` 001-a is approved; osq plan --run plans an unapproved change only `` |
| `[vcs]` enabled, `[planner]` pi with a model | unapproved, no `plan-prompt.md` | `` 001-a has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first `` |

### Requirement: Plan run worker
`plan <id> --run --worker [--notes <text>]` SHALL run one headless planner
for the change "Plan run checks" accepts, in this process, as ADR 019
decisions 4 to 7 say for a change in the checkout. It SHALL:

1. write `.run/plan-run.md` through rust-storage `write_plan_run` with the
   outcome `running`, no changed paths, `at` now and this process's pid;
2. make the scratch tree `.planning/<folder>` in the folder that holds
   rust-vcs `stacked_root`'s folder: remove any folder there and prune
   git's worktree records, add a worktree of the checkout's `HEAD` there
   with `worktree_add(<path>, "HEAD")`, run `vcs.prepare` in it when set,
   as approve does, with the harnesses kernel's `run_verify`, and replace
   `openspec/changes/<folder>/` in it with the change folder's files
   outside `.run/`;
3. start the planner with the runners kernel's `run_task`, role `Planner`,
   task `planner`, the change's `plan-prompt.md` text followed, when
   `--notes` is given, by `\n\n## Notes from the human\n\n<text>`, the
   scratch tree's root as the working directory, the pi harness built with
   `PiHarness::from_config`, the planner's harness and model, the task
   timeout and stall of `timeouts`, and each event the harness gives
   appended as one line to the change folder's
   `.run/events/planner.jsonl` through rust-storage `append_line`;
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
   `.run/events/change.jsonl` through `append_line`, with that outcome,
   harness `pi`, the planner's model, the run's whole seconds as
   `duration`, the exit code when the planner exited, `changed` and any
   `output`;
8. for `planned`, leave the `running` record for rust-lint "Plan run lint
   reaction", which `run_command` delivers the event to when this command
   ends; for any other outcome, write the record with that outcome,
   `changed`, `at` now, no pid, the text of rust-storage
   `change_folder_seal` as `hash`, and `output` as the detail.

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
- **THEN** that prompt is the change's `plan-prompt.md` text followed by `\n\n## Notes from the human\n\nkeep it small`

### Requirement: Plan run start
`plan <id> --run [--notes <text>]` without `--worker` SHALL start the
worker detached and return, as ADR 019 decision 3 says. After "Plan run
checks", it SHALL refuse with `FeatureError::failed` for `plan` and
`` a planner is already running for <folder> since <at> `` when rust-storage
`read_plan_run`, with the proc root `/proc`, gives a `running` record, with
`<at>` written `YYYY-MM-DD HH:MM UTC`. Otherwise it SHALL start the plan
feature's program with the arguments `plan`, `<folder>`, `--run`,
`--worker` and, when given, `--notes` and its text, in the root, in a new
process group, with no stdin and with stdout and stderr appended to the
change folder's `.run/logs/plan-run.log`, and not wait for it. It SHALL
then write `.run/plan-run.md` with the outcome `running`, no changed paths,
`at` now and the started process's pid, and return the line
`Planner started for <folder> (pid <pid>). Its outcome goes to openspec/changes/<folder>/.run/plan-run.md.`

The plan feature's program is the running executable, as
`std::env::current_exe` gives it, unless the feature was built with
`PlanFeature::with_program(path)`, which tests use.

#### Scenario: Start a planner
- **WHEN** a test runs `plan` with `001` and `--run`, and in a second case also `--notes` `keep it small`, on the repository of "Worker outcomes", with a feature built with a program that writes its arguments to a file and exits
- **THEN** the output is `Planner started for 001-a (pid <pid>). Its outcome goes to openspec/changes/001-a/.run/plan-run.md.` for the started pid, the record is `running` with that pid, and the program's arguments are `plan`, `001-a`, `--run`, `--worker`, followed in the second case by `--notes` and `keep it small`

#### Scenario: One planner at a time
- **WHEN** a test runs `plan` with `001` and `--run` on that repository while `001-a`'s `.run/plan-run.md` is `running` with the pid of the test process and at `2026-11-21T10:05:00.000Z`
- **THEN** it gives `Failed` for `plan` with `a planner is already running for 001-a since 2026-11-21 10:05 UTC`, starts no program and leaves the record unchanged
