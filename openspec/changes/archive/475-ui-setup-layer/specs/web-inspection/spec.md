# web-inspection

## MODIFIED Requirements

### Requirement: Loop picture
`LoopPicture` in `packages/design` SHALL draw the steps it is given as one
ordered list with a name, and an arrow from each step to the next. In a box
wider than 640px six steps make a ring of two rows, and in a narrower one they
make a column. A step SHALL show its name, its note, one small square per
change, and links to its first two changes with their number, title and status.
More than two SHALL be counted in one link to every change. A crowded step SHALL
say so instead of its note. A line below SHALL say what the
squares mean, unless the picture is given another one.

A step that is given parts SHALL show them instead of changes: one line each
with a name and a tag, which opens to its note, its detail exactly as written
and its facts. A part that is off SHALL have a dashed border.

#### Scenario: Loop picture drawn
- **WHEN** it draws an empty Build step and a crowded Land step with four changes, under the name `The loop`
- **THEN** the steps are one ordered list named `The loop`, in the order given
- **AND** the empty step says its note and holds no link
- **AND** the crowded step says `Crowded: 4 wait for you` instead of its note
- **AND** it links its first two changes with number, title and status, then `2 more` to every change

#### Scenario: Loop parts drawn
- **WHEN** a step has the part Format, tagged `Script` with a detail, and Validator, tagged `Off` and off, with the line `Dashed is off`
- **THEN** each part is a line of its own with its name and tag, closed at first
- **AND** it opens to its note, its detail as written and its facts
- **AND** only the part that is off is dashed, and the line below is `Dashed is off`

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
- **THEN** it asks for the inbox, then the graph, then the step times and the setup
- **AND** the first update holds the inbox without a graph, and the ones after it both

## ADDED Requirements

### Requirement: Set up on the loop
The home view SHALL offer a second layer on the loop, Set up, that shows what
works on each step, from the document at `/api/setup`. A part's tag SHALL say who does it: `Your
tap`, `Agent`, `Script` or `osq`; or `Off` when nobody set it and `Does not run`
when `osq.toml` sets it and osq does not run it. A part SHALL say how often it
stopped one of the changes at `/api/steps`, and which key of `osq.toml` changes
it. One line above the loop SHALL name every part that is set and does not run,
and every part that is off. Nothing here writes a setting. A server that has no
such document SHALL show the loop without the choice, with no error.

#### Scenario: Set up on the loop
- **GIVEN** on Build the agent Coder, which stops for `blocked`, File check of osq, which stops for `scope_violation` and `vcs_violation`, and the script Format, which is off; on Check the idle agent Validator; on Land a tap of yours
- **WHEN** two finished changes stopped once for each of `scope_violation`, `vcs_violation`, `blocked` and `change_verify_red`
- **THEN** each part is on its own step, and no step has a change
- **AND** their tags are `Agent`, `osq`, `Off`, `Does not run` and `Your tap`, and only the third and the fourth are off
- **AND** Coder says `Stopped work 1 time lately.` and `Change it in osq.toml: [executor]`, and File check says 2 times
- **AND** Validator says `It is set, but osq does not run it.` first
- **AND** without the step times no part says how often it stopped work

#### Scenario: Set up in one line
- **WHEN** these parts are idle and off
- **THEN** the line is:
  | idle | off | line |
  | --- | --- | --- |
  | none | none | Everything you can set is on. |
  | A | none | Set, but osq does not run it: A. |
  | none | A, B | Off: A and B. |
  | A, B, C | D | Set, but osq does not run it: A, B and C. Off: D. |

#### Scenario: Set up on the home view
- **WHEN** the loop is drawn with a setup, and without one
- **THEN** with it, a choice between Now and Set up stands beside the heading
- **AND** Set up draws `What works on a change`, its line and every part
- **AND** without it, there is no choice and the loop shows every change

#### Scenario: Server without a setup
- **WHEN** home loads from a server that answers 404, or something else, at `/api/setup`
- **THEN** home loads without an error and without a setup
- **AND** a server that has one gives it to home
