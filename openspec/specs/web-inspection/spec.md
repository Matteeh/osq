# web-inspection Specification

## Purpose

Provides a local read-only HTTP and browser projection of osq's filesystem
state for delivery reporting, capability history, and detailed change evidence.

## Requirements

### Requirement: Stable web inspection documents
The web inspection core SHALL derive `WebGraph` and `WebChange` documents from
the current project tree and SHALL compose the established proposal and task
parsers, marker-state derivation, deterministic scope resolver, planning
reader, report event semantics, and show projection. It SHALL not introduce a
second authoritative state, persist an index, or estimate absent observations.

`WebGraph` SHALL contain deterministically ordered capability and change nodes
and typed edges. A capability node SHALL come from a current
`openspec/specs/<capability>/spec.md` folder and contain its id and complete
spec text. A change node SHALL come from each active, archived, and rejected
change folder and contain a stable folder key, numeric id, slug, title,
location-derived state, nullable created, approved, landed, rejection, and
planner metadata, task count, attempts, and a compact observed metric summary.

The summary SHALL carry separate execution and planning cost plus `reported of
total` coverage, recorded tokens grouped by harness and model with cached
input retained, covered task-duration values, and a first-attempt task pass
numerator and denominator. No valid planning start SHALL mean null planning
cost rather than zero. An edge SHALL be emitted once as `depends_on` from a
change to a present change, `reads` from a change to a capability named in
`features.reads`, or `writes` from a change to each capability delta folder.

`WebChange` SHALL resolve one unambiguous active, archived, or rejected change
by numeric id or stable folder key. It SHALL contain location, title, state,
nullable planner, nullable brief body, proposal goal, and an `asOf` timestamp.
Each task SHALL contain its title, declared scope, currently resolved scope
files, acceptance lines, verify command, current state, attempts, nullable dead
or regressed reason, nullable running start and elapsed seconds, observed
duration and cost with coverage, typed recertifications with `actor: human`,
and verbatim result text when present. Missing or malformed optional history
SHALL become null or empty fields without hiding valid evidence.

#### Scenario: Graph contains every location
- **WHEN** capabilities plus active, archived, and rejected changes exist
- **THEN** graph nodes and their dependency, read, and delta-folder write edges are complete and deterministic

#### Scenario: Per-change chart observations
- **WHEN** task and planning streams contain partial recorded usage
- **THEN** the change node exposes only observed grouped values and exact coverage denominators while missing planning history remains null

#### Scenario: Detailed recertified task
- **WHEN** a task has declared and resolved scope, execution events, a result, and a typed recertification
- **THEN** change detail exposes all recorded fields and labels the recertification actor as human without inference

#### Scenario: Ambiguous or absent change
- **WHEN** a selector matches several preserved folders or no folder
- **THEN** derivation reports ambiguity or absence rather than choosing by filesystem enumeration order

### Requirement: Server-sent invalidation
The server SHALL own exactly one chokidar watcher covering the configured
OpenSpec root and discovered `.run` directories. It SHALL accumulate file
notifications for `serve.eventDebounceMs` and send every connected events
client one SSE event named `changed`, whose JSON data contains the sorted
unique numeric ids of affected change folders. A notification outside one
change, including a living capability change, SHALL use an empty id list.

The event SHALL contain no report, graph, change, file content, or other state.
The browser SHALL treat it only as an invalidation and refetch through the data
module. Server shutdown SHALL close the chokidar watcher, pending debounce,
open SSE responses, and HTTP listener; a failed startup SHALL leave none of
those resources active.

#### Scenario: Debounced change notifications
- **WHEN** several paths in one change are modified inside one debounce interval
- **THEN** every connected client receives one changed event naming that change once

#### Scenario: Capability invalidation
- **WHEN** a living capability spec changes
- **THEN** clients receive one changed event with no affected change id and can refetch shared documents

#### Scenario: Clean shutdown
- **WHEN** the server closes with connected events clients and a pending debounce
- **THEN** the listener, watcher, timer, and response streams all terminate

### Requirement: Static UI boundary
Production assets SHALL be served only from the package-root directory returned
by `resolveUiDir()`. Resolution SHALL decode paths safely, require the resolved
regular file to remain within that directory, reject traversal and directory
listing, and serve established content types. `/` and `/index.html` SHALL
return the hash-routed application shell. The index SHALL revalidate while
fingerprinted assets MAY use immutable caching.

The HTML response SHALL use a self-only content security policy compatible
with the generated build. The application SHALL bundle its fonts, with their
licence texts, as its own files, SHALL use same-origin APIs, and SHALL make no
external request.

#### Scenario: Packaged index
- **WHEN** a consumer requests `/` from an installed package
- **THEN** the server returns the staged index and its same-origin fingerprinted assets with correct types

#### Scenario: Static path escape
- **WHEN** an encoded or literal path would leave `ui/dist`
- **THEN** static serving rejects it without disclosing a file or directory listing

#### Scenario: Bundled fonts
- **WHEN** the font faces in `packages/design/theme/fonts.css` are read
- **THEN** they are Host Grotesk 500 and 600, IBM Plex Sans 400 and 600, and IBM Plex Mono 400, and each source is a relative path to a woff2 file that exists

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

### Requirement: Frontend dependency and size boundaries
The browser application SHALL be a private strict-TypeScript pnpm workspace at
`packages/ui`, built on the Node 24 LTS project toolchain with React, React DOM,
and Vite as build-time dependencies.
It SHALL use Vite's TypeScript and JSX pipeline directly, a local hash router,
application-owned SVG scales and paths, and no React plugin, chart library,
d3 package, router, state library, test framework, or runtime server package.

The production output staged below `ui/dist` SHALL total no more than
1,000,000 bytes across regular files. Every non-grandfathered source file below
`packages/ui` SHALL contain at most 250 lines. Root verification SHALL
typecheck, test, lint, and production-build the CLI and UI before enforcing the
staged asset, import, and line budgets.

The UI SHALL remain usable at narrow widths, use no external asset, respect
`prefers-color-scheme`, and expose chart and graph meaning through headings,
labels, controls, and text in addition to color.

#### Scenario: Lean workspace graph
- **WHEN** workspace manifests and the production bundle are inspected
- **THEN** only the decided React and Vite build stack is present and no frontend package is a CLI runtime dependency

#### Scenario: Asset or source budget regression
- **WHEN** staged files exceed one million bytes or a new UI source exceeds 250 lines
- **THEN** `pnpm verify` fails with the offending measurement

#### Scenario: Narrow dark-mode rendering
- **WHEN** the page is viewed at a narrow width with a dark color preference
- **THEN** navigation, controls, tables, and horizontally scrollable SVG views remain readable and usable

### Requirement: Code ownership
<!-- source: src/core/web/**, packages/ui/**, packages/design/**, tests/serve*.test.ts, tests/web*.test.ts, tests/ui*.test.ts, tests/design*.test.tsx, tests/fixtures/web/** -->
The Web Inspection capability SHALL own read-only web document composition,
HTTP routing and static delivery, SSE invalidation, the browser application,
the design system it shares with the landing page, and their focused fixtures and tests. CLI command registration, public
configuration, root workspace packaging, and release smoke coverage SHALL
remain owned by CLI Foundation. Existing report, inbox, show, parser, scope,
state, and planning modules SHALL remain authoritative for their established
contracts and SHALL not depend on Web Inspection.

#### Scenario: Codebase ownership boundaries
- **WHEN** ownership is resolved for dashboard core or browser files
- **THEN** `src/core/web/**`, `packages/ui/**`, `packages/design/**`, focused web tests, and web fixtures map to web-inspection while existing core capabilities retain their dependency direction

### Requirement: Unreported web cost
A change node's execution cost and planning cost, and a task's observed cost,
SHALL be null when no counted attempt or session reported a cost, even if
attempts or sessions exist or reported tokens. Planning cost coverage SHALL
count only sessions that reported a cost, out of all sessions. A partially
reported cost SHALL remain the sum of reported values.

#### Scenario: Sessions without cost
- **WHEN** a change has planning sessions and none reported a cost
- **THEN** its planning cost is null and its coverage is `{ reported: 0, total: N }`

#### Scenario: Sessions with tokens but no cost
- **WHEN** a change's planning sessions reported tokens and none reported a cost
- **THEN** its planning cost is null, its coverage is `{ reported: 0, total: N }`, and the dashboard shows `not reported`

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

### Requirement: Change task progress
Each `WebGraph` change node SHALL carry `doneCount`, the number of its tasks
with a done marker, next to `taskCount`. The count SHALL come from the same
marker derivation as `osq status`.

#### Scenario: Partly done change
- **WHEN** an active change has three tasks and one done marker
- **THEN** its node has `taskCount` 3 and `doneCount` 1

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

### Requirement: Static dashboard export
`exportDashboard` SHALL write the built UI into an empty or missing target
directory, together with a `data.js` that assigns `window.__OSQ_DATA__` and an
`index.html` that loads `data.js` before the application bundle. The inlined
documents SHALL be the report, graph, and inbox, plus every active, archived,
and rejected change document, keyed by its folder key and by its id prefix.
Every string in them SHALL have the absolute project root replaced by `.` and
then the home directory replaced by `~`. The built UI SHALL reference its
assets through relative paths. A non-empty target SHALL be refused without
writing.

#### Scenario: Offline snapshot
- **WHEN** a fixture project is exported
- **THEN** the target holds `index.html`, `data.js`, and the assets, and `data.js` covers every route's documents

#### Scenario: Scrubbed paths
- **WHEN** captured output contains the project root and home directory
- **THEN** no written file contains either absolute path

#### Scenario: Occupied target
- **WHEN** the target directory contains a file
- **THEN** the export fails naming the directory and writes nothing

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

### Requirement: Invalidation across worktrees
`osq serve` SHALL resolve the change trees through `changeTrees`, and the
tree record path through `treeRecordPath`, when it starts, and pass both to
the invalidation hub through `createTreeHub` in
`src/core/web/web-tree-hub.ts`. The hub SHALL watch the configured OpenSpec
root of the first tree, the change folder of each worktree tree, and, when
`recordPath` is given, the tree record. A notification inside a worktree
tree's change folder SHALL invalidate that change's numeric id. A
notification on the tree record SHALL be a global invalidation. Without
resolved trees, the hub SHALL watch the project root's OpenSpec root as
before.

After each batch it sends, and every `inbox.pollSeconds`, the server SHALL
resolve the trees again. When their `treeWatchPaths` differ from the watched
paths, it SHALL open a hub over the new trees and the same record path, close
the old hub, and send connected clients one changed event with an empty id
list. Clients SHALL stay connected across the swap. Resolutions SHALL run
one at a time, and a failed resolution SHALL keep the current hub. Server
shutdown SHALL cancel the poll timer along with the rest. `startWebServer`
SHALL take a `trees` seam, defaulting to `changeTrees`, and an `every` seam,
defaulting to `setInterval`, beside `watch` and `schedule`.

#### Scenario: Edit in a worktree folder
- **WHEN** a file inside a worktree tree's change folder `001-a` changes
- **THEN** connected clients receive one changed event with ids `[1]`

#### Scenario: Server wiring
- **WHEN** `startWebServer` starts with `vcs.enabled` and one osq worktree
- **THEN** the hub's watcher is given the OpenSpec root and that worktree's change folder

#### Scenario: Tree record in the server's watch
- **WHEN** `startWebServer` starts with `vcs.enabled` on a temporary repository's checkout
- **THEN** the hub's watcher is given `<checkout>/.git/osq-trees.jsonl` among its paths

#### Scenario: Tree record change
- **WHEN** the tree record changes while the trees stay the same
- **THEN** connected clients receive one changed event with ids `[]` and the watcher is not replaced

#### Scenario: New worktree while serving
- **WHEN** the `trees` seam returns a second worktree tree after the first batch
- **THEN** a second watcher opens over the new paths, the first watcher closes, and connected clients receive a changed event with ids `[]` after the batch's own event

#### Scenario: Poll finds a new worktree
- **WHEN** the `trees` seam returns a second worktree tree and the manual poll timer fires with no watcher event
- **THEN** a second watcher opens over the new paths and connected clients receive one changed event with ids `[]`

#### Scenario: Server closes the poll
- **WHEN** the server closes
- **THEN** the poll timer is cancelled and the current watcher is closed

### Requirement: System graph document
`getSystemGraph(projectRoot, config)` SHALL derive a `SystemGraph` document,
`{ version: 1, nodes, edges }`, from the current project tree on every call.
It SHALL persist nothing, keep nothing between calls, and carry no layout or
position. Nodes SHALL be sorted by `id`. Each edge SHALL have a `key`,
`<kind>:<from>-><to>`, SHALL appear once, and edges SHALL be sorted by `key`.
Building the document twice from the same tree SHALL give identical
`serializeWebJson` output.

Every node has `id` and `kind`. The kinds, their ids, and their other fields:

- `group`, `group:<name>`: `name`.
- `capability`, `capability:<name>`: `name`; `group`, the living sidecar's
  group or null; `purpose`, the living spec's Purpose text; `traceability`,
  whether the capability is opted in; and `gaps`.
- `requirement`, `requirement:<capability>/<name>`: `capability`, `name`, and
  `text`, the requirement's text before its first scenario, trimmed.
- `scenario`, `scenario:<capability>/<requirement>/<name>`: `capability`,
  `requirement`, `name`, `when`, the WHEN lines, `outcomes`, each THEN or AND
  text with its table rows as "Scenario outcomes" parses them, and `gap`.
- `adr`, `adr:<number>`: `number`, `title`, `status`, `appliesTo`, `rule`, and
  `path`, as `readDecisions` reads them.
- `change`, `change:<folderKey>`: `folderKey`, `number`, `title`, `state`, and
  `landed`, as the `WebGraph` change node holds them.
- `test`, `test:<file>`: `file`.
- `function`, `function:<file>#<name>`: `file`, `line`, `name`, `scenarios`,
  its `@scenario` tags written `<capability>: <name>`, `adrs`, its `@adr`
  numbers, `survivors`, and `gap`.
- `file`, `file:<path>`: `path` and `gap`.

Paths are project-relative with forward slashes. When a node would take an id
another node already has, it SHALL take the id followed by `~2`, then `~3`,
in the order its source lists them.

#### Scenario: Capability, requirement, and scenario from the living spec
- **WHEN** the graph is built for a project whose `pricing` spec has the requirement "Volume pricing" with the scenario "Volume discount tiers"
- **THEN** it holds `capability:pricing`, `requirement:pricing/Volume pricing`, and `scenario:pricing/Volume pricing/Volume discount tiers`, and the scenario's outcomes hold "the unit price follows this table" with its rows

#### Scenario: Stable output
- **WHEN** the graph is built twice from the same project
- **THEN** both serialize to the same string, and no node or edge holds a position

#### Scenario: Colliding ids
- **WHEN** one requirement holds two scenarios with the same name
- **THEN** the first takes the plain id and the second the id followed by `~2`

### Requirement: System graph links
The graph SHALL hold these edges, each from its reader and no other source:

- `contains`: from a group to each capability whose living sidecar names it,
  from a capability to each requirement of its living spec, and from a
  requirement to each of its scenarios. A group node SHALL exist only for a
  group some sidecar names.
- `applies_to`: from an accepted ADR to each capability with a living spec
  that its `governs` list holds, so a `group:<name>` entry gives an edge to
  each member of the group. An ADR whose `appliesTo` is `all` SHALL have no
  `applies_to` edge; its node's `appliesTo` says `all`, and a group ADR's node
  keeps its `appliesTo` as written.
- `reads` and `writes`: from a change to a capability, exactly the `reads` and
  `writes` edges of the `WebGraph` document for the same tree. Every change
  node of that document SHALL be a node here.
- `imports`: from capability A to capability B, A and B different, when a file
  A's Code ownership covers imports a file B's covers, by the import graph
  built with the OpenSpec root skipped. A file covered by several
  capabilities counts for each. The edge SHALL carry `pairs`, every
  `{ from, to }` file pair that makes it, sorted, and `code` and `test`, the
  number of those pairs whose importing file is not, or is, a test path by
  "Test paths".

#### Scenario: Group and ADR edges
- **WHEN** `pricing`'s sidecar names the group `sales`, an accepted ADR 001 applies to `pricing`, and an accepted ADR 002 applies to `all`
- **THEN** the graph holds `contains:group:sales->capability:pricing` and `applies_to:adr:001->capability:pricing`, and `adr:002` has `appliesTo: "all"` and no `applies_to` edge

#### Scenario: Change edges
- **WHEN** a change writes a `pricing` delta and reads `billing`
- **THEN** the graph holds its change node with a `writes` edge to `capability:pricing` and a `reads` edge to `capability:billing`

#### Scenario: Import between capabilities
- **WHEN** `src/billing/invoice.ts`, owned by `billing`, imports `src/pricing/quote.ts`, owned by `pricing`, and `tests/billing-invoice.test.ts`, also owned by `billing`, imports it too
- **THEN** the graph holds one `imports` edge from `capability:billing` to `capability:pricing` with `code` 1, `test` 1, and both pairs

#### Scenario: No import, no edge
- **WHEN** no file `pricing` owns imports a file `billing` owns
- **THEN** the graph holds no `imports` edge from `capability:pricing` to `capability:billing`

#### Scenario: Group ADR edges
- **WHEN** living `pricing` and `invoices` have sidecar group `sales` and an accepted ADR 005 applies to `[group:sales]`
- **THEN** the graph holds `applies_to:adr:005->capability:invoices` and `applies_to:adr:005->capability:pricing`, and `adr:005` has `appliesTo: ["group:sales"]`

### Requirement: System graph traceability
A capability SHALL have `traceability: true` when `traceability.capabilities`
opts it in, as `osq report` decides. Only opted-in capabilities SHALL bring
test and function nodes and these edges:

- a `function` node for each exported function the scenario index holds in a
  file the capability owns that is neither a test path nor a scenario test
  file, with an `owns` edge from the capability to it;
- a `function` node for each exported function with a `@scenario` tag naming a
  scenario in the capability's living spec, with a `serves` edge from the
  function to that scenario;
- a `test` node for each scenario test file with a `scenario(...)` call naming
  a scenario in the capability's living spec, with a `proves` edge from the
  test to that scenario;
- a `covers` edge from a test node to a function node when the scenario index
  says the test covers the function;
- a `follows` edge from a function node to an ADR node for each `@adr` tag
  whose number is that ADR's by `sameAdrNumber`. A tag naming no ADR SHALL add
  no edge; the function's `adrs` still lists it.

A function node's `survivors` SHALL be the surviving mutants that the report's
mutation scores list for its file and function, read from active and archived
changes, each once; it is empty when there are none.

#### Scenario: Pricing sample
- **WHEN** the graph is built for the pricing sample with `pricing` opted in
- **THEN** it holds `test:tests/pricing-quote.test.ts` proving the pricing scenarios and covering `function:src/pricing/quote.ts#quote`, which serves them, follows `adr:001`, and has an `owns` edge from `capability:pricing`

#### Scenario: Surviving mutant on a function
- **WHEN** an archived change's task stream holds a measured `mutation_ran` event for `src/pricing/quote.ts#quote` with one survivor
- **THEN** the `quote` function node's `survivors` holds that survivor

#### Scenario: Unknown ADR tag
- **WHEN** a function carries `@adr 009` and no ADR 009 exists
- **THEN** its `adrs` lists `009` and it has no `follows` edge

#### Scenario: Capability not opted in
- **WHEN** `pricing` is not opted in
- **THEN** its node has `traceability: false` and `gaps: null`, and the graph holds no test or function node from it

#### Scenario: Two thousand scenarios
- **WHEN** the graph is built for a synthetic opted-in project with 2,000 scenarios, each proved by a test
- **THEN** it holds 2,000 scenario nodes and 2,000 `proves` edges, no scenario is a gap, and building it twice gives the same output

### Requirement: System graph gaps
The graph SHALL mark gaps on nodes, and `gap` SHALL be null on every scenario
and function node that is not one:

- A scenario of an opted-in capability that no scenario test file names SHALL
  have `gap: "untested"`.
- A function an opted-in capability owns, by "System graph traceability",
  with no `@scenario` tag SHALL have `gap: "unclaimed"`.
- Every file of the import graph, built with the OpenSpec root skipped, that
  no capability's Code ownership covers SHALL be a `file` node with
  `gap: "unowned"` and no edges. No other file SHALL be a `file` node.

An opted-in capability's `gaps` SHALL be `{ untested, unclaimed }`, the
number of its scenarios and functions with those gaps. They SHALL equal the
counts `osq report` gives the same capability under `traceability`. A
capability not opted in SHALL have `gaps: null`.

#### Scenario: Untested and unclaimed
- **WHEN** opted-in `pricing` has a scenario no test names and an exported function with no `@scenario` tag in a file it owns
- **THEN** the scenario has `gap: "untested"`, the function `gap: "unclaimed"`, and `capability:pricing` has `gaps` counting one of each

#### Scenario: Same counts as the report
- **WHEN** the report and the graph are built for the same opted-in project
- **THEN** each capability's `gaps` equals its untested-scenario and unclaimed-function counts in the report

#### Scenario: Unowned file
- **WHEN** `scripts/seed.ts` is covered by no capability's Code ownership
- **THEN** the graph holds `file:scripts/seed.ts` with `gap: "unowned"`, and no owned file is a `file` node

### Requirement: Loopback HTTP transport
One Node `http` server SHALL expose `GET /api/report`, `GET /api/graph`,
`GET /api/system`, `GET /api/changes/<id>`, `GET /api/inbox`,
`GET /api/events`, and production static assets. When `startWebServer` is
given a `runAction`, it SHALL also expose `GET /api/actions/<id>` and
`POST /api/actions/<id>`, which "Loopback write actions" defines. Every
ordinary API request SHALL recompute its document from files and retain no
cache after the response.

The report response SHALL be the exact `MetricsReport` from
`getMetricsReport`, without a wrapper or web-only field. The inbox response
SHALL read the existing last-look cursor and equal a contemporaneous first
`osq --json` projection for the same filesystem and clock, but the HTTP request
SHALL not advance the cursor. Graph and change responses SHALL use the stable
web documents. The system response SHALL be the `SystemGraph` from
`getSystemGraph`, without a wrapper. JSON APIs SHALL use UTF-8, deterministic
serialization, and `Cache-Control: no-store`; failures SHALL return JSON 4xx
or 5xx responses without terminating the server.

GET and HEAD SHALL be supported on every path. HEAD SHALL return its GET
status and headers without a body. POST SHALL be supported only on
`/api/actions/<id>` and only when the server has a `runAction`. Every other
method on that path SHALL return 405 with `Allow: GET, HEAD, POST`. Every
method other than GET and HEAD on every other path, and on every path when
the server has no `runAction`, SHALL return 405 with `Allow: GET, HEAD`,
before route lookup, and no state change. An unknown API GET SHALL return
404; without a `runAction`, `/api/actions/<id>` is unknown. No response SHALL
enable cross-origin resource sharing.

Change selectors SHALL be decoded once and reject path separators, traversal,
or malformed percent encoding. An absent selector SHALL return 404 and an
ambiguous numeric selector 409.

#### Scenario: Report and inbox parity
- **WHEN** API and existing core or CLI projections observe the same fixture and clock
- **THEN** their report and inbox objects are deeply equal while the API leaves last-look state unchanged

#### Scenario: Mutation method is refused
- **WHEN** a client sends POST, PUT, PATCH, or DELETE to any path other than `/api/actions/<id>`, or to any path on a server without a `runAction`
- **THEN** the server returns 405 with `Allow: GET, HEAD` and changes no file

#### Scenario: Malformed change selector
- **WHEN** a change URL decodes to a separator, traversal, or invalid encoding
- **THEN** the server returns a JSON 400 response without reading outside canonical change roots

#### Scenario: System document
- **WHEN** a client requests `GET /api/system` on a fixture project
- **THEN** the body is `serializeWebJson` of `getSystemGraph` for that project, with `Cache-Control: no-store`

#### Scenario: Other method on the actions path
- **WHEN** a client sends PUT to `/api/actions/001` on a server with a `runAction`
- **THEN** the server returns 405 with `Allow: GET, HEAD, POST` and calls no action

### Requirement: Loopback write actions
`startWebServer` SHALL take an optional `runAction`, a `WebActionRunner`
from `src/core/web/web-actions.ts`, and SHALL never import from `src/cli/`.
Each server SHALL create one token of 32 random bytes from `node:crypto`,
hex-encoded, when it starts. A request's host is allowed when its `Host`
header is `127.0.0.1:<port>` or `localhost:<port>`, with `<port>` the bound
port, or exactly equals an entry of the server config's `serve.allowedHosts`;
an origin is allowed when it is `http://` or `https://` followed by an
allowed host. The server SHALL still bind only `127.0.0.1`; no setting binds
another address.

`GET /api/actions/<id>` SHALL return 403 with
`{"error":"request refused"}` when the host is not allowed or an `Origin`
header is present and not allowed. Otherwise it SHALL return the
`WebActions` document from `getWebActions` for that change with a `token`
field holding the server's token.

`getWebActions(projectRoot, selector, config)` SHALL resolve the change with
`resolveChangeFolder` and read `readDispatchItems`. For each command of the
items whose folder is that change's folder key, in item order: `osq approve
<id>`, `osq land <id>`, `osq reject <id> --reason <text>`, and
`osq retry <id> <target>` SHALL each be one action with its verb, the
command, and the retry target or null; `osq show <id>` SHALL be left out; any
other command SHALL be listed in `manual`. When there is no such item and the
change's `readNextStep` state is `unplanned`, `manual` SHALL hold that next
step's command. Repeated commands SHALL appear once. When
`canStartPlanner(next, location, config)` is true for the change's next step
and location, the actions SHALL end with one `plan` action whose command is
`osq plan <id> --run` and whose target is null.

`POST /api/actions/<id>` SHALL be refused with 403 and
`{"error":"write request refused"}`, before its body is read and before any
state changes, unless the host is allowed, the `Origin` header is present and
allowed, the `Content-Type` media type is `application/json`, and the
`X-Osq-Token` header equals the server's token under a constant-time compare.
A selector that fails decoding SHALL then return 400. While another action
runs on the same server, the request SHALL return 409 with
`{"error":"another action is running"}` and SHALL not be queued. The body
SHALL be a JSON object with `verb` one of `approve`, `land`, `reject`,
`retry`, or `plan`, a non-empty string `reason` for `reject`, and a non-empty
string `target` for `retry`; an `approve` body MAY carry `opened`, a list of
strings, and a `plan` body MAY carry `notes`, a non-empty string. Any other
body SHALL return 400 with an error naming what is wrong, and no action runs;
an unknown verb's error SHALL be `verb must be approve, land, reject, retry,
or plan`. A valid request SHALL call `runAction` once with the verb, the
decoded selector as `change`, the reason or target, for `approve` the
`opened` list only when the body carries one, and for `plan` the `notes` only
when the body carries them, and SHALL return 200 with the
`WebActionResult` it resolves to, whatever its exit code. When `runAction`
rejects, the server SHALL return 500.
The running action SHALL end, by result or failure, before the next one can
start. A `plan` action ends once the planner process has started, so it holds
the one-action slot only that long.

#### Scenario: Actions for an approval
- **WHEN** a client with an allowed host requests `GET /api/actions/001` for a change ready for approval
- **THEN** the body holds the token, the action `approve` with command `osq approve 001`, and an empty `manual`

#### Scenario: Unplanned change shows plan
- **WHEN** a client requests the actions of an unapproved change that has a brief and the planning sentinel verify
- **THEN** there is no action and `manual` is `osq plan <id>`

#### Scenario: Foreign host
- **WHEN** a request to `/api/actions/001` carries `Host: evil.example:<port>`
- **THEN** the server returns 403, sends no token, and calls no action

#### Scenario: Write without proof
- **WHEN** a POST to `/api/actions/001` lacks the token, carries a wrong token, lacks `Origin`, carries another site's `Origin`, or is not `application/json`
- **THEN** the server returns 403, does not call `runAction`, and changes no file

#### Scenario: Valid write
- **WHEN** osq's page posts `{"verb":"retry","target":"2"}` to `/api/actions/001` with the token, an allowed host and origin
- **THEN** `runAction` receives `retry` for change `001` with target `2`, and the response is 200 with its result

#### Scenario: One write at a time
- **WHEN** a second valid POST arrives while the first action has not finished
- **THEN** the second returns 409 without calling `runAction`, and a POST after the first finishes runs

#### Scenario: Bad body
- **WHEN** a valid POST carries invalid JSON, an unknown verb, `reject` without a reason, or `retry` without a target
- **THEN** the server returns 400 and does not call `runAction`

#### Scenario: Approve with opened notices
- **WHEN** osq's page posts `{"verb":"approve","opened":["rules_path"]}` to `/api/actions/001` with the token, an allowed host and origin
- **THEN** `runAction` receives `approve` for change `001` with `opened` `["rules_path"]`, while `{"verb":"approve","opened":"rules_path"}` returns 400 without calling it

#### Scenario: Configured host behind a proxy
- **WHEN** `serve.allowedHosts` is `['box.tail1234.ts.net']` and a POST to `/api/actions/001` carries `Host: box.tail1234.ts.net`, `Origin: https://box.tail1234.ts.net`, the token, and `application/json`
- **THEN** `runAction` is called once and the response is 200

#### Scenario: Hosts judged against the list
- **WHEN** a `GET /api/actions/001` carries each `Host` below, with no `Origin`, on a server bound to port 4180
- **THEN** the status is the one in the table:

| `serve.allowedHosts` | `Host` | Status |
|---|---|---|
| `[]` | `127.0.0.1:4180` | 200 |
| `[]` | `box.tail1234.ts.net` | 403 |
| `['box.tail1234.ts.net']` | `box.tail1234.ts.net` | 200 |
| `['box.tail1234.ts.net']` | `box.tail1234.ts.net:4180` | 403 |
| `['box.tail1234.ts.net:8443']` | `box.tail1234.ts.net:8443` | 200 |
| `['box.tail1234.ts.net']` | `evil.example` | 403 |

#### Scenario: Plan action offered
- **WHEN** with `vcs.enabled` on, a client requests the actions of an unapproved change 001 that has a brief and the planning sentinel verify
- **THEN** the actions are exactly one `plan` action with command `osq plan 001 --run` and target null, and `manual` is `osq plan 001`

#### Scenario: Plan action bodies
- **WHEN** a valid POST to `/api/actions/001` carries each body below
- **THEN** the result is the one below:

| Body | Result |
|---|---|
| `{"verb":"plan"}` | `runAction` receives `plan` for change `001` with no `notes` |
| `{"verb":"plan","notes":"use the cache"}` | `runAction` receives `plan` for change `001` with `notes` `use the cache` |
| `{"verb":"plan","notes":""}` | 400, `runAction` not called |
| `{"verb":"plan","notes":3}` | 400, `runAction` not called |
| `{"verb":"merge"}` | 400 with error `verb must be approve, land, reject, retry, or plan` |

#### Scenario: Server runs the plan command
- **WHEN** the server's action runner, `osq serve`'s default table or the server worker's `createServerCommands`, runs a `plan` request for change `001` with notes `use the cache`
- **THEN** it calls `planCommand` with `001`, `run` true and notes `use the cache`, with the request's inputs

### Requirement: Approve review document
`WebChange` SHALL carry `review`, a `WebReview` for an active change without
`.run/approved` and null for every other change. `getWebChange` SHALL always
set it; the type declares it optional so documents built before it stay
valid, and a missing `review` SHALL mean the same as null.

A `WebReview` SHALL hold the proposal's `goal`, `nonGoals`, `surface`,
`decisions`, `humanSteps` (the whole `## Human steps` section) and `contract`
as trimmed text with HTML comments removed, empty when absent; `deltas`; the
change's approval `digest` with its `flags`; and `digestText`, the digest body
`formatApprovalDigest` renders.

`deltas` SHALL hold one entry per capability folder under the change's
`specs/` with a `spec.md`, sorted by name, each listing its requirements in
the order added, modified, removed, renamed, and within each in delta order.
Each requirement SHALL carry its `operation`, its `name` (the new name for a
rename), `from` (the old name for a rename, else null), `proposed` (the
delta's verbatim block for added and modified, else null), and `living` (the
verbatim block `osq spec <capability> <requirement>` prints for the living
requirement it modifies, removes or renames, null for added or when no living
requirement matches). No field SHALL be estimated or diffed.

#### Scenario: Modified requirement carries its living text
- **WHEN** an unapproved change's delta modifies a living requirement
- **THEN** its review entry holds the proposed block and the living block `osq spec` prints

#### Scenario: Added, removed and renamed requirements
- **WHEN** the delta adds one requirement, removes one living requirement and renames another
- **THEN** the added entry has a null `living`, the removed entry has a null `proposed` and the living block, and the renamed entry has `from`, the new `name` and the old living block

#### Scenario: Proposal sections without template comments
- **WHEN** the proposal's Surface section holds the template's HTML comment and one line
- **THEN** `review.surface` is that line alone

#### Scenario: Approved change has no review
- **WHEN** the change has `.run/approved`, or is archived or rejected
- **THEN** `review` is null

### Requirement: Land view document
`WebChange` SHALL carry `land`, the `LandView` that `readLandView` returns
for an archived change and null for every other change. `getWebChange` SHALL
always set it from the details it already builds; the type declares it
optional so documents built before it stay valid, and a missing `land` SHALL
mean the same as null.

#### Scenario: Archived change document
- **WHEN** `GET /api/changes/<id>` serves an archived change
- **THEN** its `land` equals `readLandView` for the same change

#### Scenario: Active change document
- **WHEN** the change is active or rejected
- **THEN** `land` is null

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

### Requirement: Approve notices document
A `WebReview` SHALL carry `notices`, the `ApprovalNotices` that
`buildApprovalNotices` derives for the change and its review digest.
`getWebChange` SHALL always set it on a review; the type declares it optional
so documents built before it stay valid.

#### Scenario: Review with notices
- **WHEN** an unapproved change's delta removes a requirement
- **THEN** `review.notices` equals `buildApprovalNotices` for the folder and holds the `removed_requirement` notice

### Requirement: Project paths on a server
`startWebServer` SHALL take an optional `site`, a `WebServerSite` from
`src/core/web/web-site.ts` holding the server's `name` and `project`. Without
a `site` the server SHALL behave exactly as "Loopback HTTP transport" and
"Loopback write actions" say, and SHALL answer no `/p/` path and no
`/api/server`.

With a `site`, every path the server answers SHALL sit under
`/p/<project>/`: a request for `/p/<project>/<rest>` SHALL be handled exactly
as a server without a `site` handles `/<rest>`, the actions guard, the token
and the method rules included, and `/p/<project>/` SHALL serve the
dashboard's `index.html`. `GET` and `HEAD` of `/` and of `/p/<project>` SHALL
return 302 with `Location: /p/<project>/`. Any other path SHALL return 404
with `{"error":"not found"}`. The handle's `url` SHALL be
`http://127.0.0.1:<port>/p/<project>/`.

`GET /p/<project>/api/server` SHALL return the `WebServerStatus` from
`readServerStatus(projectRoot, site, home)`: the site's `name` and `project`,
`path` `/p/<project>/`, and the project's `service` and `watcher` records and
`log` path as `readWatchState` reads them at the time of the request, with
`Cache-Control: no-store`.

#### Scenario: Paths with a site
- **WHEN** a server started with site `{ name: 'box', project: 'osq' }` receives each GET below
- **THEN** it answers as the table says:

| Path | Status | Body or header |
|---|---|---|
| `/` | 302 | `Location: /p/osq/` |
| `/p/osq` | 302 | `Location: /p/osq/` |
| `/p/osq/` | 200 | the dashboard's `index.html` |
| `/p/osq/api/report` | 200 | the report document |
| `/p/osq/api/server` | 200 | the status document |
| `/api/report` | 404 | `{"error":"not found"}` |
| `/p/other/api/report` | 404 | `{"error":"not found"}` |

#### Scenario: Write through the project path
- **WHEN** a server with a site and a `runAction` receives a valid POST to `/p/osq/api/actions/001` with the token, an allowed host and origin
- **THEN** `runAction` receives the request for change `001`, and the same POST to `/api/actions/001` returns 404 without calling it

#### Scenario: Status document
- **WHEN** the project's `service.json` and `watcher.json` name live pids and the watcher record's `waiting` is `osq build is stale`
- **THEN** `/p/osq/api/server` returns `name` `box`, `project` `osq`, `path` `/p/osq/`, the service's pid, and the watcher's mode, version, commit and `waiting`

#### Scenario: No site, no project paths
- **WHEN** a server started without a site receives `GET /api/server` and `GET /p/osq/api/report`
- **THEN** both return 404 and the server's `url` has no `/p/` path

### Requirement: Server header and service panel
The dashboard SHALL resolve its API base from the page's path: under
`/p/<project>/` the data module, the actions client and the event source
SHALL request paths under `/p/<project>/api/`; anywhere else they SHALL
request `/api/` paths exactly as before. Only under `/p/<project>/` SHALL the
dashboard request `api/server`, once when it starts and again on every
refresh and every `changed` event; a failed request SHALL leave the last
status shown.

With a status, the header SHALL show `<project> on <name>` next to the title,
and the home view SHALL open with a Service panel before its groups. The
panel SHALL say:

- `Watcher: running in the background` or `Watcher: running in a terminal`, by the watcher record's `mode`, with its `version`, `commit` and `startedAt`; or `Watcher: not running` when there is no watcher record;
- `Waiting: <reason>` as a warning when the watcher's `waiting` is not null;
- `Service log: <log>` when there is a service record.

Without a status, as under `osq serve` and in a static export, the header and
the home view SHALL render as before. The header and panel SHALL fit a
360-pixel-wide screen without horizontal scrolling.

#### Scenario: Header on a server
- **WHEN** the dashboard is opened at `/p/osq/` and `api/server` returns name `box` and project `osq`
- **THEN** the header shows `osq on box`

#### Scenario: Service panel states
- **WHEN** the home view renders with each status below
- **THEN** the Service panel shows the lines in the table:

| Watcher record | Service record | Lines |
|---|---|---|
| mode `background`, waiting null | present, log `/h/.osq/watch/x/watch.log` | `Watcher: running in the background`, `Service log: /h/.osq/watch/x/watch.log` |
| mode `terminal`, waiting null | none | `Watcher: running in a terminal` |
| mode `background`, waiting `osq build is stale` | present | `Watcher: running in the background`, `Waiting: osq build is stale`, `Service log: ...` |
| none | none | `Watcher: not running` |

#### Scenario: Loopback dashboard unchanged
- **WHEN** the dashboard is opened at `/` and has no status
- **THEN** it requests no `api/server`, its requests use `/api/` paths, and the header and home view render as before

### Requirement: Forwarded command endpoint
`startWebServer` SHALL take an optional `runCommand`, a
`ForwardedCommandRunner` from `src/core/web/web-remote.ts`, and SHALL serve
the paths below only when it has both a `site` and a `runCommand`. A server
without either SHALL answer `/api/commands` and every `/api/files/` path
exactly as it does today, so `osq serve` does not change. The paths sit under
`/p/<project>/` like every other path of a site.

The command paths SHALL have their own token, 32 random bytes from
`createActionToken`, created when the server starts. Host and origin are
judged as "Loopback write actions" judges them.

`GET api/commands` SHALL return 403 with `{"error":"request refused"}` when
the host is not allowed or an `Origin` header is present and not allowed, and
otherwise 200 with `{"token":"<token>"}`.

`POST api/commands` SHALL be refused with 403 and
`{"error":"write request refused"}`, before its body is read, unless the host
is allowed, the `Origin` header is present and allowed, the `Content-Type`
media type is `application/json`, and `X-Osq-Token` equals the command token
under a constant-time compare. The body SHALL be a JSON object with a string
`command`, an array `args` and an object `options`; any other body SHALL
return 400 with an error naming what is wrong, and no command runs. A valid
request SHALL call `runCommand` once with `{ command, args, options }` and an
`emit` function, answer 200 with `Content-Type: application/x-ndjson` and
`Cache-Control: no-store`, write each emitted `{ stream, text }` as one JSON
line when it is emitted, and end with one line `{ exitCode, error, next }`
holding what `runCommand` resolves. When `runCommand` rejects, the last line
SHALL be `{"exitCode":1,"error":"Error: <message>","next":null}`. Command
requests SHALL not wait for or take the write actions' slot; the runner
orders them.

#### Scenario: Forwarded command streams its output
- **WHEN** a valid `POST /p/osq/api/commands` with body `{"command":"status","args":[],"options":{}}` reaches a runner that emits stdout `a\n`, then stderr `b\n`, and resolves exit code 2, error `x` and next `osq y`
- **THEN** the runner receives that command, args and options, and the response is 200 with exactly the lines `{"stream":"stdout","text":"a\n"}`, `{"stream":"stderr","text":"b\n"}` and `{"exitCode":2,"error":"x","next":"osq y"}`

#### Scenario: Command without proof
- **WHEN** a `POST /p/osq/api/commands` lacks the token, carries a wrong token, lacks `Origin`, carries another site's `Origin`, or is not `application/json`
- **THEN** the server returns 403 with `{"error":"write request refused"}` and does not call the runner

#### Scenario: Bad command body
- **WHEN** a valid `POST /p/osq/api/commands` carries invalid JSON, no `command`, or `args` that is not an array
- **THEN** the server returns 400 and does not call the runner

#### Scenario: Command token
- **WHEN** a client with an allowed host requests `GET /p/osq/api/commands`, and another request carries `Host: evil.example`
- **THEN** the first gets 200 with a 64-character hex `token` that the actions document does not carry, and the second gets 403 with no token

#### Scenario: No runner, no command paths
- **WHEN** a server started with a site and no `runCommand` receives `GET /p/osq/api/commands`, and a server started without a site receives `GET /api/commands`
- **THEN** both return 404 with `{"error":"not found"}`

### Requirement: Change folder files on a server
With a `site` and a `runCommand`, `startWebServer` SHALL serve a change
folder's files under `/p/<project>/api/files/<id>`, through
`src/core/web/web-remote-files.ts`. The change SHALL be resolved with
`findChange` from the change locations module, and SHALL be an active change
in the project's own tree, the first tree `changeTrees` returns, with no
`.run/approved`. A file path is relative to the change folder and
`/`-separated, and its content is UTF-8 text.

`GET api/files/<id>` SHALL use the read guard of `GET api/commands` and
return 200 with `{ folder, files }`: the folder's name, and an object mapping
the path of every file in the folder, except those under `.run/`, to its
text, in sorted path order.

`PUT api/files/<id>` SHALL use the write guard and token of `POST
api/commands`, read a body `{ "files": { "<path>": "<text>" } }`, and replace
the folder's files: afterwards the folder SHALL hold exactly the uploaded
files plus its `.run/` folder unchanged, with no empty folder left behind. It
SHALL return 200 with `{ folder, files }`, `files` being the number of files
written. One upload SHALL run at a time. A refused upload SHALL change no
file and return the status and `{"error":"<error>"}` in the table:

| Case | Status | Error |
|---|---|---|
| A path that is empty, absolute, holds `\` or a NUL, has an empty, `.` or `..` segment, or whose first segment is `.run` | 400 | `path outside the change folder: <path>` |
| A body that is not a JSON object whose `files` maps strings to strings | 400 | `body must be {"files": {"<path>": "<text>"}}` |
| No active change matches `<id>` | 404 | `change <id> not found` |
| The change lives in another tree or has `.run/approved` | 409 | `change <folder> is approved; only an unapproved change's files move` |
| Another upload is running | 409 | `another upload is running` |

`GET api/files/<id>` SHALL answer the 404 and 409 rows the same way. The
selector SHALL be decoded with `decodeChangeSelector`, and an unsafe one SHALL
return 400 with `{"error":"unsafe change selector"}`.

#### Scenario: Download a change folder
- **WHEN** change `001-demo` holds `proposal.md`, `tasks/1.md` and `.run/manifest.json`, and a client requests `GET /p/osq/api/files/001`
- **THEN** the response is 200 with `folder` `001-demo` and `files` holding exactly `proposal.md` and `tasks/1.md` with their text

#### Scenario: Upload replaces the folder
- **WHEN** change `001-demo` holds `proposal.md`, `tasks/1.md` and `.run/manifest.json`, and a valid `PUT /p/osq/api/files/001` uploads `proposal.md` with new text and `tasks/2.md`
- **THEN** the response is 200 with `files` 2, and the folder holds the new `proposal.md`, `tasks/2.md` and the unchanged `.run/manifest.json`, and no `tasks/1.md`

#### Scenario: Upload refused outside the change folder
- **WHEN** a valid `PUT /p/osq/api/files/001` uploads `proposal.md` and one path below
- **THEN** the response is 400 with the error in the table, and no file in the project changes:

| Path | Error |
|---|---|
| `../x.md` | `path outside the change folder: ../x.md` |
| `/etc/x.md` | `path outside the change folder: /etc/x.md` |
| `.run/approved` | `path outside the change folder: .run/approved` |
| `tasks/../../x.md` | `path outside the change folder: tasks/../../x.md` |
| `tasks//1.md` | `path outside the change folder: tasks//1.md` |
| `a\b.md` | `path outside the change folder: a\b.md` |

#### Scenario: Approved change refused
- **WHEN** change `001-demo` has `.run/approved` and a valid `PUT /p/osq/api/files/001` arrives
- **THEN** the response is 409 with `{"error":"change 001-demo is approved; only an unapproved change's files move"}` and no file changes

#### Scenario: Upload without proof
- **WHEN** a `PUT /p/osq/api/files/001` lacks the token
- **THEN** the response is 403 with `{"error":"write request refused"}` and no file changes

### Requirement: Runs after in the change view
The web document's change SHALL carry `runsAfter`, what "Runs after in show"
gives for an active change, built with the server's project root, and leave
it out when that list is empty or the change is archived or rejected. The
change view's header SHALL then show a `Runs after` row whose value lists
each entry as `osq show` prints it, `<folder> (depends_on)`,
`<folder> (also writes <capabilities joined with ", ">)`, or
`<folder> (also writes <capabilities joined with ", ">; approved again since)`
for an entry with `reapproved`, joined with `, `.
With no `runsAfter`, the header SHALL show no such row. The row SHALL show
for an unapproved change on the approve view and for an approved, waiting
change alike.

#### Scenario: Change view names what it runs after
- **WHEN** the change view renders a change whose `runsAfter` is `[{ folder: '001-a', capabilities: ['orders'] }, { folder: '000-z', capabilities: null }]`
- **THEN** its header has a `Runs after` row reading `001-a (also writes orders), 000-z (depends_on)`

#### Scenario: No row without a wait
- **WHEN** the change view renders a change with no `runsAfter`
- **THEN** its header has no `Runs after` row

#### Scenario: Web document carries the wait
- **WHEN** the web document is built for a temporary repository where `001-a`, which writes `orders`, is approved into a worktree and the draft `002-b` also writes `orders`
- **THEN** `002-b`'s change has `runsAfter` `[{ folder: '001-a', capabilities: ['orders'] }]`, and `001-a`'s change has no `runsAfter` key

#### Scenario: Change view names a re-approved overlap
- **WHEN** the change view renders a change whose `runsAfter` is `[{ folder: '001-a', capabilities: ['orders'], reapproved: true }]`
- **THEN** its header has a `Runs after` row reading `001-a (also writes orders; approved again since)`

### Requirement: Docs document
`GET /api/docs` SHALL return the docs site `buildDocsSite(projectRoot,
config)` builds, as JSON, through the same read-only document table as
`/api/report`, `/api/graph`, `/api/system` and `/api/inbox`, and under
`/p/<project>/api/docs` on a server. `startWebServer` SHALL take an optional
`getDocs` like the other documents. The dashboard data layer SHALL load it for
the docs routes, `#/docs`, `#/docs/capabilities/<name>` and
`#/docs/adrs/<number>`, hold it as the snapshot's `docs`, and fetch it again
on a `changed` event while a docs route is open. A route name or number SHALL
be decoded like a change folder key, and an unusable one SHALL resolve to the
home route.

#### Scenario: Docs over HTTP
- **WHEN** the server runs over the docs fixture and `/api/docs` is requested
- **THEN** it answers 200 with the site whose `capabilities` are `invoices` and `pricing` and whose `adrs` are `001` to `004`

#### Scenario: Docs routes
- **WHEN** the hashes below are parsed
- **THEN** they resolve as below, and each route renders back to its hash:

| Hash | Route |
|---|---|
| `#/docs` | `docs` |
| `#/docs/capabilities/pricing` | `docs-capability` with name `pricing` |
| `#/docs/adrs/004` | `docs-adr` with number `004` |
| `#/docs/capabilities/a%2Fb` | home |

### Requirement: Change next step in the web document
`getWebChange` SHALL set `nextStep`, `planHandoff` and `autoSteer` on every
change document it builds, read by `readWebChangeNext(projectRoot,
folderPath, location, config)` in `src/core/web/web-data-next.ts`:

- `nextStep` SHALL be what `readNextStep(projectRoot, folderPath, config)`
  returns for the change's folder, the function `osq inbox` uses. It SHALL be
  null for a rejected change and when `readNextStep` throws.
- `planHandoff` SHALL be `{ text, promptReady }`, where `text` is
  `formatPlanPasteBlock(folderPath)` and `promptReady` is true exactly when
  the folder holds `plan-prompt.md`. It SHALL be null for a rejected change.
- `autoSteer` SHALL be `{ outcome, changed }` from the record
  `currentAutoSteer` returns for an active change's derived state, and null
  when it returns none or the change is archived or rejected.

The three fields SHALL be optional on `WebChange`, so documents built before
them stay valid, and a missing field reads as null. The browser chooses the
page from these fields and never reads a marker or derives a next step.

#### Scenario: Change documents carry the next step
- **WHEN** `getWebChange` builds the document for each change below in a project without version control
- **THEN** its fields are:

| Change | `nextStep` | `planHandoff` | `autoSteer` |
|---|---|---|---|
| active `001-demo` with `brief.md` and the planning sentinel verify | `{ state: 'unplanned', command: 'osq plan 001', detail: null }` | `text` is `formatPlanPasteBlock(<folder>)`, `promptReady` false | null |
| the same change after `plan-prompt.md` is written in its folder | `{ state: 'unplanned', command: 'osq plan 001', detail: null }` | `promptReady` true | null |
| approved `001-order-flow` whose task 2 is blocked and whose current automatic steering record says `ready` with `changed: ['tasks/2.md']` | `{ state: 'dead', command: 'osq approve 001', detail: 'revised plan ready' }` | `text` is `formatPlanPasteBlock(<folder>)` | `{ outcome: 'ready', changed: ['tasks/2.md'] }` |
| an archived change | `{ state: 'landed', command: null, detail: null }` | `text` is `formatPlanPasteBlock(<folder>)` | null |
| a rejected change | null | null | null |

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

### Requirement: Change documents carry the planner run
A change document SHALL carry `planRun`, a `WebPlanRun`
`{ outcome, startedAt, detail }`, or null. `readWebChangeNext` SHALL derive
it for an active change from `currentPlanRun(state)`: `outcome` and `detail`
as it returns them, and `startedAt` its `at` while the outcome is `running`,
else null. It SHALL be null when `currentPlanRun` returns null, for an
archived or rejected change, and when the state cannot be derived. On the
`WebChange` type the field SHALL be optional, so older documents still read.

#### Scenario: Running planner in the document
- **WHEN** the server builds the document of an unapproved change whose `.run/plan-run.md` holds a `running` record with `at` `2026-10-14T09:30:00.000Z` and the test's own pid
- **THEN** its `planRun` is `{ "outcome": "running", "startedAt": "2026-10-14T09:30:00.000Z", "detail": null }` and its `nextStep.state` is `planning`

#### Scenario: Finished planner in the document
- **WHEN** the record is a `lint_red` record with body `- tasks/1.md: verify is the planning sentinel` and its `hash` matches the folder
- **THEN** `planRun` is `{ "outcome": "lint_red", "startedAt": null, "detail": "- tasks/1.md: verify is the planning sentinel" }`

#### Scenario: No planner run
- **WHEN** the change folder has no `.run/plan-run.md` and no `.run/auto-steer.md`
- **THEN** `planRun` is null

### Requirement: Change page while planning
When the page's state is `planning`, the block SHALL show
`planningLine(change, now)` and `The plan comes back here when it lints clean.`,
and no hand-off and no plan button SHALL show. `ChangeView` SHALL pass
`now` as the time of its last render and render again every 30 seconds while
the state is `planning`, so the minutes move without a new document.

#### Scenario: Planning top block
- **WHEN** the change view renders a document whose `nextStep.state` is `planning` and whose `planRun.startedAt` is 750 seconds before `now`
- **THEN** it shows `Planning on server · 13 min` and `The plan comes back here when it lints clean.`, no `Copy hand-off` button, and no `Start planning`, `Plan it` or `Plan again` button

### Requirement: Dashboard writing decision
osq's decisions SHALL include ADR 020, `decisions/020-dashboard-writing.md`,
accepted for `web-inspection`, with the rule its scenario quotes, its checks
test as `checks`, and the state, data-fetching and router packages as
`denies`. `validateDecisions` SHALL report no error or warning, the decisions
index SHALL link it once, and AGENTS.md's rules block SHALL not change.

#### Scenario: Dashboard writing ADR is accepted
- **WHEN** osq's own decisions are read with `readDecisions` and `DEFAULT_CONFIG`
- **THEN** ADR 020 is listed and not ignored, with status `accepted`, `appliesTo` `["web-inspection"]`, the rule "The dashboard renders server documents; logic sits in pure model files, components only render, shared state uses React context, and no state library is added.", `checks` `["tests/dashboard-writing-adr.test.ts"]` and `denies` `["zustand", "redux", "@reduxjs/toolkit", "react-redux", "mobx", "mobx-react-lite", "jotai", "recoil", "valtio", "xstate", "@xstate/react", "@tanstack/react-query", "swr", "react-router", "react-router-dom"]`, `validateDecisions` reports no error and no warning, and `decisions/README.md` links `020-dashboard-writing.md` exactly once

#### Scenario: Rules block without ADR 020
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 020` and `checkProjectRules` reports nothing

### Requirement: Dashboard screen sources
A screen folder, any folder directly under `packages/ui/src`, SHALL hold files
only. No file in a screen folder SHALL contain
`EventSource`, `addEventListener`, `setInterval`, `setTimeout`,
`AbortSignal.timeout`, `fetch(`, `dangerouslySetInnerHTML` or `markdown`
unless the test's exception list names that file and token. The list SHALL
hold only `change/ChangeView.tsx` with `AbortSignal.timeout`, and an entry
whose file is missing or lacks its token SHALL fail the check.

#### Scenario: The dashboard keeps to ADR 020
- **WHEN** the screen check runs over the repository's `packages/ui/src` and the manifest check over `packages/ui/package.json`
- **THEN** each reports nothing

#### Scenario: Screen file problems
- **WHEN** the check runs over a `src` folder holding exactly one file with this content, and over this exception list
- **THEN** it reports exactly this list

| file | content | exceptions | report |
| --- | --- | --- | --- |
| `home/Clock.tsx` | `setInterval(tick, 1000);` | none | `home/Clock.tsx must not contain setInterval` |
| `report/Load.ts` | `fetch('/x');` | none | `report/Load.ts must not contain fetch(` |
| `change/ChangeView.tsx` | `AbortSignal.timeout(1);` | `change/ChangeView.tsx` with `AbortSignal.timeout` | none |
| `change/ChangeView.tsx` | `export const x = 1;` | `change/ChangeView.tsx` with `AbortSignal.timeout` | `change/ChangeView.tsx: AbortSignal.timeout is on the exception list but no longer appears` |
| `home/View.tsx` | `export const x = 1;` | `change/ChangeView.tsx` with `AbortSignal.timeout` | `change/ChangeView.tsx: AbortSignal.timeout is on the exception list but no longer appears` |
| `home/parts/Row.tsx` | `export const x = 1;` | none | `home/parts is a folder inside a screen folder` |
| `data.ts` | `fetch('/x');` | none | none |

### Requirement: Dashboard UI manifest
`packages/ui/package.json` SHALL list no package ADR 020 denies under
`dependencies` or `devDependencies`.

#### Scenario: Denied package in the UI manifest
- **WHEN** the check runs over a UI manifest
- **THEN** it reports exactly this list

| manifest | report |
| --- | --- |
| `{"devDependencies":{"react":"19.3.0","zustand":"5.0.0"}}` | `zustand is denied by ADR 020` |
| `{"dependencies":{"swr":"2.0.0"}}` | `swr is denied by ADR 020` |
| `{"devDependencies":{"react":"19.3.0","vite":"8.3.0"}}` | none |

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

### Requirement: Dashboard theme tokens
`packages/design/theme/tokens.css` SHALL define every color and font family the
dashboard and the landing page share, for light and for dark. `styles.css`
SHALL import it. No file below `packages/ui/src` SHALL define one of its tokens
or contain a literal color. Every text color SHALL have a contrast of at least
4.5 to 1 against each background it is used on, in both themes. `--edge`, the
border of a field, SHALL have at least 3 to 1.

#### Scenario: One copy of each token
- **WHEN** the sources below `packages/ui/src` are scanned
- **THEN** none defines a token of `tokens.css`, and none contains a hex, `rgb(` or `hsl(` color

#### Scenario: Both themes are complete
- **WHEN** `tokens.css` is read
- **THEN** each color token has a light value and a dark value, and the system dark block and the `data-theme` dark block are equal

#### Scenario: Readable contrast
- **WHEN** the contrast of each pair below is computed in light and in dark
- **THEN** each is at least 4.5

| text | background |
| --- | --- |
| `--fg` | `--bg` |
| `--fg` | `--surface` |
| `--muted` | `--bg` |
| `--muted` | `--surface` |
| `--accent` | `--bg` |
| `--accent` | `--surface` |
| `--surface` | `--accent` |
| `--surface` | `--accent-hover` |
| `--green-fg` | `--green` |
| `--red-fg` | `--red` |
| `--amber-fg` | `--amber` |
| `--blue-fg` | `--blue` |
| `--pill-fg` | `--pill` |
| `--red-fg` | `--bg` |
| `--red-fg` | `--surface` |
| `--amber-fg` | `--bg` |
| `--amber-fg` | `--surface` |

#### Scenario: Field borders can be seen
- **WHEN** the contrast of `--edge` against `--bg` and `--surface` is computed in light and in dark
- **THEN** each is at least 3

### Requirement: Shared design components
`packages/design` SHALL be a private pnpm workspace that holds what the
dashboard and the landing page share: `theme/` for tokens and fonts, `css/` for
the look, `icons.ts`, and `react/` for components. `react-aria-components`
SHALL be its only runtime dependency besides React.

#### Scenario: Design dependencies
- **WHEN** `packages/design/package.json` is read
- **THEN** it is private, and `react-aria-components` is its only entry in `dependencies`

### Requirement: Design source rules
A stylesheet below `packages/design/css` SHALL style only classes that start
with `osq`, so it cannot change a page it is added to. A component SHALL draw
the plain data it is given and SHALL NOT fetch, subscribe or start a repeating
timer. Each file SHALL have at most 250 lines, no raw color outside `theme/`
and `css/scale.css`, and no movement that never stops.

#### Scenario: Design sources keep the rules
- **WHEN** the files below `packages/design/css` and `packages/design/react` are scanned
- **THEN** none is over 250 lines, holds a raw color, moves forever, fetches, or styles anything but an `osq` class

### Requirement: Design gallery
`packages/design/gallery` SHALL show every component with sample data, and a
switch that turns it greyscale. `pnpm --filter @osq/design gallery` SHALL open
it. It SHALL NOT be part of `ui/dist`.

#### Scenario: Every component is in the gallery
- **WHEN** the components exported from `packages/design/react` are compared with the gallery's sources
- **THEN** each component is used there

#### Scenario: Controls have names
- **WHEN** the gallery is rendered to HTML
- **THEN** every field has a label, every button has words or an `aria-label`, and no button is inside another

#### Scenario: A state is said in words
- **WHEN** a task list draws `A task` in the state below
- **THEN** its text without markup is as below:

| state | text |
| --- | --- |
| waiting | A task, waiting |
| running | A task, running |
| done | A task, done |
| failed | A task, failed |

### Requirement: Open changes in the graph
Each `WebGraph` change node SHALL carry `taskStates`, the state of each of its
tasks in task order, from the same marker derivation as `osq status`, and
`nextStep` and `autoSteer`, as `readWebChangeNext` reads them for the change
document. All three SHALL be optional on `WebChangeNode`, so documents built
before them stay valid.

Reading a next step can cost a git call, so an archived change SHALL be asked
for one only when it lives in an osq worktree or a stacked copy, or when its
markers ask for steering. Any other archived change has landed and SHALL
carry null for both.

#### Scenario: Task states in the graph
- **WHEN** an active change has a done, a running and a regressed task
- **THEN** its node's `taskStates` are `done`, `running` and `regressed`

#### Scenario: Next step in the graph
- **WHEN** the graph is built for a project holding the changes below
- **THEN** each node's `nextStep` has this state and detail:

| change | state | detail |
| --- | --- | --- |
| active, not approved | `ready-for-approval` | null |
| archived in its worktree, not landed | `archived` | `not landed` |
| archived in the project's own tree | null | null |
| rejected | null | null |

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

### Requirement: Changes list filter
The changes view SHALL offer a choice of one of `Open`, `Landed`, `Rejected`
and `All`, start on `Open`, and say how many changes it shows. The app SHALL
keep the choice, so it is still picked after opening a change and going back. Open changes
SHALL come first, then the rest, each group by descending id.

#### Scenario: Filtering the list
- **WHEN** `filterChanges` reads a rejected 2, a landed 3, a running 5, an archived 6 that has not landed, and a landed 8
- **THEN** it shows these, in this order:

| filter | changes |
| --- | --- |
| `open` | 6, 5 |
| `landed` | 8, 3 |
| `rejected` | 2 |
| `all` | 6, 5, 8, 3, 2 |

#### Scenario: Opening the changes list
- **WHEN** the app opens on `#/changes` with those five changes
- **THEN** `Open` is picked, and the list says `2 changes`
- **AND** it draws one link for 6 and one for 5, and nothing else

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

### Requirement: App shell
`AppShell` in `packages/design` SHALL draw the frame around every page: a bar
with the brand, the menu and one place for a button, then the page. In a box of
680px or narrower the menu SHALL move to the bottom, with an icon over each
word. A menu entry with an `href` SHALL be a plain link, so it opens in a new
tab as any link does. The open page's entry SHALL be marked for a screen
reader, and an entry with waiting things SHALL say how many.

In the app the window SHALL scroll while the bar, the phone's menu and a
page's own button bar stay in view. With `embedded` the shell SHALL fill the
box it is in and scroll inside it.

#### Scenario: Shell with links
- **WHEN** it draws `Home`, which is open and has 3 waiting things, and `Changes`, both with an `href`
- **THEN** the bar and the phone menu each hold two links and no button
- **AND** the `Home` link alone has `aria-current="page"` and says `3 need you`
- **AND** the page is a `main` and the shell has the class `window`

#### Scenario: Shell in a box
- **WHEN** it draws the same entries without an `href`, with `embedded`
- **THEN** its menu entries are buttons, it has no `main` and no class `window`

### Requirement: Dashboard frame
Every dashboard screen SHALL be drawn inside `AppShell`, with the title `osq`,
the server's name when there is one, a `Refresh` button and the button of "New
change". A change's page and the form for a new one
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
| `#/new` | `Changes` | `New change · osq` |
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

### Requirement: Capability group in the graph document
Each `WebCapabilityNode` SHALL carry `group`: its living sidecar's group, or
null when it has no sidecar or the sidecar has a problem.

#### Scenario: Group of a capability node
- **WHEN** the graph document is built for a project whose `pricing` sidecar says `group: inventory`, whose `orders` has no sidecar and whose `broken` sidecar says `group: 7`
- **THEN** `pricing` has the group `inventory`
- **AND** `orders` and `broken` have the group null

### Requirement: Drawn numbers
`packages/design` SHALL hold three ways to draw numbers: `Figures`, a few big
numbers with a label and a note; `Bars`, a list where the longest bar is the
biggest value; and `Columns`, counts over time with the oldest first. Every
value SHALL be written out as text next to its mark, in one color, so neither
the color nor the length is needed to read it.

#### Scenario: Figures, bars and columns drawn
- **WHEN** a figure, two bars with the sizes 4 and 1, and the weeks with 0 and 7 are drawn
- **THEN** the figure says its label, its value and its note, in that order
- **AND** each bar says its name and its value, and the second is a quarter of the first's length
- **AND** only the bar with an address is a link
- **AND** the quiet week says `0`, and its column is not drawn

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

### Requirement: Report screen
The report SHALL show the headline first, then how many changes finished in
each of the last eight weeks, why work stopped since the start, which of the
newest changes cost the most, and which capabilities they changed the most. A
list SHALL draw its five biggest rows and fold the others away. The totals
since the start SHALL be folded away at the end.

#### Scenario: Report in order
- **WHEN** the report is drawn for 3 finished changes and 6 reasons why work stopped
- **THEN** its headings are `Report`, `The last 3 finished changes`, `Finished each week`, `Why work stopped`, `Cost the most` and `Changed the most`, in that order
- **AND** five reasons are drawn, and the sixth is in a closed `details` that says `1 more`
- **AND** `All numbers since the start` comes last, closed

#### Scenario: Report before anything finished
- **WHEN** the report is drawn and no change is finished
- **THEN** it says `The numbers come here when the first change is finished.` and draws no bar and no column

#### Scenario: All numbers since the start
- **WHEN** the totals are drawn with 1338 tasks done, 8 unmarked, a building cost of `$109.70` that 1507 of 1554 attempts reported, and 2635560 seconds of work, 1976 a task
- **THEN** the tasks say `1,338 done` and `8 unmarked`
- **AND** the cost of building says `$109.70, reported by 1,507 of 1,554 attempts`
- **AND** the time says `732 h 6 min, 33 min a task`
- **AND** without unmarked tasks the word `unmarked` is not there

### Requirement: Written text
The design system SHALL offer `Prose`, which draws a text written in the part
of Markdown that specs and decisions use: headings, paragraphs, lists inside
lists, tables, fenced code, `code` and **strong** words. The page's own title
is not part of the text, so `##` SHALL be an `h3` and anything deeper an `h4`.
Lines of one paragraph SHALL join, and fenced code SHALL wrap instead of
scrolling. Only a table that is too wide SHALL scroll sideways, and the
keyboard SHALL reach it. Any other markup, HTML and links included, SHALL stay
as the words it was written in. It SHALL add no package.

#### Scenario: Written text drawn
- **GIVEN** a text with the headings `## Decision` and `### Steps`, a paragraph over two lines, a numbered list from 3, a table and fenced code
- **WHEN** `Prose` draws it
- **THEN** `## Decision` is an `h3` and `### Steps` is an `h4`
- **AND** the two lines are one paragraph, with its code and its strong words marked
- **AND** the numbered list starts at 3, and its second item holds a list and a paragraph
- **AND** the table has one row of headings and one row of cells, and can be scrolled with the keyboard
- **AND** the fenced code is shown as it was written
- **AND** markup of any other kind stays as the words it was written in

### Requirement: Docs screen
The docs screen SHALL show an index, one capability or one decision, chosen by
the route. The index SHALL start with a search field, then list the
capabilities by group with their purpose, and the decisions in force, newest
first, with their rule. Decisions that a later one replaced SHALL be folded at
the end. While something is looked for, the index SHALL list only what has
every word: a capability by its name or purpose, a requirement by its name, its
SHALL sentence or its capability's name, a decision by its number, title or
rule. What is looked for SHALL still be there after opening a page and coming
back.

A capability page SHALL show the purpose, the requirements, the decisions
behind it, the newest changes to it and the files it owns. Each requirement
SHALL open to its SHALL sentence and its scenarios, each with the code and
tests that name it when the capability links its code. A page with more than
10 requirements SHALL have a field to find one. A decision page SHALL show
whether it is in force, which decision replaced it, its rule, what it applies
to and its whole text drawn with `Prose`. A name or number the docs lack SHALL
show `No such page.` and a way back.

#### Scenario: Finding in the docs
- **WHEN** these words are looked for in the docs fixture
- **THEN** each finds this:
  | words | capabilities | requirements | decisions | replaced |
  | --- | --- | --- | --- | --- |
  | | pricing, invoices | none | 004, 002, 001 | 003 |
  | tier | pricing | Volume pricing, Percentage codes | none | none |
  | pricing file | none | Code ownership | none | none |
  | INVOICE number | none | Invoice numbers | 004 | 003 |
  | code | pricing | Code ownership, Percentage codes, Code ownership | none | none |
  | zebra | none | none | none | none |
- **AND** a group with nothing found in it is left out
- **AND** on the page of `pricing`, `CODE` finds `Percentage codes` and `Code ownership`

#### Scenario: Docs index in order
- **WHEN** the index is drawn for the docs fixture
- **THEN** the search field comes first, then `billing` with `pricing`, `ungrouped` with `invoices`, and `Decisions`
- **AND** the decisions are 004, 002 and 001, in that order, each with its rule
- **AND** 003 is in a closed `details` that says `Replaced decisions: 1`
- **AND** `pricing` links to `#/docs/capabilities/pricing`
- **AND** words that nothing has give `Nothing has these words.`

#### Scenario: Capability page
- **WHEN** the page of `pricing` is drawn for the docs fixture
- **THEN** its headings are `pricing`, `Requirements: 3`, `Decisions behind it` and `Newest changes to it`, in that order
- **AND** `Volume pricing` is closed, and holds its SHALL sentence, its scenario, `quote src/pricing/quote.ts:33` and `test tests/pricing-quote.test.ts`
- **AND** change 007 links to `#/changes/007-change-7` with its goal and its date
- **AND** `Files it owns` comes last, closed, with each path
- **AND** `invoices`, whose code is not linked, shows its scenarios and no code

#### Scenario: Decision page
- **WHEN** the page of decision 003 is drawn for the docs fixture
- **THEN** it shows `Yearly Invoice Numbers`, `Decision 003`, `superseded`, `Replaced by 004`, `The rule` and the rule, in that order
- **AND** `Replaced by 004` links to `#/docs/adrs/004`
- **AND** `Applies to 1 capability` holds a link to `invoices`
- **AND** its text is drawn, with `Decision` as a heading

#### Scenario: Docs pages that are not there
- **WHEN** the pages of a capability `missing` and a decision `999` are drawn
- **THEN** both say `No such page.` and link back to `#/docs`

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

### Requirement: Talk with the planner
A change's page SHALL hold the conversation with the planner while a planner can
start or runs for the change, and the server keeps one at
`/api/changes/<change>/talk`. Sending a message SHALL start one planner run with
the message as its notes, through the `plan` tap, and the page SHALL show the
planner's answer when it comes. A server without a conversation SHALL leave the
page as it is, with no error.

#### Scenario: Talk drawn
- **WHEN** a person wrote `Make it small` and the planner answered `It is **one task** now.`
- **THEN** each message has its writer, `You` or `Planner`, its time and its text, in order
- **AND** what the planner wrote is drawn as written text
- **AND** below them is a field named `Your message`, with `Send` off until something is written

#### Scenario: Plan that fails lint
- **WHEN** the last planner run left a plan that fails `osq lint`
- **THEN** the conversation says so below the last message
- **AND** without such a line it says nothing about the run

#### Scenario: Planner at work
- **WHEN** the planner runs for the change
- **THEN** it says that the planner is working and that you can leave the page
- **AND** the messages stay and there is no field

#### Scenario: No talk
- **WHEN** the server keeps no conversation, or no planner can start or runs for the change
- **THEN** there is no conversation on the page

#### Scenario: Message sent
- **WHEN** a message `Smaller` is sent, and `Start planning` is tapped
- **THEN** the tap is a plan with the message as its notes
- **AND** Start planning sends a plan without notes

#### Scenario: Reading the talk
- **WHEN** the conversation of `001-demo` is read from a server with the project `shop`
- **THEN** it asks for `changes/001-demo/talk` and gives the messages
- **AND** a server that refuses, answers something else or cannot be reached gives none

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

### Requirement: New change
A person SHALL be able to start a change from the dashboard. Every screen's bar
SHALL have a link `New change` to the form at `#/new`, except on the form and in a static
export, which cannot write. The form asks for a name and for what should be
different, in the person's own words, and keeps both while they look at another
page.

`Start planning` SHALL post the draft to `/api/new-change` with the token that a
GET of it gives, then tap `plan` for the new change when its actions offer it,
and open the change's page. A planner that does not start is no failure, because
the change is there and its page says what to do next. When the change does not
start, the form SHALL keep the draft and say why.

Home SHALL say how a change starts while the project has none.

#### Scenario: New change button
- **WHEN** the dashboard is drawn with a way to start a change, on home and on `#/new`, and without one
- **THEN** the bar has a link `New change` to `#/new`
- **AND** the form itself and a static export have none
- **AND** the form of a static export says it is for reading only

#### Scenario: New change form
- **WHEN** the form is drawn empty, and with the name `Dark mode` and the text `I read at night.`
- **THEN** it has the fields `Name` and `What should be different?`
- **AND** `Start planning` is off while it is empty and on with the draft
- **AND** the draft is in the fields

#### Scenario: A draft that is ready
- **WHEN** the form holds the name and text below
- **THEN** the form can be sent, or the name says why not:

| name | text | ready | says |
| --- | --- | --- | --- |
| `Dark mode` | `I read at night.` | yes | `` |
| `Ä1` | `I read at night.` | no | `Use at least one letter from a to z.` |
| `Dark mode` | ` ` | no | `` |
| ` ` | `I read at night.` | no | `` |

#### Scenario: A change started from the form
- **WHEN** the draft is sent from a page below `/p/box`, to a server whose new change offers `plan`, to one whose new change offers nothing, and to one that cannot read its actions
- **THEN** it posts the draft with the token, taps `plan` and gives the folder
- **AND** without that action it taps nothing and gives the folder
- **AND** a planner that fails to start still gives the folder

#### Scenario: A change that did not start
- **WHEN** the server refuses the draft with a text, answers without one, or has no such route
- **THEN** the error is the server's text
- **AND** without a text it is the status
- **AND** a server without the route says to update osq

#### Scenario: Home of a new project
- **WHEN** home is drawn for a project with no changes, and before the changes are read
- **THEN** home says how a change starts
- **AND** before the changes are read it does not

#### Scenario: An update while a change opens
- **WHEN** a change's page is opened and an update of the project arrives before the change has been read
- **THEN** the page has its change, whichever answer came first
