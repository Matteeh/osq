## ADDED Requirements

### Requirement: Where it hurts on the loop
The home view SHALL say how the newest finished changes went, from the
document at `/api/steps`: how long a change usually takes on a step, and how
often work stopped there. Approve lasts from the ready plan to the approval,
Build from the first task's start to the last task done, Check from there to
the finished change, and Land from there to the landing. The usual time is the
one half of the changes stay under. A time osq did not record, or one that ends
before it starts, SHALL be left out, and fewer than five known times SHALL give
no usual time. A failed check of the whole change is a stop in Check, and every
other stop is one in Build.

Each step SHALL say its usual time and its stops under its note, and one line
above the loop SHALL name the slowest step and the step where work stops most.
A server that has no such document SHALL leave the loop as it is, with no error.

#### Scenario: Usual time of a step
- **WHEN** changes were approved this many minutes after their plan was ready
- **THEN** the usual time of Approve is:
  | minutes | usual |
  | --- | --- |
  | 10, 50, 20, 40, 30 | 30 |
  | 10, 20, 30, 40, 50, 60 | 30 |
  | 10, 20, 30, 40, 1000 | 30 |
  | 10, 20, 30, 40 | not known |
  | 10, 20, 30, 40, -5 | not known |

#### Scenario: Stops of a step
- **WHEN** two changes stopped twice on `change_verify_red`, and once each on `timeout`, `verify_red` and `blocked`
- **THEN** Check has 2 stops, Build has 3, and Approve and Land have none

#### Scenario: Where it hurts
- **GIVEN** five finished changes that took 70 minutes to approve, 30 to build, 3 to check and 1 to land, two of which failed the check of the whole change once
- **WHEN** home is drawn
- **THEN** above the loop it says `The slowest step is Approve: usually 1 h 10 min. Work stops most in Check: 2 times.` and `From the last 5 finished changes`
- **AND** Check says `Usually 3 min, stopped 2 times` and Land says `Usually 1 min`
- **AND** Idea and Plan say no time
- **AND** without the document, or with no finished change, the loop is drawn as before

#### Scenario: Server without step times
- **WHEN** home loads from a server that answers 404, or something else, at `/api/steps`
- **THEN** home loads without an error and without step times
- **AND** a server that has them gives them to home

## MODIFIED Requirements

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
- **THEN** it asks for the inbox, then the graph, then the step times
- **AND** the first update holds the inbox without a graph, and the ones after it both
