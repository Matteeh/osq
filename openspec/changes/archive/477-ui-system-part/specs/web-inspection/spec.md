# web-inspection

## MODIFIED Requirements

### Requirement: Dashboard frame
Every dashboard screen SHALL be drawn inside `AppShell`, with the title `osq`,
the server's name when there is one, and a `Refresh` button. A change's page
SHALL belong to `Changes` in the menu, the page of a part to `System`, and every
docs page to `Docs`. `Home`
SHALL say how many things need a person once the inbox has been read. The
browser tab's title SHALL name what is open, and opening a page SHALL start at
its top.

A screen that has nothing to draw yet SHALL say `Loading…`. One that already
has its documents SHALL stay while they are read again. When drawing a screen
fails, only that screen SHALL be replaced by a message, and the menu and every
other screen SHALL keep working. The screen SHALL get another try each time its
documents are read again. No screen SHALL make the page scroll sideways at 360
pixels.

#### Scenario: Menu of the dashboard
- **WHEN** the menu is built while 4 things need a person
- **THEN** the entries are `Home` at `#/`, `Changes` at `#/changes`, `System` at `#/system`, `Report` at `#/report` and `Docs` at `#/docs`, in that order
- **AND** only `Home` carries the 4

#### Scenario: Menu entry and title of a route
- **WHEN** the address below is open
- **THEN** the menu marks this entry and the tab has this title:

| address | entry | title |
| --- | --- | --- |
| `#/` | `Home` | `Home · osq` |
| `#/changes` | `Changes` | `Changes · osq` |
| `#/changes/445-ui-home-loop` | `Changes` | `445-ui-home-loop · osq` |
| `#/system` | `System` | `System · osq` |
| `#/system/pricing` | `System` | `pricing · osq` |
| `#/report` | `Report` | `Report · osq` |
| `#/docs` | `Docs` | `Docs · osq` |
| `#/docs/capabilities/pricing` | `Docs` | `pricing · osq` |
| `#/docs/adrs/020` | `Docs` | `ADR 020 · osq` |

#### Scenario: First load of a screen
- **WHEN** home is opened, then read again, then done
- **THEN** before the inbox is there, the page says `Loading…` and nothing else
- **AND** while it is read again, the screen stays and the button says `Refreshing…`
- **AND** afterwards the button says `Refresh`

#### Scenario: A screen that breaks
- **WHEN** drawing a screen fails with the error `no title`
- **THEN** the screen is replaced by an alert with `This screen could not be shown`, the error text and a `Try again` button
- **AND** without an error the screen is drawn as it is
- **AND** new documents give the screen another try, and the same ones do not

### Requirement: System map
The dashboard SHALL have a screen at `#/system` that shows every capability as a
part, under its group. A group with more than nine parts SHALL be split by the
folder the parts' code is in. Each part SHALL be a link to its own page.

The screen SHALL show one of four things about the parts at a time. Now shows
the open changes that write each part. Decisions shows the parts a picked
decision holds for. Gaps shows the scenarios no test names, without those of the
requirement `Code ownership`, which osq checks itself. Trouble shows how many
tasks of the finished changes that wrote a part needed another try, and marks at
most three parts, with the worst share and at least ten tasks. One sentence
above the parts SHALL give the answer, and what a mark means SHALL also be in
words. All of it SHALL come from the docs and graph documents.

#### Scenario: Parts by group
- **WHEN** the group `rust` has nine, and then ten, parts in `crates/kernel` and `crates/features`, and `tools` has one part
- **THEN** nine parts stay under `rust`, and `tools` has its own heading
- **AND** ten are under `rust: crates/kernel` and `rust: crates/features`

#### Scenario: Happening now on the map
- **WHEN** change 7 runs and writes `pricing`, one of three parts, and a landed change wrote `billing`
- **THEN** `pricing` is marked and holds change 7, and every other part says `Quiet`
- **AND** it says `Work is going on in 1 of 3 parts.`

#### Scenario: A decision on the map
- **WHEN** Decisions is open, and then decision 020 with the rule `Pure models.`, which holds for `pricing`, is picked
- **THEN** before one is picked, it asks for one and each part says how many it has
- **AND** `pricing` is marked with `Holds here`, and the others are faded with `Not here`
- **AND** it says `It holds for 1 of 3 parts: Pure models.`

#### Scenario: Gaps on the map
- **WHEN** `pricing` has three linked scenarios, two of them without a test, and one of `Code ownership`, `billing` has two with tests, and `mail` is not linked
- **THEN** the parts say `2 of 3 have no test`, `Every scenario has a test` and `Not linked to tests`
- **AND** it says that no test names 2 scenarios in 1 part, and that one may still cover them
- **AND** without a gap it says `Every linked scenario has a test that names it.`

#### Scenario: Trouble on the map
- **WHEN** a part's finished changes had this many tasks right on the first try, and a running change writes it too
- **THEN** a part whose finished changes had these tasks says:

| right first, all | says | look |
| --- | --- | --- |
| 8 of 10 | `2 of 10 tasks tried again` | marked |
| 7 of 9 | `2 of 9 tasks tried again` | plain |
| 10 of 10 | `0 of 10 tasks tried again` | plain |
| 0 of 0 | `No tasks so far` | plain |
- **AND** at most three parts are marked, the worst share first in the line above

#### Scenario: System map drawn
- **WHEN** the map of three parts in the groups `shop` and `tools` is drawn
- **THEN** it offers `Now`, `Decisions`, `Gaps` and `Trouble`
- **AND** each part is a link to its own page, under the heading of its group
- **AND** only Decisions has a field to pick a decision

#### Scenario: System map loads
- **WHEN** the data module loads the system route
- **THEN** it asks for the docs and the graph, and nothing else

## ADDED Requirements

### Requirement: Page of a part
The dashboard SHALL have a page at `#/system/<name>` for every part of the
system map. It SHALL answer what could break when the part changes: the parts
that use it, those that use it only through another one, and the parts it uses,
each a link to its own page, from the document at `/api/links`. One sentence
SHALL say how many that are. A part that document lacks, and a server without
it, SHALL say in words that osq cannot tell.

The page SHALL also say what the part is for, link to its docs page, list the
open changes that write it, and give its size and trouble: its requirements, its
finished changes, how many of their tasks needed another try, and which
scenarios no test names, without those of `Code ownership`. A name that is no
part SHALL show `No such part.` and a way back.

#### Scenario: What a change to a part could break
- **WHEN** `app` uses `shop`, `shop` uses `pricing` and `web`, `web` uses `pricing` and `shop`, and `pricing` uses `cents`
- **THEN** each part has these lists and says:
  | part | used by | through them | uses | says |
  | --- | --- | --- | --- | --- |
  | cents | pricing | app, shop, web | none | `A change here can break 1 part that uses it, and 3 more through that one.` |
  | pricing | shop, web | app | cents | `A change here can break 2 parts that use it, and 1 more through them.` |
  | web | shop | app | pricing, shop | `A change here can break 1 part that uses it, and 1 more through that one.` |
  | shop | app, web | none | pricing, web | `A change here can break 2 parts that use it.` |
  | app | none | none | shop | `No other part uses this one, so a change here stays here.` |
- **AND** a part the links lack gives nothing

#### Scenario: Numbers of a part
- **GIVEN** `pricing` with 2 requirements, a scenario of `Code ownership` and two of `Rounding`, of which a test names `Half up` and not `Below zero`
- **WHEN** a finished change with 8 of 10 tasks right first and the running change 7 write it, and another finished change writes `mail`
- **THEN** it has 2 requirements, 1 finished change, 2 of 10 tasks tried again and 1 of 2 scenarios without a test
- **AND** change 7 is the only work going on
- **AND** the gap is `Below zero` of `Rounding`
- **AND** a part without changes says `None yet`, and one whose code is not linked `Not known`

#### Scenario: Page of a part
- **WHEN** the pages of `pricing`, of `mail`, which the links lack, and of `missing`, which is no part, are drawn
- **THEN** its headings are `pricing`, `Work going on here`, `What could break` and `Size and trouble`, in that order
- **AND** it links to all parts, to its docs page, to change 7 and to the page of every part next to it
- **AND** `mail` has no work going on, and says osq reads uses from Rust crates only
- **AND** before the links are there it says `On its way.`, and on a server without them that it cannot tell
- **AND** a part `missing` says `No such part.` and links back to all parts

#### Scenario: Address of a part
- **WHEN** these addresses are opened
- **THEN** `#/system/pricing` opens the part `pricing`, and gives that address back
- **AND** `#/system/a%2Fb` opens nothing

#### Scenario: Page of a part loads
- **WHEN** the data module loads the page of a part
- **THEN** it asks for the docs and the graph, and then for the links
- **AND** a server without the links gives no error
