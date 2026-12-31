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
time SHALL read as a person says it, in the viewer's own time zone. The landed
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

#### Scenario: Running on home
- **WHEN** task 2 `Prices` of change `007` has run for 42 seconds
- **THEN** its row reads `Running` and `Task 2: Prices · for 42s`, and links to the change

#### Scenario: Landed on home
- **WHEN** change `007` finished at 10:07 the day before
- **THEN** its row reads `Landed` and `Finished yesterday 10:07`, and links to the change

#### Scenario: Row with nothing to open
- **WHEN** a row of the changes list has neither an address nor something to run
- **THEN** it is text, with no link and no button

### Requirement: Inbox kind labels
The dashboard's needs-you group SHALL say each kind in the words and the colour
the change has on every other screen, and in words of its own when the kind is
about something else than the state of a change. A kind the page does not know
SHALL read `Needs you`. It
SHALL have no label for a verification kind, because the inbox has none.

#### Scenario: Planning label
- **WHEN** `needsYouKindLabel('planning')` is called
- **THEN** it returns `Needs a plan`

#### Scenario: Not landed label
- **WHEN** `needsYouKindLabel('change-archived')` is called
- **THEN** it returns `Ready to land`

#### Scenario: After-land failed label
- **WHEN** `needsYouKindLabel('after-land-failed')` is called
- **THEN** it returns `Failed after landing`

#### Scenario: Validator failing label
- **WHEN** `needsYouKindLabel('validator-failing')` is called
- **THEN** it returns `Reviewer fails`

#### Scenario: Kinds in words
- **WHEN** `needsYouKindLabel` reads each kind
- **THEN** it reads:
  | kind | reads |
  | --- | --- |
  | planning | `Needs a plan` |
  | approval | `Waiting for you` |
  | task-dead | `Halted` |
  | task-regressed | `Halted` |
  | change-regressed | `Halted` |
  | change-archived | `Ready to land` |
  | after-land-failed | `Failed after landing` |
  | validator-failing | `Reviewer fails` |
  | autopilot-stopped | `Autopilot stopped` |
  | overlap-reapproved | `Approved again` |
  | something-new | `Needs you` |

### Requirement: Autopilot stop on the home view
The home view SHALL label an `autopilot-stopped` item `Autopilot stopped` and
say why in a sentence under its title. Its title SHALL link to the change page
when `autopilotStopped.change` is not null, and be plain text when it is
null, with the command that starts the queue again. A pure model file decides the route and the reason; the component only
renders them.

#### Scenario: Autopilot stopped label
- **WHEN** the label of the needs-you kind `autopilot-stopped` is read
- **THEN** it is `Autopilot stopped`

#### Scenario: Stop rows on the home view
- **WHEN** the home view renders an `autopilot-stopped` item with this `autopilotStopped`
- **THEN** the row is this

| change | reason | row |
| --- | --- | --- |
| `"003"` | `halted` | links `Orders` to the change page, then reads `The change halted.` |
| null | `not_approved` | shows `Orders are totalled` with no link, then reads `You have not approved the queue. Run osq queue approve` |

### Requirement: Overlap approved again on the home view
The home view SHALL label an `overlap-reapproved` item
`Approved again`, through `needsYouKindLabel` in
`packages/ui/src/home/labels.ts`.

#### Scenario: Overlap approved again label
- **WHEN** `needsYouKindLabel('overlap-reapproved')` is called
- **THEN** it returns `Approved again`

### Requirement: Land view
For a change document with a `land`, `Landing` on the change page SHALL open
to the parts below, readable at phone width:

- a headline: `Landed`; `Git is off`; `<branch> has <n> newer
  commits. Landing brings them in and runs the tests again.`; `Landing puts it
  into <branch>.`; or `It cannot land: the branch osq/<folder> is not there.`,
  with `commit` and `it` for one commit
- `Checks`: one item per gate with its name (`Task <n>`, `Verify`,
  `Check` or `Validator`), outcome, duration in whole seconds, the exit code
  of a failed gate, the validator's finding count, and its command as code;
  `None recorded` without gates
- `Size`: `<files> files changed, +<added> -<removed>`, or `Unavailable`
- `Spec changes`: per capability its added, modified, removed and renamed
  requirement names, a rename as `<from> → <to>`; `None` without any
- `What the agents reported`: per task its deviated and outside-scope text as
  plain preformatted text that wraps; `None` without any
- `Halted` with the reason and message when `halt` is set, and `Sync stopped`
  with the reason and message when `lastSyncStop` is set

The Land button stays the existing `land` action, and its result shows as
every action result does. A landed change SHALL show the same parts, and
no Land button, because its actions hold no `land`. A change document
without a `land` SHALL render exactly as before this requirement.

#### Scenario: Ready to land
- **WHEN** the change view renders an archived change whose `land` says the default branch has 3 new commits
- **THEN** it shows the checks, size, spec changes and what the agents reported, and says landing brings the 3 commits in and runs the tests again

#### Scenario: Landed record
- **WHEN** the change view renders a document whose `land.landed` is true
- **THEN** its headline is `Landed` and the other parts still show

#### Scenario: Land section before the actions
- **WHEN** the change view renders a document with a `land` and an action client
- **THEN** `Landing` comes before the tasks and the bar with the buttons

#### Scenario: Document without land unchanged
- **WHEN** the change view renders a document whose `land` is null or missing
- **THEN** the markup equals the markup it rendered before this requirement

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
is `<s>s` under 60 seconds, `<m> min` with the whole minutes from 60
seconds, and `unavailable` when `runningElapsedSeconds` is null; with no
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
| task 2 `running` with `runningElapsedSeconds` 42 | `Task 2 of 3 running · 42s` |
| task 2 `running` with `runningElapsedSeconds` 750 | `Task 2 of 3 running · 12 min` |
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
| `2026-10-14T09:30:42.000Z` | `Planning on server · 42s` |
| `2026-10-14T09:42:30.000Z` | `Planning on server · 12 min` |
| `2026-10-14T09:29:00.000Z` | `Planning on server · 0s` |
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
| `running`, task 2 of 3 for 42 seconds | `Task 2 of 3 running · 42s`, `Nothing for you to do. The inbox shows it when it needs you.` |
| `blocked`, detail `waiting for 001-a` | `1 of 3 tasks done`, `Waiting for 001-a` |
| `dead`, task 2 `Two` dead with reason `verify_red` and a result | `Task 2 stopped: Two`, `The task's own check failed (verify_red)`, `What the agent reported`, `Files it touched` |
| `revised`, changed `tasks/2.md` | `Revised plan ready`, `tasks/2.md` |
| `archived`, two passed gates, `main` 3 commits ahead | `All 2 checks passed`, `main has 3 newer commits`, `4 files changed, +12 -3` |
| `landed`, two done tasks with 1 attempt | `Landed`, `2 tasks, 2 first try` |
| `rejected`, reason `superseded` | `Rejected: superseded` |

### Requirement: Change page buttons
What a person can do SHALL sit in one bar at the bottom of the page that stays
in view while the page scrolls. It SHALL hold at most one main button, from
`page.main`, and the second one, from `page.second`; a page with nothing to do
and no answer to show SHALL have no bar. `Approve <number>` and `Land <number>`
SHALL show only while the loaded actions hold that verb. The plan buttons SHALL
show with or without actions, only when the document has a `planHandoff`, and
open the hand-off in a panel beside the page.

The head SHALL hold a `More actions` menu for what is rarely done: `Retry
change` when the actions hold a `retry` for the change, and `Reject…`, which
asks for a reason in a panel and waits until there is one. A `retry` with a
task target SHALL be a `Retry task <n>` button beside that task.

A tap SHALL post one request with the document's token, disable every action
button until it answers, then load the actions again. The answer SHALL show in
the bar until it is closed or the next tap: what the tap did when it worked, the
error message and its `Next:` step on failure, and the exit code and output one
press away. A 409 answer
SHALL show that another action is running. The actions SHALL load again
whenever a fresh change document arrives. A static export SHALL make no actions
request and show no action button.

`createActionClient(fetch)` in `packages/ui/src/change/actions-client.ts`
SHALL load `GET /api/actions/<id>`, giving null on 404, and post a
`WebActionRequest` without `change` as JSON with `Content-Type:
application/json` and `X-Osq-Token`.

#### Scenario: Buttons for each state
- **WHEN** the bar is drawn for change 424 in each state below, with a `planHandoff` and the actions below
- **THEN** its main and second button are:

| state | actions | main | second |
| --- | --- | --- | --- |
| `unplanned` | `plan` | none | none |
| `ready-for-approval` | `approve` | `Approve 424` | `Plan again` |
| `ready-for-approval` | not loaded | none | `Plan again` |
| `running` | `reject` | none | none |
| `dead` | `plan` | `Plan it` | none |
| `revised` | `approve` | `Approve 424` | `Plan it myself` |
| `archived` | `land` | `Land 424` | `Plan again` |
| `landed` | none | none | none |

#### Scenario: Menu entries
- **WHEN** `menuEntries` reads each set of actions below
- **THEN** the menu offers:

| actions | menu |
| --- | --- |
| `approve`, `reject` | `Reject…` |
| `retry change`, `reject`, `retry 2` | `Retry change`, `Reject…` |
| `approve` | nothing |

#### Scenario: Reject waits for a reason
- **WHEN** the reject panel is drawn with an empty reason, and with the reason `because`
- **THEN** its `Reject` button is disabled for the first and enabled for the second

#### Scenario: Retry beside its task
- **WHEN** the tasks are drawn with a retry for task `2`
- **THEN** task 2 has the only `Retry task 2` button, and it is disabled while an action is pending

#### Scenario: Result after a tap
- **WHEN** a tap answers with exit code 1, an error message, and next step `osq retry 001 2`
- **THEN** the view shows the exit code, the message, and `Next: osq retry 001 2`

#### Scenario: Static export has no buttons
- **WHEN** the change view renders without an action client
- **THEN** it shows no action button and makes no actions request

#### Scenario: Tap that worked
- **WHEN** each tap below answers with exit code 0 and the output `ok`
- **THEN** the bar says:
  | tap | says |
  | --- | --- |
  | approve | `Approved` |
  | land | `Landed` |
  | reject | `Rejected` |
  | retry | `osq tries again` |
  | plan | `The planner has started` |
- **AND** the exit code and the output are one press away

### Requirement: Approving on the change page
For a change document with a `review`, the block SHALL show the review's
notices under `Notices`. When `unusual` is false, it SHALL first read `Nothing
unusual`. Each of the first `maxShown` notices SHALL be an item that opens to
its detail and says what it asks of you in words (`Read this first`, `Worth a
look` or `Good to know`), not by colour alone. The other notices SHALL sit behind one line, `<k> more`. The
digest's flags SHALL follow under `Worth checking`, without those a notice with
the same id already says.

While a red notice has not been opened in the view, the Approve button SHALL
be disabled, with `Read these before you approve: <label>, <label>` beside
it. An Approve tap SHALL post `opened`, the ids of the notices opened so far,
sorted. A review without `notices` SHALL post none.

`Plan` SHALL open to `Goal`, `Non-goals`, `Surface`, `Decisions`, `Human steps`
and `Contract`, and `Spec changes` to every delta requirement: whether it is
new, changed, removed or renamed, its name, and its text now beside its text
after this change, one above the other when there is no room. An added
requirement's text now SHALL read `New requirement`, a removed one's text after
`Removed`, and a renamed one SHALL show `Renamed from <from>` with the living
text. A requirement with no living match SHALL say so. An empty section SHALL
show `None`. All of it SHALL be shown as written; no Markdown is rendered.

#### Scenario: Quiet notices
- **WHEN** a review's notices hold only a grey notice
- **THEN** the notices read `Nothing unusual` and show the grey notice with the words `Good to know`

#### Scenario: More notices than fit
- **WHEN** a review holds seven notices with `maxShown` 5
- **THEN** five items show and one line, `2 more`, opens to the other two

#### Scenario: Red notice holds Approve
- **WHEN** the actions hold `approve` and the review's red notice `removed_requirement` has not been opened
- **THEN** the Approve button is disabled and names `removes requirements`
- **AND** once it is opened nothing holds the button, and a tap posts `{"verb":"approve","opened":["removed_requirement"]}`

#### Scenario: Flags before approving
- **WHEN** a review's digest flags `removed_requirement` and `shared_file`, and its notices hold `removed_requirement`
- **THEN** only the `shared_file` flag is listed under `Worth checking`

#### Scenario: Plan in reading order
- **WHEN** the change view renders a document with a review
- **THEN** the headings appear in the order Goal, Non-goals, Surface, Decisions, Human steps, Contract, then the capability of its delta, then the tasks
