## ADDED Requirements

### Requirement: Autopilot planner starts
`queue --autopilot` SHALL run one autopilot planner step at the root, the
scheduled start ADR 033 decision 4 names, which rust-loop "Autopilot
starts" runs on every pass that may start it. It SHALL return an `Output`
whose text is the step's lines, each followed by a newline, or empty text
when it gives none, and SHALL, in this order:

1. read the root's `osq.toml` with rust-config `load_config`, failing with
   `FeatureError::failed` for `queue` and the `ConfigError`'s display;
2. when `autopilot.enabled` is false, give the line
   `Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue`
   and stop;
3. when rust-config `autopilot_blocker` gives a reason, give the line
   `Autopilot starts nothing: <reason>` and stop;
4. when rust-storage `read_autopilot_stop` gives a stop, give the line
   `Autopilot is stopped: <reason> — <command>` and stop;
5. when the root holds no `openspec/queue.md`, stop; when reading the queue
   and its states as `queue` does fails otherwise, write
   `openspec/.run/autopilot-stop.md` with rust-storage
   `write_autopilot_stop`, with the reason `queue_unreadable`, an empty
   item, no change, the command `osq queue approve`, `at` now and the
   message `queue` fails with as its detail, give the line
   `Autopilot stopped: queue_unreadable — osq queue approve` and stop;
6. when rust-storage `read_queue_approval` gives no approval, stop;
7. count the free slots: `autopilot.maxPlanners` minus the active change
   folders of the checkout, `<root>/openspec/changes/`, whose
   `read_autopilot_marker` gives a marker and whose `read_plan_run`, with
   the proc root `/proc`, gives a `running` record, and none when that is
   below one;
8. while a slot is free, start the planner of each active change folder of
   the checkout, in name order, whose marker reads and has no
   `planner_started_at` and which holds no `.run/approved`, so a step that
   stopped between making a change and starting its planner finishes;
9. while a slot is free, for each queue item in queue order whose state is
   `unplanned`, which has no unmet slug, and for which `item_approval`
   with its slug and "Queue item hash" gives `Approved`: make its change
   folder as `plan --next <slug>` does, with the same files, `plan-prompt.md`
   included, and the same refusals, passing over the item with no line
   and no file written when it refuses; then write the new folder's marker
   with `write_autopilot_marker`, with the item's slug, the queue
   approval's hash, `created_at` now and no other time, and start its
   planner.

Starting a planner SHALL do what `plan <folder> --run` does with no notes,
as "Plan run checks" and "Plan run start" say, failing the step with their
error, then rewrite the folder's marker with `planner_started_at` now, take
one slot and give the line `Autopilot started a planner for <folder>`.
Times are written as JavaScript's `toISOString()` writes them, from the
feature's clock. The step writes no file but those this requirement names,
so a step that starts nothing changes nothing.

#### Scenario: Autopilot steps that start nothing
- **WHEN** `PlanFeature::at(1795946400000)` runs `queue` with the arg `--autopilot` on a scratch git repository whose `osq.toml` and other files are the row's, where `<on>` is `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` and the queue is `## [a] A\n\nDepends on: nothing\n\nA.\n`
- **THEN** its output text is the row's, written with `\n` escapes, and the repository holds no new change folder and no new file under `openspec/.run/`:

| `osq.toml` | Other files | Output |
|---|---|---|
| none | the queue, approved | `Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue\n` |
| `[autopilot]\nenabled = true\n[vcs]\nenabled = true` | the queue, approved | `Autopilot starts nothing: osq.toml names no planner; add a [planner] table with harness and model\n` |
| `<on>` | the queue, approved, and `openspec/.run/autopilot-stop.md` with `reason: not_approved`, `item: a`, `command: osq queue approve` and `at: 2026-11-29T10:00:00.000Z` | `Autopilot is stopped: not_approved — osq queue approve\n` |
| `<on>` | no queue | empty |
| `<on>` | the queue, not approved | empty |

#### Scenario: Autopilot plans approved items
- **WHEN** `PlanFeature::at(1795946400000)`, built with a program that writes its arguments to a file and exits, runs `queue` with the arg `--autopilot` on a scratch git repository whose `osq.toml` is `[autopilot]\nenabled = true\nmaxPlanners = <n>\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` with `worktreeRoot` a scratch folder and the row's `<n>`, and whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: nothing\n\nD.\n`, after `queue approve` ran there and `d`'s body was then changed to `D changed.`
- **THEN** its output is one line `Autopilot started a planner for <folder>` per folder of the row, in order; each such folder holds the files `plan --next <slug>` makes, `plan-prompt.md` included, a `running` plan-run record with the started pid, and a marker with its item, the queue approval's hash, `created_at` and `planner_started_at` both `2026-11-29T10:00:00.000Z`; and the program's arguments were `plan`, `<folder>`, `--run` and `--worker` for each:

| `<n>` | Folders |
|---|---|
| 1 | `001-a` |
| 2 | `001-a`, `002-c` |
| 3 | `001-a`, `002-c` |

#### Scenario: Live planners take slots
- **WHEN** the step runs as in "Autopilot plans approved items" with the row's `<n>` on that repository after one step with `<n>` 1 made `001-a`, whose plan-run record the test then rewrites as `running` with the test process's pid
- **THEN** its output and new folders are the row's:

| `<n>` | Output | New folders |
|---|---|---|
| 1 | empty | none |
| 2 | `Autopilot started a planner for 002-c\n` | `002-c` |

#### Scenario: A change without a planner start is finished
- **WHEN** the step runs as in "Autopilot plans approved items" with `<n>` 1 on that repository whose only change is an unapproved `001-a` for the item `a` holding `plan-prompt.md` and the row's marker
- **THEN** its output and the program's calls are the row's:

| Marker | Output | Program calls |
|---|---|---|
| `planner_started_at` absent | `Autopilot started a planner for 001-a\n` | one, with `plan`, `001-a`, `--run`, `--worker` |
| `planner_started_at` set, and `.run/plan-run.md` `failed` with the folder's seal text as hash | empty, and `002-c` is not made | none |

#### Scenario: Unreadable queue stops autopilot
- **WHEN** the step runs as in "Autopilot plans approved items" with `<n>` 1 on that repository after its `openspec/queue.md` was rewritten to `## [a]\n`, and then runs a second time
- **THEN** the first output is `Autopilot stopped: queue_unreadable — osq queue approve\n`, `openspec/.run/autopilot-stop.md` is `---\nreason: queue_unreadable\nitem: ""\ncommand: osq queue approve\nat: 2026-11-29T10:00:00.000Z\n---\n<message>\n`, where `<message>` is the message `queue` fails with for that queue, and the second output is `Autopilot is stopped: queue_unreadable — osq queue approve\n`

## MODIFIED Requirements

### Requirement: Queue arguments
`PlanFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `queue` and `plan`. A `queue`
invocation whose one argument is `approve` SHALL run "Queue approve", and
one whose one argument is `--autopilot` SHALL run "Autopilot planner
starts". `--autopilot` stays out of the command's usage, since only the
loop starts it. Any other `queue` invocation with `n` arguments, `n` at
least one, SHALL return
`FeatureError::usage("queue", "expected no arguments, got <n>")`. Every
other failure of `queue` SHALL be `FeatureError::failed` with the command
`queue` and the message the other queue requirements name.

#### Scenario: Queue argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `queue` with args `x` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |
| `queue` with args `x`, `y` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `planx` with no args | `UnknownCommand` error displayed `unknown command: planx` |

#### Scenario: Autopilot step argument errors
- **WHEN** a test runs `queue` with the row's args with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Args | Error |
|---|---|
| `--autopilot`, `x` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `x`, `--autopilot` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |

#### Scenario: Queue approve argument errors
- **WHEN** a test runs the invocation in the row with a root whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n`
- **THEN** it gives the row's error and writes no `openspec/.run/` folder:

| Invocation | Error |
|---|---|
| `queue` with args `approve`, `x` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `queue` with args `Approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |
| `queue` with args `--approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |

### Requirement: Queue approve
`queue approve` SHALL do what TypeScript's `osq queue approve` does. It
SHALL read `openspec/queue.md` as `queue` does, failing with the same
`FeatureError::failed` message `queue` gives when the file is missing or an
item does not parse, and then write nothing. Otherwise it SHALL write the
queue approval record with rust-storage `write_queue_approval`, giving every
item's slug and its "Queue item hash" in queue order, the approver, and the
current time written as JavaScript's `toISOString()` writes it, then remove
`openspec/.run/autopilot-stop.md` when it exists. The approver is `<name>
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
