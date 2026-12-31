# Spec Delta: rust-plan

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
   harness `pi`, the planner's model, the run's whole seconds as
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

### Requirement: Queue approve
`queue approve` SHALL do what TypeScript's `osq queue approve` does. It
SHALL read `openspec/queue.md` as `queue` does, failing with the same
`FeatureError::failed` message `queue` gives when the file is missing or an
item does not parse, and then write nothing. Otherwise it SHALL write the
queue approval record with rust-storage `write_queue_approval`, giving every
item's slug and its "Queue item hash" in queue order, the approver, and the
current time written as JavaScript's `toISOString()` writes it, then remove
the autopilot stop with rust-storage `remove_autopilot_stop`, which is no error
when there is none. The approver is `<name>
<<email>>`, read from the git config keys `user.name` and `user.email` of
the project's git root, each empty when unset, when the config has
`vcs.enabled`, and empty otherwise. Its text SHALL be `Approved <n> queue
items (<hash>)`, where `<n>` is the number of items and `<hash>` the
written record's hash, followed, when the config's `autopilot.enabled` is
false, by a newline and
`Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue`,
as TypeScript prints its autopilot line, with no newline at the end. A
config or git error SHALL fail with its display.

#### Scenario: Queue approved
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on a scratch project with no `osq.toml` whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n`, written with `\n` escapes
- **THEN** its output text is `Approved 2 queue items (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)\nAutopilot is off; set enabled under [autopilot] in osq.toml to run the queue`, and `openspec/.run/queue-approval.md` is `---\napproved_at: 2026-10-24T12:00:00.000Z\napprover: ""\nitems:\n  a: sha256:385b8f156be919cc75a6262828b52ed52ef80c2b3e96394d93e63e97008c4f9a\n  b: sha256:884fa3bd023c88ffc6894adb16ead4141e7aefe357eb3b53cbd9fd0d097d0519\n---\n`

#### Scenario: Queue approved with autopilot on
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on the project of "Queue approved" with an `osq.toml` of `[autopilot]\nenabled = true`
- **THEN** its output text is `Approved 2 queue items (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)`

#### Scenario: Queue approver from git
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on the queue of "Queue approved" in a scratch git repository whose `osq.toml` has `[vcs]` with `enabled = true`, and whose local git config sets the row's keys
- **THEN** the record's `approver` line is the row's line:

| Git config | Approver line |
|---|---|
| `user.name` `Ann Example`, `user.email` `ann@example.com` | `approver: Ann Example <ann@example.com>` |
| `user.name` `Ann: "Q"`, `user.email` `a@b` | `approver: 'Ann: "Q" <a@b>'` |

#### Scenario: Queue approve clears a stop
- **WHEN** `queue approve` runs on the project of "Queue approved" whose `openspec/.run/autopilot-stop.md` is `---\nreason: not_approved\nitem: a\ncommand: osq queue approve\nat: 2026-10-22T10:00:00.000Z\n---\n`
- **THEN** it succeeds, the stop file is gone, and the approval record is written

#### Scenario: Unreadable queue is not approved
- **WHEN** `queue approve` runs on a scratch project whose `openspec/.run/autopilot-stop.md` is the file of "Queue approve clears a stop", with the row's queue
- **THEN** it fails with `FeatureError::failed`, the command `queue` and the message `queue` gives for that queue, no `openspec/.run/queue-approval.md` exists, and the stop file is unchanged:

| Queue |
|---|
| no `openspec/queue.md` |
| `## [a] A\n\nA.\n` |
| `## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n` |
