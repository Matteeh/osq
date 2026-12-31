# web-inspection

## MODIFIED Requirements

### Requirement: Dashboard home
The home view SHALL render the `Inbox` document in three groups: Needs you,
Running, and Landed, with the loop between the first two. On a window at least
60rem wide the loop is beside the groups. Every item SHALL be a row of the changes list that links to its change page: the
change's number, its state in words, its title and one line about it.

The line of a needs-you item SHALL say what happened or what to do, in plain
words and without a command, because the change page has the buttons. The line of
a running item SHALL name its task and how long it has run, and of a paused one
when it starts again. The line of a landed item SHALL say when it finished. A
time SHALL read as a person says it, in the viewer's own time zone; a text that
is no time SHALL stay as it is. The landed
group SHALL be labelled as landed since the last `osq` look. Each empty group
SHALL say so in one line.

#### Scenario: Needs you
- **WHEN** the inbox holds a dead task
- **THEN** home shows it under Needs you as `Halted`, with the number and title of the task that stopped, and links to its change

#### Scenario: Quiet repository
- **WHEN** all three groups are empty
- **THEN** home shows one empty-state line per group and no error

#### Scenario: Paused task on home
- **WHEN** the inbox's running group holds a paused item for task 2 of change `007` with `pausedUntil` `2099-01-01T09:30:00.000Z`
- **THEN** home shows it under Running as `Paused` with when it starts again, a link to change `007`, and not how long it ran

#### Scenario: Times as people say them
- **GIVEN** it is noon on 31 December 2026 in UTC
- **WHEN** these times are said in the time zone beside them
- **THEN** they read:
  | time | zone | reads |
  | --- | --- | --- |
  | 2026-12-31T21:07:00.000Z | UTC | `today 21:07` |
  | 2026-12-31T00:00:00.000Z | UTC | `today 00:00` |
  | 2026-12-30T10:07:00.000Z | UTC | `yesterday 10:07` |
  | 2026-12-30T23:30:00.000Z | Europe/Helsinki | `today 01:30` |
  | 2026-12-28T23:07:00.000Z | UTC | `28 Dec 23:07` |
  | 2099-01-01T09:30:00.000Z | UTC | `1 Jan 2099 09:30` |
  | someday | UTC | `someday` |

#### Scenario: Running on home
- **WHEN** task 2 `Prices` of change `007` has run for 42 seconds
- **THEN** its row reads `Running` and `Task 2: Prices · for 42 sec`, and links to the change

#### Scenario: Landed on home
- **WHEN** change `007` finished at 10:07 the day before
- **THEN** its row reads `Landed` and `Finished yesterday 10:07`, and links to the change

#### Scenario: Row with nothing to open
- **WHEN** a row of the changes list has neither an address nor something to run
- **THEN** it is text, with no link and no button

### Requirement: Change page model
`packages/ui/src/change/page-model.ts` SHALL export pure functions that turn
a `WebChange` into what the change page shows, reading only the document and
the arguments they name.

`changePage(change)` SHALL return `{ state, label, summary, main, second }`.
`state` SHALL be `rejected` when the location is `rejected`; else `unknown`
when `nextStep` is missing or null; else `revised` when `nextStep.state` is
`dead` and `autoSteer.outcome` is `ready`; else `nextStep.state`. Below,
`<n>` is the number of tasks, `<k>` the number whose state is `done`, and
the noun after a count is `task` when `<n>` is 1 and `tasks` otherwise:

| `state` | `label` | `summary` | `main` | `second` |
|---|---|---|---|---|
| `unplanned` | `Needs a plan` | `Not planned yet` | `copy` | null |
| `planning` | `Planning` | `Planner running` | null | null |
| `ready-for-approval` | `Waiting for you` | `<n> tasks · planned by <planner>`, or `<n> tasks` when the planner is null | `approve` | `plan-again` |
| `running` | `Running` | `<k> of <n> tasks done` | null | null |
| `blocked` | `Blocked` | `<k> of <n> tasks done` | null | null |
| `dead` | `Halted` | `<k> of <n> tasks done` | `plan-it` | null |
| `revised` | `Waiting for you` | `Halted · revised by the automatic planner` | `approve` | `plan-it-myself` |
| `archived` | `Ready to land` | `<n> tasks done · archived` | `land` | `plan-again` |
| `landed` | `Landed` | `<n> tasks done · landed` | null | null |
| `rejected` | `Rejected` | `<n> tasks` | null | null |
| `unknown` | `Change` | `<k> of <n> tasks done` | null | null |

`progressLine(change)` SHALL return `Task <number> of <n> running ·
<elapsed>` for the first task whose state is `running`, where `<elapsed>`
is the time in the words of the report, as `42 sec`, `35 min` or `2 h 5 min`,
and `unavailable` when `runningElapsedSeconds` is null; with no
running task it SHALL return `<k> of <n> tasks done`.

`planningLine(change, now)` SHALL return `Planning on server · <elapsed>`,
with `<elapsed>` formatted as in `progressLine` from the whole seconds
between `planRun.startedAt` and `now`, a time in milliseconds, and never less
than 0; `<elapsed>` SHALL be `unavailable` when `planRun` or its `startedAt`
is missing or null.

`planRunLine(change)` SHALL return null unless `planRun` is set, and then by
its outcome: `The last planner run changed nothing.` for `unchanged`, `The
last planner run left the plan failing osq lint.` for `lint_red`, `The last
planner run timed out.` for `timed_out`, `The last planner run failed:
<line>` for `failed` with `<line>` the first line of `detail`, or `The last
planner run failed.` when `detail` is null, and null for `running` and
`ready`.

`haltFacts(change)` SHALL return `{ heading, reason, touched }` for the first
task whose state is `dead` or `regressed`: `Task <number> stopped: <title>`,
its `reason` or `unavailable`, and the paths of the last line of its result
that starts with `Touched: `, split on `, `, or none. With no such task it
SHALL return `The change stopped`, `nextStep.detail` or `unavailable`, and
no paths.

`landLine(land)` SHALL return the first line that applies: `Halted:
<halt.message>` when `halt` is set; `Sync stopped: <lastSyncStop.message>`
when `lastSyncStop` is set; `<gate> failed` for the first gate whose outcome
is `failed`, with the gate named `Task <n>`, `Verify`, `Check` or
`Validator`; `No checks recorded` without gates; else `All <g> checks passed`,
with `check` when `<g>` is 1.

`landedLine(change)` SHALL return `<n> tasks, <f> first try`, where `<f>`
counts the done tasks with exactly 1 attempt.

#### Scenario: Page per state
- **WHEN** `changePage` reads a document with three tasks, one of them done, planner `claude-opus-5-5`, and each next step below
- **THEN** it returns:

| Document | `state` | `label` | `summary` | `main` | `second` |
|---|---|---|---|---|---|
| `nextStep.state` `unplanned` | `unplanned` | `Needs a plan` | `Not planned yet` | `copy` | null |
| `nextStep.state` `ready-for-approval` | `ready-for-approval` | `Waiting for you` | `3 tasks · planned by claude-opus-5-5` | `approve` | `plan-again` |
| `nextStep.state` `running` | `running` | `Running` | `1 of 3 tasks done` | null | null |
| `nextStep.state` `blocked` | `blocked` | `Blocked` | `1 of 3 tasks done` | null | null |
| `nextStep.state` `dead`, `autoSteer` null | `dead` | `Halted` | `1 of 3 tasks done` | `plan-it` | null |
| `nextStep.state` `dead`, `autoSteer.outcome` `ready` | `revised` | `Waiting for you` | `Halted · revised by the automatic planner` | `approve` | `plan-it-myself` |
| `nextStep.state` `archived` | `archived` | `Ready to land` | `3 tasks done · archived` | `land` | `plan-again` |
| `nextStep.state` `landed` | `landed` | `Landed` | `3 tasks done · landed` | null | null |
| location `rejected`, `nextStep` null | `rejected` | `Rejected` | `3 tasks` | null | null |
| no `nextStep` field | `unknown` | `Change` | `1 of 3 tasks done` | null | null |

#### Scenario: Progress line
- **WHEN** `progressLine` reads a document with three tasks, one done, and the tasks below
- **THEN** it returns:

| Tasks | Line |
|---|---|
| task 2 `running` with `runningElapsedSeconds` 42 | `Task 2 of 3 running · 42 sec` |
| task 2 `running` with `runningElapsedSeconds` 750 | `Task 2 of 3 running · 13 min` |
| task 2 `running` with `runningElapsedSeconds` null | `Task 2 of 3 running · unavailable` |
| no running task | `1 of 3 tasks done` |

#### Scenario: Halt facts
- **WHEN** `haltFacts` reads a document whose task 4, `Inbox rows`, is `dead` with reason `verify_red` and a result ending in `Touched: src/core/status/inbox.ts, tests/inbox.test.ts`
- **THEN** it returns heading `Task 4 stopped: Inbox rows`, reason `verify_red`, and touched `src/core/status/inbox.ts` and `tests/inbox.test.ts`; and for a document with no dead or regressed task and `nextStep.detail` `needs steering`, heading `The change stopped`, reason `needs steering`, and no paths

#### Scenario: Land line
- **WHEN** `landLine` reads each land view below
- **THEN** it returns:

| Land view | Line |
|---|---|
| four gates, all `passed` | `All 4 checks passed` |
| one gate, `passed` | `All 1 check passed` |
| task 2 gate `failed` | `Task 2 failed` |
| no gates | `No checks recorded` |
| `lastSyncStop` message `merge conflict in src/a.ts` | `Sync stopped: merge conflict in src/a.ts` |
| `halt` message `verify failed after sync` and `lastSyncStop` set | `Halted: verify failed after sync` |

#### Scenario: Landed line
- **WHEN** `landedLine` reads a document with four done tasks, three of them with 1 attempt and one with 2
- **THEN** it returns `4 tasks, 3 first try`

#### Scenario: Planning page
- **WHEN** `changePage` reads a document with three tasks whose `nextStep.state` is `planning`
- **THEN** it returns state `planning`, label `Planning`, summary `Planner running`, and null `main` and `second`

#### Scenario: Planning line
- **WHEN** `planningLine` reads a document whose `planRun.startedAt` is `2026-10-14T09:30:00.000Z` with each `now` below
- **THEN** it returns:

| `now` | Line |
|---|---|
| `2026-10-14T09:30:42.000Z` | `Planning on server · 42 sec` |
| `2026-10-14T09:42:30.000Z` | `Planning on server · 13 min` |
| `2026-10-14T09:29:00.000Z` | `Planning on server · 0 sec` |
| any, with `planRun` null | `Planning on server · unavailable` |

#### Scenario: Planner run line
- **WHEN** `planRunLine` reads each `planRun` below
- **THEN** it returns:

| `planRun` | Line |
|---|---|
| null | null |
| `running` | null |
| `ready` | null |
| `unchanged` | `The last planner run changed nothing.` |
| `lint_red` | `The last planner run left the plan failing osq lint.` |
| `timed_out` | `The last planner run timed out.` |
| `failed`, detail `exit 1\nmore` | `The last planner run failed: exit 1` |
| `failed`, detail null | `The last planner run failed.` |

### Requirement: Change page while planning
When the page's state is `planning`, the block SHALL show
`planningLine(change, now)` and `The plan comes back here when it lints clean.`,
and no hand-off and no plan button SHALL show. `ChangeView` SHALL pass
`now` as the time of its last render and render again every 30 seconds while
the state is `planning`, so the minutes move without a new document.

#### Scenario: Planning top block
- **WHEN** the change view renders a document whose `nextStep.state` is `planning` and whose `planRun.startedAt` is 750 seconds before `now`
- **THEN** it shows `Planning on server · 13 min` and `The plan comes back here when it lints clean.`, no `Copy hand-off` button, and no `Start planning`, `Plan it` or `Plan again` button

### Requirement: Change page in order
The change view SHALL be one page for every change, built from `changePage`
and drawn with the shared components of `packages/design`, in this order:

1. The head: the change's number, `page.label` as a pill in the state's
   colour, the title as the `h2` with id `change-view-title`, and
   `page.summary`. The colour and the live dot come from `state-model.ts`, the
   same ones the changes list uses.
2. The error with its `Retry` button, when the document could not be loaded.
3. One block that says what the change needs now, by state.
4. The details, each one line that opens and only there when it has content:
   `Brief`, `Plan`, `Spec changes · <n>`, `Landing`, `Tasks · <k> of <n>
   done`, `Approval digest`, `To run in a terminal` with the actions' `manual`
   commands, and `About this change` with the header's facts. All start closed,
   except the tasks of a change that is running, blocked or halted.
5. The bar of "Change page buttons".

The page SHALL work at 390 px wide with no horizontal page scroll. The page's
state SHALL NOT carry over from one change to another.

#### Scenario: Page in order
- **WHEN** the change view renders a `ready-for-approval` document 424 with a brief, a review with notices and one delta requirement, and two tasks
- **THEN** these appear in this order: `424`, `Waiting for you`, the title, `2 tasks`, `Notices`, `Brief`, `Plan`, `Spec changes · 1`, `Tasks · 0 of 2 done`, `Approval digest`, `About this change`
- **AND** no detail is open, and the same change while running has only `Tasks · 0 of 2 done` open

#### Scenario: Block for each state
- **WHEN** the change view renders a document in each state below
- **THEN** its block holds these texts:

| state | block holds |
| --- | --- |
| `unplanned` | `Hand it to your planning agent`, `Copy hand-off` |
| `ready-for-approval` | `Notices`, `Nothing unusual` |
| `running`, task 2 of 3 for 42 seconds | `Task 2 of 3 running · 42 sec`, `Nothing for you to do. The inbox shows it when it needs you.` |
| `blocked`, detail `waiting for 001-a` | `1 of 3 tasks done`, `Waiting for 001-a` |
| `dead`, task 2 `Two` dead with reason `verify_red` and a result | `Task 2 stopped: Two`, `The task's own check failed (verify_red)`, `What the agent reported`, `Files it touched` |
| `revised`, changed `tasks/2.md` | `Revised plan ready`, `tasks/2.md` |
| `archived`, two passed gates, `main` 3 commits ahead | `All 2 checks passed`, `main has 3 newer commits`, `4 files changed, +12 -3` |
| `landed`, two done tasks with 1 attempt | `Landed`, `2 tasks, 2 first try` |
| `rejected`, reason `superseded` | `Rejected: superseded` |

### Requirement: Task lines on the change page
The tasks SHALL be one list, readable at phone width without a sideways
scroll. `taskItem(task)` in `packages/ui/src/change/task-model.ts` SHALL build
each line: the task's number and title, its step, and a note joined with ` · `.
A task that never ran SHALL say only its state; one that ran also says its
attempts, time and cost, and the cost says how many attempts reported one when
not all did. A stop reason SHALL be said in words, with osq's own name for it
in brackets, and one without words shown as it is.

#### Scenario: Task lines
- **WHEN** `taskItem` reads task 2 `Two` in each case below
- **THEN** its step and note are:

| case | step | note |
| --- | --- | --- |
| never ran | `waiting` | `Waiting` |
| running for 750 seconds | `running` | `Running · 13 min` |
| done in 1 attempt, 12 seconds, `$0.50` | `done` | `Done · 1 attempt · 12 sec · $0.50` |
| dead with `timeout` after 2 attempts, 1300 seconds, `$1.20` reported by 1 of 2 | `failed` | `Stopped · It ran out of time (timeout) · 2 attempts · 22 min · $1.20 (1 of 2 attempts reported)` |
| regressed after 1 attempt, no time and no cost | `failed` | `Passed before, fails now · 1 attempt · time unavailable · cost not reported` |

#### Scenario: Stop reasons in words
- **WHEN** `reasonWords` reads each reason below
- **THEN** it returns:

| reason | words |
| --- | --- |
| `verify_red` | `The task's own check failed (verify_red)` |
| `change_verify_red` | `The whole project's check failed after this task (change_verify_red)` |
| `blocked` | `The agent could not do it as planned and says what it needs (blocked)` |
| `crashed` | `The agent stopped without finishing (crashed)` |
| `scope_violation` | `It changed files the plan does not give it (scope_violation)` |
| `needs steering` | `needs steering` |

### Requirement: Report numbers
The report's numbers SHALL come from pure functions over the report document
and the graph document, reading only fields both servers send. A change SHALL
count as finished when it is archived with a valid recorded time.

The headline SHALL cover the 30 newest finished changes and SHALL compare them
with the 30 before them, when there are that many: how long they took from the
first to the last, the part of tasks right on the first try, and the middle
cost and middle agent time of one change. A number built from only some of the
changes SHALL say for how many it is known. The middle time SHALL be shown only
when at least half of the changes recorded theirs. A missing number SHALL NOT
be guessed or shown as zero.

#### Scenario: Finished changes
- **WHEN** change 1 is archived on 1 December and 6 on 3 December, 2 is archived without a time, 3 with the time `someday`, 4 is active and 5 rejected
- **THEN** they are 6 and then 1

#### Scenario: The last changes in numbers
- **WHEN** 30 changes finished an hour apart, with one of their 60 tasks wrong on the first try, half of them costing $0.10 and half $0.30, and 20 minutes of work each, and the 30 before finished a day apart, with 15 of 60 tasks wrong, for $0.50 and 40 minutes each
- **THEN** the numbers are as below:

| label | value | note |
| --- | --- | --- |
| They took | 29 hours | 29 days before |
| Tasks right on the first try | 98% | 59 of 60 · 75% before |
| Building one change usually costs | $0.20 | $6.00 in all · $0.50 before |
| Agents usually work on one change for | 20 min | 40 min before |

#### Scenario: Numbers osq did not record
- **WHEN** 10 changes are finished, none recorded a cost and 4 recorded a time
- **THEN** the cost says `not reported` and `known for 0 of 10`
- **AND** the time says `not recorded` and `known for 4 of 10`
- **AND** the note says `There are too few to compare with yet.`

#### Scenario: Changes per week
- **WHEN** changes finished on 30, 28 and 27 December and on 9 and 8 November 2026
- **THEN** the columns are `9 Nov` to `28 Dec` with 1, 0, 0, 0, 0, 0, 1 and 2

#### Scenario: Why work stopped
- **WHEN** work stopped 2 times for `timeout`, 5 for `change_verify_red` and 3 for `brand_new`
- **THEN** the rows are `The whole project's check failed after this task` with 5, `brand_new` with 3 and `It ran out of time` with 2

#### Scenario: Most expensive changes
- **WHEN** change 7 cost $0.10, change 6 reported no cost and change 5 cost $0.40
- **THEN** 5 comes first with `$0.40`, then 7 with `$0.10`, and 6 is not there
- **AND** each opens its change

#### Scenario: Where the work was
- **WHEN** the newest change writes `billing` twice and `pricing` once, the next writes `pricing`, and the 31st newest writes `billing`
- **THEN** `pricing` comes first with `2 changes`, then `billing` with `1 change`
- **AND** each opens its docs page

#### Scenario: Numbers in words
- **WHEN** a number of the kind below is written for a person
- **THEN** it reads as below:

| kind | number | text |
| --- | --- | --- |
| part | 0.929 | 93% |
| part | 0.999 | 99% |
| part | 1 | 100% |
| hours | 1 | 1 hour |
| hours | 47 | 47 hours |
| hours | 48 | 2 days |
| seconds | 42 | 42 sec |
| seconds | 59.6 | 1 min |
| seconds | 2100 | 35 min |
| seconds | 7500 | 2 h 5 min |
| tokens | 950 | 950 |
| tokens | 3383646984 | 3.4 billion |

### Requirement: Changes list rows
The `#/changes` view SHALL draw one row per change with the shared `ChangeRow`.
A whole row SHALL be one link to the change's page, a plain `href`, so it
opens in a new tab as any link does. A row SHALL show the id, the state in the
words the change page uses, the title, a note, and, for an open change, one
step per task.

A change is open until it has landed or was rejected. `changeSummary(node)`
in `packages/ui/src/changes/list-model.ts` SHALL build the row. The note SHALL
join with ` · ` the tasks done, an open change's `nextStep.detail`, the
rejection reason, what planning and building cost together through the shared
cost formatter, and when it finished as a person says it, leaving out what a
change does not have. The detail of a change that is ready to land SHALL be left
out, because its state says it. A total that misses some of the cost SHALL say
`at least`, and the cost SHALL be left out only when no session or task ran.

#### Scenario: Rows in words
- **GIVEN** it is noon on 31 December 2026 in UTC
- **WHEN** `changeSummary` reads each change below, named by its location and `nextStep.state`; an active one has two of four tasks done and has not run, and the landed one ran with one of two costs reported and was planned once with none
- **THEN** it has the status, tone, live dot and note below:

| change | status | tone | live | note |
| --- | --- | --- | --- | --- |
| active, `unplanned` | `Needs a plan` | `accent` | no | `2 of 4 tasks done` |
| active, `ready-for-approval` | `Waiting for you` | `accent` | no | `2 of 4 tasks done` |
| active, `planning` | `Planning` | `blue` | yes | `2 of 4 tasks done` |
| active, `running` | `Running` | `blue` | yes | `2 of 4 tasks done` |
| active, `blocked`, detail `waiting for 421` | `Blocked` | `neutral` | no | `2 of 4 tasks done · waiting for 421` |
| active, `dead` | `Halted` | `red` | no | `2 of 4 tasks done` |
| active, `dead`, `autoSteer` `ready` | `Waiting for you` | `accent` | no | `2 of 4 tasks done · revised plan ready` |
| archived, `archived`, detail `not landed` | `Ready to land` | `green` | no | `4 of 4 tasks done · finished 28 Dec 20:00` |
| archived, null | `Landed` | `neutral` | no | `1 of 1 task done · cost at least $1.25 · finished 20 Dec 20:00` |
| archived, null, planned for $0.05 and built for $1.25 | `Landed` | `neutral` | no | `1 of 1 task done · cost $1.30 · finished today 09:07` |
| archived, null, built with no cost reported | `Landed` | `neutral` | no | `1 of 1 task done · cost not reported · finished yesterday 09:07` |
| rejected, null, reason `Not needed` | `Rejected` | `neutral` | no | `0 of 3 tasks done · Not needed` |

#### Scenario: Task steps in a row
- **WHEN** a change's tasks are `done`, `running`, `dead`, `regressed` and `pending`
- **THEN** its steps are done, running, failed, failed and waiting
- **AND** the same change has no steps once it has landed
