## ADDED Requirements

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
| `archived`, two passed gates, `main` 3 commits ahead | `All 2 gates passed`, `main has 3 new commits since archive`, `4 files changed, +12 -3` |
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
the bar until it is closed or the next tap: the error message and its `Next:`
step on failure, and the exit code and output one press away. A 409 answer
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

### Requirement: Approving on the change page
For a change document with a `review`, the block SHALL show the review's
notices under `Notices`. When `unusual` is false, it SHALL first read `Nothing
unusual`. Each of the first `maxShown` notices SHALL be an item that opens to
its detail and says its severity in a word (`Red`, `Amber` or `Grey`), not by
colour alone. The other notices SHALL sit behind one line, `<k> more`. The
digest's flags SHALL follow under `Worth checking`, without those a notice with
the same id already says.

While a red notice has not been opened in the view, the Approve button SHALL
be disabled, with `Open each red notice to approve: <label>, <label>` beside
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
- **THEN** the notices read `Nothing unusual` and show the grey notice with the word `Grey`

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
| running for 750 seconds | `running` | `Running · 12 min` |
| done in 1 attempt, 12 seconds, `$0.50` | `done` | `Done · 1 attempt · 12s · $0.50` |
| dead with `timeout` after 2 attempts, 1300 seconds, `$1.20` reported by 1 of 2 | `failed` | `Stopped · It ran out of time (timeout) · 2 attempts · 21 min · $1.20 (1 of 2 attempts reported)` |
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

### Requirement: Look of screens not moved yet
Until every screen uses `packages/design`, `packages/ui/src/look.css` SHALL
style the plain buttons and cards of the others: a `button` at least 44px tall
with a 6px radius in the display font, on the surface with a line border, and a
card on the surface with a line border and an 8px radius. A rule there SHALL
NOT win over a class of `packages/design`. Headings SHALL use the display font,
and code the mono font.

#### Scenario: Plain buttons and cards
- **WHEN** the rules of `look.css` are read
- **THEN** a plain `button` has the surface background and accent text
- **AND** the card rule has no specificity

### Requirement: Shared pieces of a change page
`packages/design` SHALL export the pieces a change's page is made of:
`OpenNotice`, a notice whose text opens under it; `Raw`, text exactly as
someone wrote it; `ActionBar`, the buttons that stay at the bottom of the
screen; and `TaskList`, whose tasks can carry a note and more under the title.
How much a notice matters SHALL be said in a word, not only in a colour.

#### Scenario: Shared pieces drawn
- **WHEN** a red `OpenNotice`, a `Raw` of two lines, and a `TaskList` with a failed task that has a note and a button are rendered to HTML
- **THEN** the notice is a closed `details` with its word and title in the `summary` and its text below it
- **AND** the raw text keeps its line break, and markup in it is shown as text
- **AND** the task says its title, its state, its note and its button, in that order

## MODIFIED Requirements

### Requirement: Change evidence visualization
The change view SHALL render the brief body when present and otherwise the
proposal goal under a line that says so. It SHALL show nullable planner
attribution and the lines of "Task lines on the change page".

Each task SHALL expose its declared and resolved scope, acceptance lines,
verify command, human recertifications, and result text. Result text SHALL be
verbatim and collapsed initially in a native disclosure control. Missing
planner, reason, duration, cost, brief, result, or recertification evidence
SHALL be labeled unavailable, not reported or empty and SHALL not be inferred.

A running task SHALL show the elapsed seconds computed by the server. A
relevant changed event SHALL cause the data module to refetch the document, so
the view updates state and elapsed time without reading markers in the browser.

#### Scenario: Brief absent
- **WHEN** a change document has no brief body
- **THEN** the view says no brief was recorded and renders the proposal goal

#### Scenario: Folded result evidence
- **WHEN** a task has result text
- **THEN** the exact text is present inside a disclosure control that is closed initially

#### Scenario: Running change refresh
- **WHEN** a changed event affects the open running change
- **THEN** the view receives a freshly derived task state and elapsed value

### Requirement: Honest dashboard labels
The dashboard SHALL format every cost through one shared function. A null
cost, or a cost with zero reported coverage, SHALL read `not reported`. The
brief's heading SHALL be `Brief` alone, followed by a plain note when the
change has no brief. The repository totals SHALL show the unmarked count when
it is above zero.

#### Scenario: Unreported cost in the dashboard
- **WHEN** a view renders a null cost or a cost with zero reported coverage
- **THEN** it shows `not reported`, never `$0.0000` or `unavailable`

#### Scenario: Change without a brief
- **WHEN** a change has no brief
- **THEN** the heading reads `Brief` and a note under it says the proposal goal is shown instead

### Requirement: Dashboard status palette and hierarchy
A task status outside the change page SHALL render through one status badge: a
pill with a soft background, holding a dot in the status color, then the status
word. The change page names it as "Task lines on the change page" says, in the
same color.
`styles.css` SHALL map verified, dead, regressed, running and pending onto the
theme tokens, each to its own text color and soft background, none of them the
accent. Tables SHALL be left-aligned and full-width, with right-aligned tabular
numbers and a distinct header row. Headings SHALL set the hierarchy through
size and weight.

#### Scenario: Same status, every view
- **WHEN** dead tasks of two changes appear on the home view
- **THEN** both render the same badge with the word `dead`

#### Scenario: Statuses stay apart
- **WHEN** the status colors are resolved in light and in dark
- **THEN** the five text colors differ from each other and from the accent, and so do the five soft backgrounds

### Requirement: Land view
For a change document with a `land`, `Landing` on the change page SHALL open
to the parts below, readable at phone width:

- a headline: `Landed`; `Git is off`; `Not landed. <branch> has <n> new
  commits since archive; Land will merge them and run verify again`;
  `Not landed. <branch> has not moved since archive`; or `Not landed. Branch
  osq/<folder> not found`, with `commit` for one commit
- `Gates at archive`: one item per gate with its name (`Task <n>`, `Verify`,
  `Check` or `Validator`), outcome, duration in whole seconds, the exit code
  of a failed gate, the validator's finding count, and its command as code;
  `None recorded` without gates
- `Diff`: `<files> files changed, +<added> -<removed>`, or `Unavailable`
- `Spec changes`: per capability its added, modified, removed and renamed
  requirement names, a rename as `<from> → <to>`; `None` without any
- `Executor disclosures`: per task its deviated and outside-scope text as
  plain preformatted text that wraps; `None` without any
- `Halted` with the reason and message when `halt` is set, and `Sync stopped`
  with the reason and message when `lastSyncStop` is set

The Land button stays the existing `land` action, and its result shows as
every action result does. A landed change SHALL show the same parts, and
no Land button, because its actions hold no `land`. A change document
without a `land` SHALL render exactly as before this requirement.

#### Scenario: Ready to land
- **WHEN** the change view renders an archived change whose `land` says the default branch has 3 new commits
- **THEN** it shows the gates, diff, spec changes and disclosures, and says landing will merge the 3 commits and run verify again

#### Scenario: Landed record
- **WHEN** the change view renders a document whose `land.landed` is true
- **THEN** its headline is `Landed` and the other parts still show

#### Scenario: Land section before the actions
- **WHEN** the change view renders a document with a `land` and an action client
- **THEN** `Landing` comes before the tasks and the bar with the buttons

#### Scenario: Document without land unchanged
- **WHEN** the change view renders a document whose `land` is null or missing
- **THEN** the markup equals the markup it rendered before this requirement

### Requirement: Change page hand-off
The hand-off SHALL hold the heading
`Hand it to your planning agent`, `Paste this into a new agent session.`,
the `planHandoff.text` as written, the line `This folder
has no plan-prompt.md yet; run osq plan for this change first.` only when
`promptReady` is false, and a `Copy hand-off` button. Without a `planHandoff` there SHALL be no hand-off block.

When the change's `WebActions` hold a `plan` action, the hand-off block SHALL
start with a `Start planning` button as its main button, and the line
`Runs the planner on the server, in its own tree, and brings the plan back
here.` A tap SHALL run that action as every other action runs, and the button
SHALL be disabled while an action is pending. Without a `plan` action, or in
a static export, there SHALL be no `Start planning` button. When
`planRunLine(change)` is not null, the hand-off block SHALL show it
before the paste text.

A tap on `Copy hand-off` SHALL call `copyText(text, clipboard)` from
`packages/ui/src/change/HandoffBlock.tsx` with `navigator.clipboard`, which
resolves true after `writeText(text)` succeeds and false when the clipboard
is missing or `writeText` rejects. After true the button SHALL read
`Copied`; after false the block SHALL show `Copy failed; select the text
above.` A tap on `Plan it`, `Plan again` or `Plan it myself` SHALL show the
same hand-off in a panel beside the page, which starting the planner closes.

#### Scenario: Hand-off text
- **WHEN** the change view renders an `unplanned` document whose `planHandoff` is `{ text: 'You are the planner for osq change 001-demo.\n', promptReady: false }`
- **THEN** the hand-off block shows that text, the no-prompt line, and the `Copy hand-off` button

#### Scenario: Prompt ready
- **WHEN** the same document's `promptReady` is true
- **THEN** the hand-off block has no no-prompt line

#### Scenario: Copy outcome
- **WHEN** `copyText('block', clipboard)` runs with each clipboard below
- **THEN** it resolves:

| Clipboard | Result |
|---|---|
| `writeText` resolves, recording its argument | true, and `writeText` received `block` |
| `writeText` rejects | false |
| undefined | false |

#### Scenario: Start planning button
- **WHEN** the change view renders an `unplanned` document with an action client whose actions are one `plan` action, and `Start planning` is tapped
- **THEN** the hand-off block starts with `Start planning` and the line about the server, the client posted `{"verb":"plan"}` once, and the view shows the action's result

#### Scenario: Start planning after Plan it
- **WHEN** the change view renders a `dead` document with detail `needs steering`, actions holding `plan`, and `Plan it` is tapped
- **THEN** the opened hand-off block starts with `Start planning`

#### Scenario: No start without the action
- **WHEN** the change view renders the `unplanned` document without an action client, or with actions that hold no `plan`
- **THEN** there is no `Start planning` button and the hand-off block still shows `Copy hand-off`

#### Scenario: Last run outcome
- **WHEN** the change view renders an `unplanned` document whose `planRun` is `{ outcome: 'lint_red', startedAt: null, detail: '- tasks/1.md: bad' }`
- **THEN** the hand-off block shows `The last planner run left the plan failing osq lint.` before the paste text

### Requirement: Change page while planning
When the page's state is `planning`, the block SHALL show
`planningLine(change, now)` and `The plan comes back here when it lints clean.`,
and no hand-off and no plan button SHALL show. `ChangeView` SHALL pass
`now` as the time of its last render and render again every 30 seconds while
the state is `planning`, so the minutes move without a new document.

#### Scenario: Planning top block
- **WHEN** the change view renders a document whose `nextStep.state` is `planning` and whose `planRun.startedAt` is 750 seconds before `now`
- **THEN** it shows `Planning on server · 12 min` and `The plan comes back here when it lints clean.`, no `Copy hand-off` button, and no `Start planning`, `Plan it` or `Plan again` button

## REMOVED Requirements

### Requirement: Change actions
**Reason**: The buttons move into one bar at the bottom, and Reject into a panel.
**Migration**: "Change page buttons" replaces it.

### Requirement: Approve review view
**Reason**: The plan and the spec changes open separately, and the flags move to the block at the top.
**Migration**: "Approving on the change page" replaces it.

### Requirement: Notice block view
**Reason**: The notices are drawn with the shared design.
**Migration**: "Approving on the change page" replaces it.

### Requirement: Change page layout
**Reason**: The page is drawn with the shared design, and its order and markup change.
**Migration**: "Change page in order" and "Change page buttons" replace it.

### Requirement: Dashboard look
**Reason**: The change page no longer uses the classes it names.
**Migration**: "Look of screens not moved yet" replaces it.
