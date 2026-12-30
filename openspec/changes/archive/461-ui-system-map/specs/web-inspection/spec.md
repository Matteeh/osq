## ADDED Requirements

### Requirement: System map
The dashboard SHALL have a screen at `#/system` that shows every capability as a
part, under its group. A group with more than nine parts SHALL be split by the
folder the parts' code is in. Each part SHALL be a link to its docs page.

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
- **AND** each part is a link to its docs page, under the heading of its group
- **AND** only Decisions has a field to pick a decision

#### Scenario: System map loads
- **WHEN** the data module loads the system route
- **THEN** it asks for the docs and the graph, and nothing else

## MODIFIED Requirements

### Requirement: Typed UI data boundary
The React application SHALL have one data module that owns every report, graph,
inbox, change, and events access, and one server status client that owns the
`api/server` access. When typed `window.__OSQ_DATA__` exists, the
module SHALL prefer its report, graph, inbox, and keyed change documents;
otherwise it SHALL use only same-origin `/api/*` fetches, prefixed with
`/p/<project>` when the page is served under `/p/<project>/`. UI components
SHALL receive documents and callbacks and SHALL NOT invoke fetch or construct
an EventSource.

The UI SHALL import `MetricsReport`, `Inbox`, `WebGraph`, and `WebChange` using
`import type` only. No module below `src/` SHALL import from `packages/ui`, and
no module below `packages/ui` SHALL import a runtime value from `src/`. The
application SHALL use a small hash route for home, changes list, system
map, report, docs and change views, with no routing or state-management dependency. The empty
hash and `#/` SHALL open home, and an unknown hash, such as the address of a
view that is gone, SHALL open home.

On a `changed` event, the data layer SHALL refetch report, graph, and inbox plus
the open change when its id is listed or the id list is empty. It SHALL not
interpret paths, markers, or event payloads as application state.

#### Scenario: Static inlined documents
- **WHEN** the global data document contains the selected route's inputs
- **THEN** the view renders without a fetch or events connection

#### Scenario: Live invalidation
- **WHEN** an SSE changed event affects the selected change
- **THEN** the data layer refetches common documents and that change before updating the view

#### Scenario: Architecture boundary
- **WHEN** import-graph verification scans CLI and UI sources
- **THEN** dependency direction and type-only core imports satisfy the one-way boundary

#### Scenario: Address of each view
- **WHEN** the dashboard is opened at the address below
- **THEN** this view opens:

| address | view |
| --- | --- |
| none | `home` |
| `#/` | `home` |
| `#/changes` | `changes` |
| `#/changes/010-active-change` | `change` |
| `#/system` | `system` |
| `#/report` | `report` |
| `#/docs` | `docs` |
| `#/graph` | `home` |

### Requirement: Dashboard frame
Every dashboard screen SHALL be drawn inside `AppShell`, with the title `osq`,
the server's name when there is one, and a `Refresh` button. A change's page
SHALL belong to `Changes` in the menu, and every docs page to `Docs`. `Home`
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
