# rust-plan

## MODIFIED Requirements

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
   `--notes` is given, by what "Planner talk" adds, the scratch tree's root as the working directory, the pi harness built with
   `PiHarness::from_config`, the planner's harness and model, the task
   timeout and stall of `timeouts`, and each event the harness gives
   appended, when it comes and with the time it came, as one line to the change folder's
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
- **THEN** that prompt is the change's `plan-prompt.md` text followed by `\n\n## Notes from the human\n\nkeep it small\n\n` and the closing line of "Planner talk"

### Requirement: Plan file set operations
The plan feature SHALL offer two more operations, before the one of "Planner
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

### Requirement: Planner talk
A person SHALL be able to talk with the planner of a change that waits for
approval, one planner run at a time. A run is still a new planner that knows
only its prompt, so osq tells it what was said before.

When a run starts, it SHALL append a `plan_asked` event to the change folder's
`.run/events/planner.jsonl`, with the run's time and the text of `--notes`, or
null without it. When `--notes` is given, the planner's prompt is the
`plan-prompt.md` text followed by these parts, each after an empty line:

1. when rust-storage `read_planner_talk` gave messages before this run, the
   line `## The conversation so far`, and for each message `The person:` or
   `You:`, an empty line and its text;
2. the line `## Notes from the human`, an empty line and the notes;
3. the closing line `When you are done, end with a short message to the person in plain words: what you changed, or the one question you need answered.`

Without `--notes` the prompt is the `plan-prompt.md` text alone.

The last operation of the plan feature SHALL be `talk`, with the summary `Read
what a person and the planner said about a plan`, `Access::Read`, the path
`changes/{change}/talk` and the input `change`. It is no tool. It answers
`{"messages": [{"from": "person" or "planner", "text": <text>, "at": <time>}]}`
from `read_planner_talk`, writes nothing, and finds the change and refuses as
"Plan file operations" does.

#### Scenario: A planner that remembers
- **WHEN** the worker runs three times on a change whose `plan-prompt.md` is `# Prompt`, with `--notes` `Make it small`, with `--notes` `Smaller` and without, where the planner first writes `Thinking.` and then `Answer <n>.` for its run
- **THEN** the first prompt has the notes and the closing line and no conversation; the second has `## The conversation so far` with the person's `Make it small` and `You:` with `Answer 1.`, then the new notes and the closing line; and the third is `# Prompt` alone

#### Scenario: Reading the conversation
- **WHEN** `talk` is called for a change before any run, after a run with the notes `Make it small` and one without, and for a change that does not exist, and the feature's operations are read
- **THEN** the first answers no message; the second the person's `Make it small`, the planner's `Answer 1.` and the planner's `Answer 2.`, the first with the time of its run; the third gives the error `list_files` gives for it; and `talk` is the last operation, with the access, path and input above
