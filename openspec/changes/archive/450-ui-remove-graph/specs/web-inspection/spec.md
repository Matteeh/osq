## ADDED Requirements

### Requirement: Capability group in the graph document
Each `WebCapabilityNode` SHALL carry `group`: its living sidecar's group, or
null when it has no sidecar or the sidecar has a problem.

#### Scenario: Group of a capability node
- **WHEN** the graph document is built for a project whose `pricing` sidecar says `group: inventory`, whose `orders` has no sidecar and whose `broken` sidecar says `group: 7`
- **THEN** `pricing` has the group `inventory`
- **AND** `orders` and `broken` have the group null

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
application SHALL use a small hash route for home, changes list, report, docs
and change views, with no routing or state-management dependency. The empty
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
- **THEN** the entries are `Home` at `#/`, `Changes` at `#/changes`, `Report` at `#/report` and `Docs` at `#/docs`, in that order
- **AND** only `Home` carries the 4

#### Scenario: Menu entry and title of a route
- **WHEN** the address below is open
- **THEN** the menu marks this entry and the tab has this title:

| address | entry | title |
| --- | --- | --- |
| `#/` | `Home` | `Home · osq` |
| `#/changes` | `Changes` | `Changes · osq` |
| `#/changes/445-ui-home-loop` | `Changes` | `445-ui-home-loop · osq` |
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

### Requirement: Docs view
The dashboard SHALL add a `Docs` link to its navigation, after `Report`. On
`#/docs` it SHALL list the groups of the docs site in order, each a heading
with a link per capability and its purpose, then the ADRs, each a link with
its number, title and status. A capability route SHALL show the capability
page's group, purpose, requirements with their `shall` sentences and scenario
names, decisions with their rules and ADR links, Code ownership globs, the
code map when it is not null, and recent changes with their date and goal,
each change linking to its change view. An ADR route SHALL show its status,
a link to its successor when superseded, links to the capabilities it applies
to, its rule, and its body as preformatted text. A name or number the site
lacks SHALL show `No such page.` The view SHALL add no package, and at phone
width its text SHALL wrap instead of scrolling sideways.

#### Scenario: Docs index view
- **WHEN** the dashboard renders `#/docs` with the docs fixture's site
- **THEN** it shows the `billing` group before `ungrouped`, a link to `#/docs/capabilities/pricing`, and ADR 003 marked `superseded`

#### Scenario: Capability and ADR views
- **WHEN** the dashboard renders `#/docs/capabilities/pricing`, then `#/docs/adrs/003`, then `#/docs/adrs/999` with the docs fixture's site
- **THEN** the first shows `The engine SHALL price every unit in a quote at the tier its quantity falls in.`, `src/pricing/quote.ts:33` and a link to change `007`, the second shows a link to `#/docs/adrs/004`, and the third shows `No such page.`

## REMOVED Requirements

### Requirement: Capability archive graph visualization
**Reason**: The Graph screen is gone. On a real project it drew hundreds of crossing lines nobody could read.
**Migration**: Home shows the work in progress, `#/changes` every change, and `#/docs` each capability. `/api/graph` stays.

### Requirement: Capability groups in the graph
**Reason**: Most of it described the lanes of the Graph screen.
**Migration**: "Capability group in the graph document" keeps the part about the data.
