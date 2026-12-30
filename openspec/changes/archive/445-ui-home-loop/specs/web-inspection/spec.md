## ADDED Requirements

### Requirement: Loop picture
`LoopPicture` in `packages/design` SHALL draw the steps it is given as one
ordered list with a name, and an arrow from each step to the next. In a box
wider than 640px six steps make a ring of two rows, and in a narrower one they
make a column. A step SHALL show its name, its note, one small square per
change, and links to its first two changes with their number, title and status.
More than two SHALL be counted in one link to every change. A crowded step SHALL
say so instead of its note. A line below SHALL say what the squares mean.

#### Scenario: Loop picture drawn
- **WHEN** it draws an empty Build step and a crowded Land step with four changes, under the name `The loop`
- **THEN** the steps are one ordered list named `The loop`, in the order given
- **AND** the empty step says its note and holds no link
- **AND** the crowded step says `Crowded: 4 wait for you` instead of its note
- **AND** it links its first two changes with number, title and status, then `2 more` to every change

### Requirement: Loop on the home view
The home view SHALL place every open change of the graph document on one of six
steps: Idea, Plan, Approve, Build, Check and Land. A change's status SHALL use
the words of the changes list, with how many tasks are done while it runs, and
the next step's detail except on a change that is ready to land. A change waits
for a person when it needs a plan, is ready for approval, has a revised plan, is
halted or is ready to land. A step with more than three waiting changes SHALL be
crowded. Idea holds no change, because no document holds ideas yet.

#### Scenario: Step of a change
- **WHEN** a change with two tasks has the place, next step and tasks done below
- **THEN** it is on this step:

| place | next step | tasks done | step |
| --- | --- | --- | --- |
| active | `unplanned` | 0 of 2 | Plan |
| active | `planning` | 0 of 2 | Plan |
| active | `ready-for-approval` | 0 of 2 | Approve |
| active | `dead, revised` | 1 of 2 | Approve |
| active | `blocked` | 0 of 2 | Build |
| active | `running` | 1 of 2 | Build |
| active | `dead` | 1 of 2 | Build |
| active | `running` | 2 of 2 | Check |
| active | `dead` | 2 of 2 | Check |
| archived | `archived` | 2 of 2 | Land |
| archived | `dead` | 2 of 2 | Land |
| archived | `none` | 2 of 2 | none |
| rejected | `none` | 0 of 2 | none |

#### Scenario: Order on a step
- **WHEN** change 4 runs with one of two tasks done, 3 is blocked with the detail `waiting for 4`, and 5 and 6 are halted with a task left
- **THEN** Build holds 5, 6, 3 and 4 in that order
- **AND** they say `Halted`, `Halted`, `Blocked · waiting for 4` and `Running · 1 of 2 tasks done`
- **AND** only 5 and 6 are marked as waiting for a person

#### Scenario: Crowded step
- **WHEN** three, and then four, changes are ready to land
- **THEN** with three it is not crowded
- **AND** with four it says `Crowded: 4 wait for you`

#### Scenario: Home in order
- **WHEN** home shows an inbox with an approval and a graph with that change
- **THEN** the headings are Needs you, Where every change is, Running and Landed since last look, in that order
- **AND** the change is a link on the Approve step

#### Scenario: Home before the picture
- **WHEN** the inbox has loaded and the graph has not
- **THEN** the Needs you list is there and the picture says it is on its way

#### Scenario: Home loads its list first
- **WHEN** the data module loads the home route
- **THEN** it asks for the inbox and then the graph
- **AND** the first update holds the inbox without a graph, and the second both

### Requirement: Dashboard development server
`pnpm --filter @osq/ui dev` SHALL serve the dashboard's sources live and send
every `/api` request to a running `osq serve`, at `http://127.0.0.1:4173` or the
address in `OSQ_DEV_SERVER`. It SHALL NOT change what the server accepts: only
the page's own origin is sent as the server's address, and any other origin
passes through for the server to refuse.

#### Scenario: Development against a running server
- **WHEN** the page asks the development server for `/api/inbox`
- **THEN** the answer is the one `osq serve` gave, asked for under its own address

#### Scenario: Origins in development
- **WHEN** a request comes from the page itself, and another from `http://evil.example`
- **THEN** the page's own origin reaches the server as the server's address
- **AND** any other origin reaches it unchanged

## MODIFIED Requirements

### Requirement: Dashboard home
The home view SHALL render the `Inbox` document in three groups: Needs you,
Running, and Landed, with the loop between the first two. On a window at least
60rem wide the loop is beside the groups. Each needs-you item SHALL show its
kind in words, its change and task, and its exact `command` as code, and link to
its change page. Running items SHALL show their task and elapsed time. A paused
running item SHALL show its task and `paused until <YYYY-MM-DD HH:MM> UTC` from
its `pausedUntil` instead of an elapsed time. Landed items SHALL show their
archive time in the same form and SHALL be labelled as landed since the last
`osq` look. Each empty group SHALL say so in one line.

#### Scenario: Needs you
- **WHEN** the inbox holds a dead task
- **THEN** home shows it under Needs you with its `osq retry <id> <n>` command

#### Scenario: Quiet repository
- **WHEN** all three groups are empty
- **THEN** home shows one empty-state line per group and no error

#### Scenario: Paused task on home
- **WHEN** the inbox's running group holds a paused item for task 2 of change `007` with `pausedUntil` `2099-01-01T09:30:00.000Z`
- **THEN** home shows it under Running with `paused until 2099-01-01 09:30 UTC`, a link to change `007`, and no `elapsed` text
