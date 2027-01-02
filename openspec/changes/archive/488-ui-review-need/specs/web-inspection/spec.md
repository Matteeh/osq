# web-inspection

## MODIFIED Requirements

### Requirement: Approving on the change page
For a change document with a `review`, the block SHALL say how much review the
plan needs, as "How much review a plan needs" says, and then the review's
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

### Requirement: Changes list rows
The `#/changes` view SHALL draw one row per change with the shared `ChangeRow`.
A whole row SHALL be one link to the change's page, a plain `href`, so it
opens in a new tab as any link does. A row SHALL show the id, the state in the
words the change page uses, the title, a note, and, for an open change, one
step per task.

A change is open until it has landed or was rejected. `changeSummary(node)`
in `packages/ui/src/changes/list-model.ts` SHALL build the row. The note SHALL
join with ` · ` how much review a waiting plan needs, the tasks done, an open change's `nextStep.detail`, the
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

## ADDED Requirements

### Requirement: How much review a plan needs
Where a plan waits for approval, the dashboard SHALL say how much review it
needs and why, as the server's `need` and `reviewNeed` say it. `needWords` in
`packages/ui/src/change/need-model.ts` SHALL give the words, a colour and the
reasons as sentences. On the change page it is the first thing in the block, in
the changes list the first words of the note, and on home the line under the
title. A server that does not say it, and a level the page does not know, SHALL
leave each of them as it is without one. The level never holds a button.

#### Scenario: How much review in words
- **WHEN** `needWords` reads the row's level with the reasons `One` and `Two`
- **THEN** it says:
  | level | words | tone |
  | --- | --- | --- |
  | `quick` | `Quick look` | `green` |
  | `normal` | `Normal review` | `neutral` |
  | `careful` | `Read carefully` | `amber` |
- **AND** without a level, and with one the page does not know, it says nothing

#### Scenario: How much review before approving
- **WHEN** the change view draws a plan that waits for approval, whose level is `careful` with the reasons `Removes 1 requirement` and `Has 3 tasks`
- **THEN** the block starts with `Read carefully` and `Removes 1 requirement. Has 3 tasks.`, before the notices
- **AND** without a level it starts with the notices

#### Scenario: Review level in a row
- **WHEN** the changes list draws a waiting plan of one task whose level is `quick`
- **THEN** its note is `Quick look · 0 of 1 task done`
- **AND** without a level it is `0 of 1 task done`

#### Scenario: Review level on home
- **WHEN** change `007` waits for approval and its level is `quick` with the reason `Only 1 task and 1 requirement`
- **THEN** its row says `Quick look. Only 1 task and 1 requirement.`
- **AND** it says `Read the plan, then approve it.` before the graph has loaded and without a level
