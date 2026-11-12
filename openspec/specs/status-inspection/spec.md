# status-inspection Specification

## Purpose

Provides operational visibility into active and archived specifications, task states, locks, and event timelines through `osq status` and `osq show`.

## Requirements

### Requirement: Specification queue status inspection
The system SHALL display an overview of active specifications, an archived
change count, and a separately listed rejected-change group via `osq status`.

#### Scenario: Displaying status queue
- **WHEN** user executes `osq status`
- **THEN** system displays status indicator, spec identifier, task progress, and title for every active change folder, the archive count, and rejected changes in their own group

### Requirement: Detailed specification inspection
The system SHALL display detailed task lists, metadata, planning sessions,
recertification decisions, results, and complete event timelines via
`osq show <id>`. Derived recertification history SHALL come from numbered typed
events rather than current or retained marker files. Each task with a pre-spawn
`verify_ran` event SHALL show its latest pre-spawn start in the same words the
watch log uses, from `formatPreSpawnStart`. An unapproved change SHALL also show
its approval digest and flags. `osq show <id> --json` SHALL print the same
details as JSON with a `digest` field, null for an approved change.

#### Scenario: Detailed spec inspection
- **WHEN** user executes `osq show <id>`
- **THEN** system resolves the folder across active and archive paths, displaying frontmatter, task execution table, recertification history when present, and the complete event timeline

#### Scenario: Pre-spawn verify result
- **WHEN** a task's event stream holds a `verify_ran` event with `phase: "pre_spawn"`
- **THEN** the task's entry prints `Pre-spawn verify: ` followed by the start words for the latest such event, such as `started red: verify fails` or `started green, but it declared red`, and a task without one prints no such line

#### Scenario: Pre-spawn verify with missing paths
- **WHEN** the latest pre-spawn event carries a non-empty `missingPaths`
- **THEN** the line reads `started red: <path>, <path> missing` in recorded order, and an empty or absent `missingPaths` words the start from its exit code alone

#### Scenario: Unreadable pre-spawn values
- **WHEN** the latest pre-spawn event lacks a finite exit code or a declared state
- **THEN** the line reads `Pre-spawn verify: unavailable`

#### Scenario: Unapproved change digest
- **WHEN** user executes `osq show <id>` for a change without `.run/approved`
- **THEN** the output ends with the same digest and flag lines `osq approve` would print

#### Scenario: JSON output
- **WHEN** user executes `osq show <id> --json`
- **THEN** stdout is one JSON object with the change details and a `digest` field holding the digest structure, or null when the change is approved

### Requirement: Code ownership
<!-- source: src/core/status/**, tests/queue*.test.ts -->
The Status Inspection capability SHALL own execution queue overview formatting,
detailed change inspection, state derivation, rejected-change presentation,
runtime dependency completion resolution, human attention projection, and
read-only brief queue parsing and state projection.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for status, inbox, or brief queue inspection
- **THEN** system maps `src/core/status/**` and `tests/queue*.test.ts` to status-inspection

### Requirement: Undeclared test change status inspection
The status and show commands SHALL present `undeclared_test_change` dead status and diagnostic details.

#### Scenario: Status line rendering for undeclared test change
- **WHEN** a task fails with dead reason `undeclared_test_change`
- **THEN** `osq status` formats the task line as `[dead] (reason: undeclared_test_change)`

#### Scenario: Show command diagnostics
- **WHEN** `osq show <id>` inspects a task marked dead with `undeclared_test_change`
- **THEN** output displays diagnostic details identifying modified test files

### Requirement: Planning session inspection
`osq show <id>` SHALL read `.run/plan.jsonl`, correlate valid owned and observed
lifecycle records by planning-session identifier, and list complete and
incomplete sessions in start order with the established harness, nullable
model, start time, exit code, and wall seconds fields. A legacy record without
source SHALL remain readable as owned.

Missing fields, malformed lines, and incomplete lifecycle pairs SHALL not
prevent task details or the event timeline from rendering, and no missing value
shall be estimated.

#### Scenario: Inspecting repeated planning
- **WHEN** a change has more than one valid owned or observed lifecycle
- **THEN** show lists every session and its recorded wall time before the task event timeline

#### Scenario: Incomplete or malformed planning history
- **WHEN** a planning start lacks a matching exit or the log contains malformed lines
- **THEN** show retains the valid start with unavailable exit fields and continues rendering tasks and events

#### Scenario: Owned and observed sessions are inspected
- **WHEN** a change has valid sessions from both sources
- **THEN** show lists both uniformly in start order with their observed identity and timing fields

#### Scenario: Legacy or incomplete planning history
- **WHEN** a legacy pair lacks source or a valid start lacks its exit
- **THEN** the legacy pair is labeled owned, unavailable exit fields remain unavailable, and remaining change details still render

### Requirement: Rejected change status group
`osq status` SHALL discover changes under the canonical rejected directory and
render them in a deterministic `Rejected specs` group separate from active
specifications and the archived count. Each rejected row SHALL identify the
folder and title plus rejection reason and timestamp when valid marker metadata
is available. Missing or malformed rejection metadata SHALL be shown as
unavailable without hiding the change.

#### Scenario: Rejected changes are listed separately
- **WHEN** active, archived, and rejected change folders exist
- **THEN** status lists each rejected folder only in `Rejected specs` and does not add it to active state or archived totals

#### Scenario: Rejection metadata is malformed
- **WHEN** a rejected folder has a missing or malformed `.run/rejected.md`
- **THEN** status still lists the folder and title with unavailable rejection metadata

### Requirement: Rejected dependency resolution
Runtime dependency resolution SHALL recognize a dependency retained under the
canonical rejected directory and SHALL always treat it as not landed. Approval,
done markers, tasks, or other preserved contents inside the rejected folder
SHALL NOT satisfy the dependency.

#### Scenario: Rejected dependency remains unmet
- **WHEN** an active change depends on an identifier found under `rejected/`
- **THEN** its dependency remains unmet and the change derives as blocked even if the rejected folder contains done markers

### Requirement: Human attention inbox projection
The system SHALL derive a human attention inbox with deterministic `needsYou`,
`running`, and `landed` groups. Active attention and running entries SHALL be
projected from the existing status/state snapshot rather than independent
marker reads.

`needsYou` SHALL contain unapproved active changes with `proposal.md`, active
dead and regressed tasks, active change-level regressions, and one
`change-archived` item with command `osq land <id>` for each entry of the
status snapshot's `notLanded`, except that a change that needs steering
contributes the one item "Steering inbox items" names. `running` SHALL
contain only derived running tasks whose parsed lock PID is currently live,
with PID, lock start time, and non-negative elapsed seconds. `landed` SHALL use
only valid typed `archived` events as authoritative archive timestamps. Needs
and running entries SHALL sort by numeric change/task order; landed entries
SHALL sort newest first.

The inbox integration fixture SHALL create ignored runtime lock directories
before injecting live lock markers so the suite runs from tracked files in a
clean checkout without relying on empty directories or developer worktree
artifacts.

#### Scenario: Mixed attention state
- **WHEN** active changes include unapproved proposals, dead or regressed tasks, a change regression, and live and stale running locks
- **THEN** the inbox contains every attention item once, includes only the live running task, and leaves every marker unchanged

#### Scenario: Recorded archive state
- **WHEN** archived folders contain valid and malformed change-level event streams
- **THEN** only folders with a valid archived event are eligible for the landed group without filesystem-time inference

#### Scenario: Clean-checkout live-lock fixture
- **WHEN** the inbox integration suite copies only tracked fixture files and injects a live running lock
- **THEN** test setup creates the missing ignored parent directory before writing the lock and exercises the real bare CLI

#### Scenario: Archived change waiting to land
- **WHEN** with `vcs.enabled`, change 007 `Pricing` archived in its worktree, `main` does not hold it, and it needs no steering
- **THEN** `osq --json` holds one needs-you item `{ kind: "change-archived", change: { id: "007", title: "Pricing" }, task: null, command: "osq land 007" }`, and its text row under `Needs you` is `  007: Pricing — archived, not landed — osq land 007`

### Requirement: Action command contract
Every inbox item SHALL expose one exact `command`. Approval items SHALL use
`osq approve <id>`; dead and regressed tasks SHALL use
`osq retry <id> <n>`, except a task that died with `blocked`, which SHALL use
`osq reject <id> --reason <text>`; change-level regressions SHALL use
`osq retry <id> change`; and running and landed items SHALL use
`osq show <id>`. Each rendered text row SHALL end with the same command.

#### Scenario: Actionable item projection
- **WHEN** any attention, running, or landed item is projected
- **THEN** its JSON command and trailing text command are identical and match its item kind

#### Scenario: Blocked task command
- **WHEN** a dead task's reason is `blocked`
- **THEN** its JSON command and trailing text command are both `osq reject <id> --reason <text>`

#### Scenario: Change-level halt command
- **WHEN** change 004 has `.run/regressed/change.md` with reason `worktree_dirty` and no dead or regressed task
- **THEN** its `change-regressed` item's JSON command and trailing text command are both `osq retry 004 change`

### Requirement: Stable inbox object
The inbox object SHALL have exactly the top-level array properties `needsYou`,
`running`, and `landed`.

A needs-you item SHALL contain `kind`, `change: { id, title }`, nullable `task`,
and `command`. Its kind SHALL be one of `planning`, `approval`, `task-dead`,
`task-regressed`, `change-regressed`, `change-archived`,
`after-land-failed`, or `validator-failing`; only task kinds
SHALL carry `task: { number, title }`. A `task-dead` item for a stuck task SHALL also carry
`stuck: { fingerprint }`; no other item carries `stuck`. The one item of a
change that needs steering SHALL also carry `steering: { trigger, reason }`; no
other item carries `steering`. An approval item whose
change has steps before approval SHALL also carry `beforeApproval: true`; no
other item carries `beforeApproval`. A `validator-failing` item SHALL also
carry `validatorFailing: { outcome, runs, error }`; no other item carries
`validatorFailing`. A running item SHALL contain `change`, `task`, and
`command`. A live running item SHALL also contain numeric `pid`, ISO
`startedAt`, and integer non-negative `elapsedSeconds`. A paused running item
SHALL instead contain ISO `pausedUntil`, as "Paused task in the inbox" says.
No running item SHALL carry both. A landed item SHALL contain `change`, ISO `archivedAt`, and
`command`. A landed item whose tasks disclosed anything SHALL also carry
`disclosures: { deviated, missingContext, outsideScope }`, the number of tasks
with each real section; no other landed item carries `disclosures`. Empty
groups SHALL be empty arrays and JSON output SHALL contain no additional prose
or metadata.

#### Scenario: JSON contract projection
- **WHEN** the inbox is serialized for `osq --json`
- **THEN** its property set, discriminants, nested identities, value types, and deterministic array ordering match the stable contract

#### Scenario: Text and JSON parity
- **WHEN** text and JSON are rendered from an equivalent filesystem snapshot and clock
- **THEN** both representations contain the same ordered items, commands, elapsed values, and archive timestamps

#### Scenario: Stuck field
- **WHEN** a dead task is stuck
- **THEN** its `task-dead` item carries `stuck: { fingerprint }` and every other item's JSON is unchanged

#### Scenario: Landed change with disclosures
- **WHEN** a landed change has one task with a real `## Outside scope` section
- **THEN** its landed item carries `disclosures: { deviated: 0, missingContext: 0, outsideScope: 1 }`, its text line ends with `— disclosed: outside scope 1`, and every other landed item is unchanged

#### Scenario: Steps before approval
- **WHEN** an unapproved planned change has `### Before approval` steps
- **THEN** its approval item carries `beforeApproval: true` and every other item's JSON is unchanged

#### Scenario: Archived change with after-landing steps
- **WHEN** an archived change has `### After landing` steps and a `check` command
- **THEN** it adds no needs-you item

#### Scenario: Steering field
- **WHEN** a change needs steering because task 1 is blocked, and another change has a `verify_red` dead task that is not stuck
- **THEN** only the first change's item carries `steering`, and the second change's item has the keys `kind`, `change`, `task`, and `command`

#### Scenario: Paused running item keys
- **WHEN** one change has a task running under a live lock and another change has a paused task
- **THEN** the live item has the keys `change`, `task`, `pid`, `startedAt`, `elapsedSeconds` and `command`, and the paused item has the keys `change`, `task`, `pausedUntil` and `command`

### Requirement: Per-project last-look cursor
Every bare inbox invocation SHALL read and then advance
`~/.osq/last-look/<sha256(realpath(project-root))>.json`, whose JSON content
contains an ISO `lastLook` timestamp. A valid cursor SHALL select archived
events strictly later than that timestamp. A missing, deleted, unreadable,
malformed, or invalid-date cursor SHALL select the newest ten recorded
archives. Text and JSON invocations SHALL both advance the cursor without
writing inside any active, archived, or rejected change folder.

#### Scenario: Valid prior look
- **WHEN** a valid project cursor exists
- **THEN** landed contains only changes archived after it and the invocation advances the cursor

#### Scenario: Missing or invalid prior look
- **WHEN** the project cursor cannot supply a valid timestamp
- **THEN** landed contains at most the newest ten recorded archives and a fresh valid cursor is written

### Requirement: Concise inbox text
`formatInboxText` SHALL render `Needs you`, `Running`, and `Landed since last
look` in that order. Each empty group SHALL contain exactly one `(none)` line
when any group is non-empty. When every group is empty, its output SHALL be
exactly `Inbox empty.`. Running elapsed time SHALL use the existing duration
formatter, and every non-empty item row SHALL end with its exact action
command. `osq` prints the watcher line after this text, as "Watcher line"
says.

#### Scenario: Partially empty inbox
- **WHEN** at least one group contains an item and another group is empty
- **THEN** all headings render and each empty group has one `(none)` line

#### Scenario: Entirely empty inbox
- **WHEN** no group contains an item
- **THEN** `formatInboxText` returns the single line `Inbox empty.`

### Requirement: Queue module boundaries
Queue parsing, filesystem association and state projection, planning selection
and spend, and report-only queue derivation SHALL live in cohesive modules that
pass the repository source-line budget. `src/core/queue.ts` SHALL remain the
stable public facade for the established queue API. Choosing the queue row to
plan, the first eligible one or the one a slug names, SHALL live in its own
module beside the planning module, which calls it.

The decomposition SHALL preserve queue behavior and types, keep report-only
derivation outside the parsing, state, and planning modules, and SHALL NOT add
queue modules to the source-line allow list.

#### Scenario: Queue modules remain bounded
- **WHEN** queue planning or reporting responsibilities are added
- **THEN** the source-line budget and queue regression tests pass through the stable queue entrypoints without a new allow-list entry

### Requirement: Read-only brief queue parsing
The system SHALL parse ordered items only from `openspec/queue.md`. Each item
SHALL consist of a unique `## [slug] Title` heading, one `Depends on:` line
naming comma-separated earlier slugs or `nothing`, an optional `Fixes:` line
right after it naming comma-separated earlier slugs, and a non-empty brief body.
Invalid headings, slugs, titles, bodies, dependency or fixes lines, duplicate
values, and unknown, self, or forward dependencies or fixes SHALL be rejected
with queue and item context before mutation.

Each item SHALL retain its brief body and a deterministic `sha256:` digest of
the complete raw section from its heading to the next matching item heading or
EOF. Parsing and inspection SHALL never write, normalize, or reformat the queue
file.

#### Scenario: Ordered queue sections
- **WHEN** a valid queue contains items with earlier-item dependencies
- **THEN** parsing returns source-ordered slugs, titles, dependencies, bodies, and exact raw-section hashes

#### Scenario: Invalid queue sections
- **WHEN** a queue has malformed or ambiguous item or dependency syntax
- **THEN** parsing reports the queue path and offending item without changing any file

#### Scenario: Fixes line
- **WHEN** an item's `Depends on:` line is followed by `Fixes: first-item` and `first-item` is an earlier item
- **THEN** parsing returns `fixes: ["first-item"]` and a body that does not include the `Fixes:` line

#### Scenario: Invalid fixes line
- **WHEN** a `Fixes:` line names an unknown, later, repeated, or the item's own slug, or is empty
- **THEN** parsing fails naming the queue path and the item

### Requirement: Brief queue state projection
Queue state SHALL be derived afresh from `queue_item` and `queue_hash` metadata
in active, archived, and rejected change briefs plus canonical task markers.
Unrelated folders SHALL not associate by name alone.

An archived association SHALL derive as landed, whatever its proposal's human
steps and whatever its `archived` event carries, except that with
`vcs.enabled` and the git port it SHALL derive as `archived` when
`readDependencyState` does not read its folder as `landed`. An active
association SHALL derive as dead for dead or regressed state, running for
running state, approved for any other approved state, and planned when
unapproved. Rejected history without an active or archived association SHALL
derive as rejected; no association SHALL derive as unplanned. Rows SHALL
include the selected change id, all retained rejection attempts, unmet queue
dependencies, and a changed since planned annotation when the selected
association's recorded section hash does not equal the current section hash.

Only a landed archived queue association SHALL satisfy a queue dependency. An
`archived` association, rejected, done-but-unarchived, manually name-matched,
and missing associations SHALL not land an item. Ambiguous multiple active or
archived associations SHALL be reported rather than silently selected. The
queue projection's `landedCount` and the queue report's `landed` count SHALL
count only `landed` rows.

#### Scenario: Mixed queue lifecycle
- **WHEN** current queue items have active, archived, rejected, and absent associations
- **THEN** every item receives one deterministic state plus change, rejection, dependency, and drift details

#### Scenario: Queue section changes after planning
- **WHEN** a current raw section hash differs from its associated brief's `queue_hash`
- **THEN** inspection reports changed since planned without rewriting or changing the state of the associated change

#### Scenario: Verification pending queue dependency
- **WHEN** queue item `beta` depends on `alpha`, whose archived change has `### After landing` steps and an `archived` event that carries `verification`, as archives before change 125 do
- **THEN** `alpha` shows as `landed`, `beta` lists no unmet dependency, and `osq plan --next` may select `beta`

#### Scenario: Archived queue item not on the default branch
- **WHEN** with `vcs.enabled`, queue item `alpha` is associated with change 007, archived in its worktree on `osq/007-alpha`, `main` does not hold it, and queue item `beta` depends on `alpha`
- **THEN** `osq queue` prints `alpha` with `[archived] change: 007`, `beta` lists `unmet: alpha`, the projection's `landedCount` does not count `alpha`, and `osq plan --next` does not select `beta`

#### Scenario: Archived queue item on the default branch
- **WHEN** the same project after `osq/007-alpha` merged into `main`
- **THEN** `osq queue` prints `alpha` with `[landed] change: 007` and `beta` lists no unmet dependency

### Requirement: Recertification inspection
`osq show <id>` SHALL derive an ordered recertification view only from typed
`recertification` events in numbered task streams for active and archived
changes. Each valid row SHALL expose task, timestamp, outcome, differing paths
and per-path attribution, verify command, exit code, and timeout state.

The text view SHALL render a `Recertifications` section only when such rows
exist. Passed outcomes SHALL be labeled recertified and requeued outcomes SHALL
be labeled requeued for agent work. Attribution SHALL render a later task
number, `ambiguous`, or `unknown` for each sorted path. Malformed optional data
SHALL display as unavailable without preventing the rest of the change from
rendering.

#### Scenario: Recertified active or archived task
- **WHEN** a numbered event stream contains a valid passed recertification event
- **THEN** show lists the recertified task, verification result, differing paths, and structured attribution before retaining the complete event timeline

#### Scenario: Failed recertification history
- **WHEN** a task contains a requeued recertification followed by later lifecycle events
- **THEN** show retains the requeued decision as its own ordered history row

#### Scenario: Malformed recertification data
- **WHEN** optional recertification fields are absent or malformed
- **THEN** show renders available identity and outcome with unavailable values and continues rendering all other details

### Requirement: Stuck and automatic retry inspection
A dead task whose active marker has `stuck: true` SHALL derive `stuck` with its
fingerprint. A stuck task is a steering trigger, so its inbox item SHALL command
`osq plan <id>` and its text row SHALL be the one "Steering inbox items" gives.
`osq show` SHALL print `Retries: <n> (<a> automatic)` for a task with
retry events and `Stuck: same failure twice (<fingerprint>)` for a stuck task.

#### Scenario: Stuck task in the inbox
- **WHEN** a dead task's active marker has `stuck: true`, a fingerprint, and `reason: verify_red`
- **THEN** its inbox row reads `task <n>: <title> — needs steering: stuck (verify_red) — osq plan <id>`

#### Scenario: Retries in show
- **WHEN** a task's event stream has one manual and one automatic `retry` event
- **THEN** its show entry prints `Retries: 2 (1 automatic)`, and a task without retry events prints no such line

### Requirement: Task disclosure inspection
For each task whose result file has a real `## Deviated`, `## Missing context`,
or `## Outside scope` section, `osq show <id>` SHALL print one
`Disclosures: <names>` line in the task's entry naming those sections in that
order. A task without one SHALL print no such line.

#### Scenario: Task with disclosures
- **WHEN** a task's result file has a real `## Deviated` section and an `## Outside scope` section, and its `## Missing context` says `None`
- **THEN** its entry prints `Disclosures: deviated, outside scope`

### Requirement: Change next step
`readNextStep(projectRoot, folderPath, config)` SHALL return `{ state,
command, detail }` for an active or archived change. Unapproved, it SHALL be
`unplanned` when its verify is missing or the placeholder, else
`ready-for-approval`. Approved, it SHALL be `dead` for a dead or regressed task
or change, `blocked` for an unmet dependency that "Stack dependency state"
reads as other than `landed`, with `waiting for` and the command naming only
such dependencies, else `running`. With `vcs.enabled` off or `NoVcs`
selected, every unmet dependency counts. Archived, it SHALL
be `dead` when its derived state has `steering`, else `dead` when its
`.run/regressed/change.md` has reason `commit_failed`, as "Archived change
with a failed archive commit" says, else as "Landed next step reads the
default branch" says.

#### Scenario: Fresh template
- **WHEN** a change created by `osq plan` still has the placeholder verify
- **THEN** its next step is `unplanned` with command `osq plan <id>`

#### Scenario: Plain archived change
- **WHEN** an archived change's `archived` event carries `verification: { afterLanding: true, check: null }` and no `verification_recorded` event follows
- **THEN** its next step is `landed` with a null command

#### Scenario: Archived change that needs steering
- **WHEN** change 007 archived in its worktree and `osq land 007` recorded a `sync_conflict` stop on its branch
- **THEN** its next step is `dead` with command `osq plan 007` and detail `needs steering`

#### Scenario: Landed dependency is not waited for
- **WHEN** approved change `002-b`, with `depends_on: ["001"]`, runs in a worktree that has no `openspec/changes/archive/001-a`, and `001-a` is as the row says
- **THEN** `readNextStep` for `002-b` gives the row's next step:

| `001-a` | State | Command | Detail |
|---|---|---|---|
| archived on its branch and squash-merged into `main` | `running` | `osq show 002` | null |
| archived on its branch only | `blocked` | `osq show 001` | `waiting for 001` |

### Requirement: Next step commands
The command SHALL be `osq plan <id>` for `unplanned` with `brief.md`, else
`osq lint <id>`; `osq approve <id>`; `osq show <id>` for `running`;
`osq plan <id>` for `dead` when the change's derived state has `steering`;
otherwise `osq retry <id> <n>` for the first dead or regressed task, else
`osq retry <id> change`; `osq show <dep>` for the first unmet
dependency; `osq land <id>` for `archived`; and null for `landed`.

#### Scenario: Blocked change
- **WHEN** an approved change depends on 012, which is not landed
- **THEN** its next step is `blocked` with command `osq show 012` and detail `waiting for 012`

#### Scenario: Change regression next step
- **WHEN** approved change 007 has `.run/regressed/change.md` with `reason: worktree_dirty` and no dead or regressed task
- **THEN** its next step is `dead` with command `osq retry 007 change`

#### Scenario: Steering next step
- **WHEN** approved change 007 has a stuck task 2
- **THEN** its next step is `dead` with command `osq plan 007` and detail `needs steering`

#### Scenario: Passing scope regression next step
- **WHEN** approved change 007's task 3 has an active `.run/regressed/3.md` with `reason: scope_regression` and `verification_passed: true`
- **THEN** its next step is `dead` with command `osq retry 007 3` and a null detail, `osq --json` holds one needs-you item for it, a `task-regressed` item for task 3 with command `osq retry 007 3` and no `steering`, and `readDispatchItems` gives one `halt` item for it, for task 3, with commands `osq retry 007 3` then `osq show 007` and no `steering`

### Requirement: Next step detail and format
`detail` SHALL be `do the steps before approval first` for a
`ready-for-approval` change with steps before approval, `waiting for <ids>` for
`blocked`, `needs steering` for a `dead` change whose derived state has
`steering`, except that it SHALL be `needs steering, or osq retry <id> change
if the red verify came from outside the change` when that state's first
trigger targets `change` with trigger `regression` and reason
`sync_verify_red`, `archive commit failed` for a `dead` archived change
whose archive commit failed, `not landed` for `archived`, `paused until <time>` for a `running`
change whose `readActivePause` returns a pause, with `<time>` from
`formatPauseUntil`, and null otherwise. `formatNextStep`
SHALL render the state with spaces for hyphens, then ` (<detail>)` when set,
then ` — <command>` when set.

#### Scenario: Failed verification
- **WHEN** an archived change's latest `verification_recorded` outcome is `failed`
- **THEN** `formatNextStep` renders `landed`

#### Scenario: Steering format
- **WHEN** change 007 needs steering
- **THEN** `formatNextStep` renders `dead (needs steering) — osq plan 007`

#### Scenario: Not landed format
- **WHEN** change 007 is archived and the default branch does not hold it
- **THEN** `formatNextStep` renders `archived (not landed) — osq land 007`, and `osq show 007` prints `Next: archived (not landed) — osq land 007`

#### Scenario: Paused format
- **WHEN** approved change 007 has a pending task and its `.run/paused.md` holds task `1` until `2099-01-01T09:30:00.000Z`
- **THEN** `formatNextStep` renders `running (paused until 2099-01-01 09:30 UTC) — osq show 007`, `osq show 007` prints `Next: running (paused until 2099-01-01 09:30 UTC) — osq show 007`, and `osq status` prints `  next: running (paused until 2099-01-01 09:30 UTC) — osq show 007` under the change

#### Scenario: Passed pause format
- **WHEN** the same change's `.run/paused.md` holds until `2000-01-01T00:00:00.000Z`
- **THEN** `formatNextStep` renders `running — osq show 007`

#### Scenario: Red verify after sync next step
- **WHEN** change 001 archived in its worktree, the default branch then added a file that makes its verify exit 1, and `osq land 001` stopped with `sync_verify_red`
- **THEN** `readNextStep` for its archived folder is `dead` with command `osq plan 001` and detail `needs steering, or osq retry 001 change if the red verify came from outside the change`, and `formatNextStep` renders `dead (needs steering, or osq retry 001 change if the red verify came from outside the change) — osq plan 001`

### Requirement: Explicit status with next steps
`osq status` SHALL keep its task table, archive count, and rejected group, and
print `  next: <next step>` under each active change. It SHALL NOT print a
`Verification pending:` section. It SHALL NOT read or advance last-look state.
It SHALL list archived changes that have not landed as "Changes waiting to land
in status" says.

#### Scenario: Full status with next steps
- **WHEN** a user executes `osq status` with an unplanned change and an archived change that has `### After landing` steps
- **THEN** the change's line is followed by `  next: unplanned — osq plan <id>`, the output has no `Verification pending:` line, and no last-look cursor is mutated

### Requirement: Planning inbox items
The inbox SHALL show an unapproved change whose next step is `unplanned` as a
`planning` item with that command instead of an approval item. An approval item
whose change has steps before approval SHALL carry `beforeApproval: true`, and
its text line SHALL read `— do the steps before approval first — osq approve
<id>`. A planning line SHALL read `— unplanned — <command>`.

#### Scenario: Fresh template in the inbox
- **WHEN** a change still has the placeholder verify
- **THEN** the inbox lists it as `planning` with `osq plan <id>` and offers no `osq approve <id>`

### Requirement: Show next step
`osq show <id>` SHALL print `Next: <next step>` after `Status:` for active and
archived changes, and `--json` SHALL carry `next: { state, command, detail }`.
For an archived change whose events hold `check_ran` or
`verification_recorded`, as older archives may, it SHALL print a
`Verification:` section, one line per event: a check's time, command, and exit
code, and an outcome's time, outcome, and note. `--json` SHALL carry them as
`verification`. Without such events there is neither.

#### Scenario: Archived change with an outcome
- **WHEN** `osq show 012` runs on an archived change whose events record `passed`
- **THEN** it prints `Next: landed` and a `Verification:` section with the outcome

#### Scenario: Archive without verification events
- **WHEN** `osq show 012` runs on an archived change whose events hold no `check_ran` and no `verification_recorded`
- **THEN** it prints no `Verification:` line, and `--json` has no `verification` key

### Requirement: Blocked inbox items
A `task-dead` inbox item whose task died with reason `blocked` SHALL carry
`blocked: { need }`, where `need` is the task result file's `## Blocked` text as
`parseResultSections` reads it. When the result file has no such section, `need`
SHALL be `(not stated)`. A `task-dead` item whose task died with reason
`entry_missing` SHALL carry `blocked: { need }` with `need` set to
`missing entry files <paths>`, the paths the dead marker lists as `- <path>`
lines, joined with `, `, or `(not stated)` when it lists none. A blocked task
is a steering trigger, so the item's
command SHALL be `osq plan <id>` and its text row the one "Steering inbox
items" gives:
`<task row> — needs steering: blocked (<reason>): <need> — osq plan <id>`,
with whitespace in the need, line breaks included, collapsed to single spaces.
Every other `task-dead` item SHALL stay exactly as before.

#### Scenario: Blocked task in the inbox
- **WHEN** task 1 of change 001 died with `blocked` and its result file's `## Blocked` says `Needs src/b.ts in scope`
- **THEN** `osq --json` gives its `task-dead` item `blocked: { need: "Needs src/b.ts in scope" }`, `steering: { trigger: "blocked", reason: "blocked" }`, and the command `osq plan 001`, and the text row shows the need and `osq plan 001`

#### Scenario: Missing entry file in the inbox
- **WHEN** task 1 of change 001 died with `entry_missing` and its dead marker lists `- src/gone.ts` and `- src/old.ts`
- **THEN** `osq --json` gives its `task-dead` item `blocked: { need: "missing entry files src/gone.ts, src/old.ts" }`, `steering: { trigger: "blocked", reason: "entry_missing" }`, and the command `osq plan 001`

#### Scenario: Other dead task
- **WHEN** a task died with `verify_red`
- **THEN** its item has no `blocked` key and its command is `osq retry <id> <n>`

### Requirement: Instructions changed in show
`osq show` SHALL print, under each task whose stream holds an
`instructions_changed` event, the line
`      Instructions changed after approval: <changed joined by ", ">` from the
latest such event. Other tasks' output SHALL be unchanged.

#### Scenario: Marked task
- **WHEN** task 2's stream holds an `instructions_changed` event with `changed: ["AGENTS.md", "ADR 009 added"]`
- **THEN** `osq show` prints `      Instructions changed after approval: AGENTS.md, ADR 009 added` under task 2

### Requirement: Dependencies added in show
`osq show` SHALL print, under each task whose stream holds a
`dependencies_added` event, the line
`      Dependencies added: <name> (<file>), ...` with the distinct pairs from
every such event, sorted by file and then name. Other tasks' output SHALL be
unchanged.

#### Scenario: Task added a package
- **WHEN** task 1's stream holds a `dependencies_added` event adding `zod` to `package.json`
- **THEN** `osq show` prints `      Dependencies added: zod (package.json)` under task 1

### Requirement: Scenarios in show
`osq show` SHALL print, under each task whose resolved scope holds scenario test
files naming scenarios, the line
`      Scenarios: <capability>: <name>; <capability>: <name>`, with the distinct
pairs sorted by capability and then name. It comes after the
`Dependencies added:` line. Other tasks' output SHALL be unchanged. It SHALL
look for scenario test files only when some task's resolved scope holds a test
path, as traceability's "Test paths" defines it.

#### Scenario: Task with a scenario test
- **WHEN** task 1's scope holds `tests/pricing-quote.test.ts`, which names both pricing scenarios
- **THEN** `osq show` prints `      Scenarios: pricing: A percentage code comes off the tiered subtotal; pricing: Volume discount tiers` under task 1

### Requirement: Focused runs in show
`osq show` SHALL print, under each task whose stream holds `focused_ran`
events, the line `      Focused runs: <entry>, <entry>`, with one entry per
event in stream order. An entry is `<outcome> <duration>s`, and a `failed`
entry adds ` (attempt ended, verify skipped)`. The line comes after the
`Scenarios:` line. Other tasks' output SHALL be unchanged.

#### Scenario: Failed then passed
- **WHEN** task 2's stream holds a `focused_ran` with outcome `failed` and duration 0.14, then one with outcome `passed` and duration 0.13
- **THEN** `osq show` prints `      Focused runs: failed 0.14s (attempt ended, verify skipped), passed 0.13s` under task 2

### Requirement: Mutation in show
`osq show` SHALL print, under each task whose stream holds `mutation_ran`
events after its last `measures` start event, the line
`      Mutation: <entry>; <entry>`, with one entry per event in stream order.
A measured entry is `<file>#<function> <killed> of <killed + survived> killed`,
and a not-measured one is `<file>#<function> not measured (<reason>)`. Each
survivor then gets the line
`        Survived: <file>:<line>:<column> <mutator> -> <replacement>`. These
lines come after the `Focused runs:` line. Other tasks' output SHALL be
unchanged.

#### Scenario: One survivor
- **WHEN** task 1's latest mutation check measured `quote` with 18 killed and one survivor at line 36, column 19, `ConditionalExpression` replaced with `false`
- **THEN** `osq show` prints `      Mutation: src/pricing/quote.ts#quote 18 of 19 killed` and `        Survived: src/pricing/quote.ts:36:19 ConditionalExpression -> false` under task 1

### Requirement: Change locations
`src/core/status/change-locations.ts` SHALL be the one place that lists the
trees changes live in and the change folders in them. `changeTrees` SHALL
return each tree with its root and its changes, archive, and rejected
directories. The first tree SHALL be the project root. With `vcs.enabled` and
`GitVcs` selected, one tree SHALL follow for each worktree from `worktreeList`
whose branch starts with `osq/`, whose path is not the project root, and
which holds its change, and that tree SHALL carry `worktreeFolder`, the
branch name without `osq/`. A worktree holds its change `<folder>` when its
changes directory holds `<folder>/.run/approved`, or its archive or rejected
directory holds `<folder>`. A worktree that does not hold its change SHALL
get no tree, and SHALL hide neither the checkout's copy of the folder nor a
stacked tree of it. After
them, one tree SHALL follow for each directory directly under the stacked
approval directory `<vcs.worktreeRoot>/<repo>/.stacked/`, rooted at that
directory and carrying `stackedFolder`, the directory's name, unless a
worktree tree already names that folder. Otherwise the project root SHALL be
the only tree. A worktree or stacked tree SHALL contribute only the change
folder its `worktreeFolder` or `stackedFolder` names, and the project root
SHALL NOT report an active folder that a worktree or stacked tree names.
When the project root holds an archived or rejected folder, a worktree or
stacked tree SHALL NOT report the folder of the same name in the same
location, because the checkout's copy is the landed one. An active folder
still comes from the worktree or stacked tree that names it.
`listChanges` SHALL return directories only, active first, then archived, then
rejected, each in numeric prefix order. An active folder SHALL pass
`isActiveChangeFolderName`, and an archived or rejected one SHALL NOT start
with `_` or `.`. Each change SHALL carry its folder name, absolute path,
location, and tree. `findChange` SHALL match an active change by exact name, by
number with or without zero padding, or by that number followed by `-`, as
`findSpecFolder` does, and SHALL fail with its message when nothing matches.
`locateFolder` SHALL return the change an absolute folder path names, or null.
`changesDirLabel` SHALL return the changes directory relative to the project
root, for display.

#### Scenario: Order and filters
- **WHEN** a project has active `010-b` and `002-a`, a file `notes.md` and a folder `_scratch` in `changes/`, archived `001-x`, and rejected `003-y`
- **THEN** `listChanges` returns `002-a`, `010-b`, `001-x`, and `003-y` in that order, with locations active, active, archived, and rejected

#### Scenario: Lookup by number
- **WHEN** `findChange` is asked for `7` and the active change `007-seven` exists
- **THEN** it returns `007-seven`

#### Scenario: Lookup miss
- **WHEN** `findChange` is asked for `9` and no active change matches
- **THEN** it fails with `Spec "9" not found in <changesDir>`

#### Scenario: Locate an archived folder
- **WHEN** `locateFolder` is given the absolute path of `archive/001-x`
- **THEN** it returns that change with location `archived`

#### Scenario: One tree today
- **WHEN** `changeTrees` runs for a project with `vcs.enabled` off
- **THEN** it returns exactly one tree, rooted at the project root

#### Scenario: Running change in a worktree
- **WHEN** `vcs.enabled` is on, the checkout has active `001-a` and `002-b`, and a worktree on `osq/001-a` holds active `001-a` and `002-b`
- **THEN** `listChanges` returns `001-a` from the worktree and `002-b` from the checkout, and `findChange` for `1` returns the worktree's `001-a`

#### Scenario: Worktree of another branch
- **WHEN** `vcs.enabled` is on and a worktree is on a branch not starting with `osq/`
- **THEN** `changeTrees` returns no tree for it

#### Scenario: Stacked change
- **WHEN** `vcs.enabled` is on, the checkout has active `002-b`, and `<vcs.worktreeRoot>/<repo>/.stacked/002-b` holds active `002-b` with `.run/approved`
- **THEN** `changeTrees` ends with a tree rooted at that directory whose `stackedFolder` is `002-b` and which has no `worktreeFolder`, and `listChanges` and `findChange` for `2` return `002-b` from that tree only

#### Scenario: Stacked folder with a worktree
- **WHEN** a stacked directory `002-b` exists and a worktree on `osq/002-b` holds `002-b` with `.run/approved`
- **THEN** `changeTrees` returns no stacked tree for `002-b`, and `listChanges` returns `002-b` from the worktree only

#### Scenario: Worktree without its change
- **WHEN** a stacked directory `002-b` exists and a worktree on `osq/002-b` holds no `002-b` in its changes, archive, or rejected directory
- **THEN** `changeTrees` returns no tree for that worktree and ends with the stacked tree for `002-b`, and `findChange` for `2` returns `002-b` from the stacked tree

#### Scenario: Worktree with an unapproved copy
- **WHEN** a worktree on `osq/002-b` holds `002-b` in its changes directory without `.run/approved`, and the checkout has active `002-b`
- **THEN** `changeTrees` returns no tree for that worktree, and `listChanges` returns `002-b` from the checkout

#### Scenario: Archived or rejected in its worktree
- **WHEN** a worktree on `osq/001-a` holds `001-a` only in its archive directory, and another on `osq/003-c` holds `003-c` only in its rejected directory
- **THEN** `changeTrees` returns a tree for each, and `listChanges` returns `001-a` as archived and `003-c` as rejected from those trees

#### Scenario: Stacked directory with the flag off
- **WHEN** `vcs.enabled` is off and a stacked directory exists
- **THEN** `changeTrees` returns exactly one tree

#### Scenario: Landed with its worktree kept
- **WHEN** `vcs.enabled` is on, the checkout's archive holds `001-a` after a hand landing, and the kept worktree on `osq/001-a` also holds `001-a` in its archive
- **THEN** `changeTrees` still returns the worktree's tree, and `listChanges` returns `001-a` once, as archived, from the checkout

#### Scenario: Rejected in both
- **WHEN** the checkout's rejected directory and a kept worktree on `osq/003-c` both hold `003-c`
- **THEN** `listChanges` returns `003-c` once, as rejected, from the checkout

### Requirement: Change location readers
The watcher loop, the baseline search, status and its next step, inbox, show,
the queue and its report detail, report and recent disclosures, the web data
and events, doctor and its price check, and the lifecycle commands `approve`,
`retry`, `reject`, and `verified` SHALL find change folders through the
change locations module. Outside it, only `layout.ts`, `foundation/new.ts`,
`spec/migrate.ts`, `spec/linter.ts`, `cli/lint.ts`, `cli/plan.ts`, and
`watcher/archiver.ts` SHALL call `getChangesDir` or `getArchiveDir`.

#### Scenario: A reader lists changes on its own
- **WHEN** any other file under `src/` calls `getChangesDir` or `getArchiveDir`
- **THEN** the structural test fails and names the file

#### Scenario: Landed change counted once
- **WHEN** a change archived in its worktree has been squashed onto the default branch by hand and committed, and the worktree is kept
- **THEN** `osq queue` shows its item as landed without an ambiguity error, and `osq status`, bare `osq --json`, `osq inbox --json`, and `osq report --json` each count the change once

### Requirement: Running change in status
`osq status` SHALL print `  worktree: <path>` under a change that runs in a
worktree, directly below its heading line. While a task of that change is
running, it SHALL print, below the worktree line,
`  warning: a task is running in this worktree; do not edit it until the task ends`.
`osq status` SHALL NOT read or compare a folder of the same name in the
checkout, and SHALL print no warning about one: approval removes the
checkout's copy, and a folder an older approval left there is not the change.

#### Scenario: Worktree path
- **WHEN** `osq status` runs with `vcs.enabled` and a change approved into a worktree
- **THEN** the change is listed once, as approved, followed by `  worktree: ` and the worktree path

#### Scenario: Edited checkout copy
- **WHEN** the checkout holds a folder named like that change, and a task file in it differs from the worktree's copy
- **THEN** status prints no warning about the checkout, and lists the change once, from its worktree

#### Scenario: Untouched checkout copy
- **WHEN** the checkout holds no folder named like that change
- **THEN** status prints no warning about the checkout

#### Scenario: Task running in the worktree
- **WHEN** a task of a change in a worktree holds a live lock in `.run/running/`
- **THEN** status prints the running-task warning directly below the worktree line, and prints no such warning once the lock is gone

### Requirement: Dispatch items
`readDispatchItems(projectRoot, config)` SHALL derive, on every call and
without writing anything, the items that need a human, and a
`watcherIdle` flag. It SHALL read active changes and their next steps from
`getStatusOverview`. Each item SHALL carry its kind, the change's id, folder
name, title, and folder path, the task number and title when there is one,
and the commands osq already has for it. The items SHALL be in numeric change
order, then task order. The kinds are:

- `approval`: an active change whose next step is `ready-for-approval`,
  with commands `osq approve <id>` and `osq show <id>`.
- `halt`: one per dead or regressed task, with commands
  `osq retry <id> <n>` and `osq show <id>`; and one per change-level
  regression, with commands `osq retry <id> change`,
  `osq reject <id> --reason <text>`, and `osq show <id>`. A change whose
  derived state has `steering` SHALL instead have exactly one `halt` item,
  naming its first trigger's task when the target is a task, carrying that
  trigger as `steering`, with commands `osq plan <id>` and `osq show <id>`.
- `land`: with `vcs.enabled` and `GitVcs`, one per change archived in an
  osq worktree whose `readDependencyState` is `archived`, with commands
  `osq land <id>` and `osq show <id>`. Such a change whose derived state has
  `steering` SHALL instead have the one `halt` item a change with `steering`
  has, with no task. With `vcs.enabled` off and `GitVcs`,
  one per folder in the project root's archive directory that `Vcs` status
  lists as untracked or modified, itself or any path under it, with command
  `osq show <id>`. Under `NoVcs` there SHALL be no land items.

`watcherIdle` SHALL be true when no active change's next step is `running`.

#### Scenario: Each kind
- **WHEN** a project has an unapproved change ready for approval, an approved change with a dead task, and an archived change with `### After landing` steps and a `check` command
- **THEN** the items are an `approval` and a `halt` for that task, each with its commands, and there is no item for the archived change

#### Scenario: Unplanned draft
- **WHEN** an unapproved change still has the planning sentinel verify
- **THEN** it yields no item

#### Scenario: Items follow state
- **WHEN** the dead task's marker is removed and the approval is written
- **THEN** the next call has neither the halt nor the approval item

#### Scenario: Change regression
- **WHEN** an approved change has `.run/regressed/change.md` with `reason: worktree_dirty`
- **THEN** there is one `halt` item with no task and the `osq retry <id> change` command

#### Scenario: Uncommitted archive with the flag off
- **WHEN** `vcs.enabled` is off, the project is a git repository, and an archived folder is untracked
- **THEN** there is one `land` item for it, and none once the folder is committed

#### Scenario: Archived on its branch
- **WHEN** `vcs.enabled` is on and a change has archived in its worktree and not landed
- **THEN** there is one `land` item for it with the command `osq land <id>`, and none after `git merge --squash` and a commit put its archive on the default branch

#### Scenario: No git
- **WHEN** the project is not a git repository
- **THEN** there are no `land` items

#### Scenario: Watcher idle
- **WHEN** no approved change has work left, and then an approved change has a pending task
- **THEN** `watcherIdle` is true first and false second

#### Scenario: Steering halt
- **WHEN** an approved change has a `verify_red` change regression and a blocked task 2
- **THEN** there is exactly one `halt` item for it, with no task, `steering` of trigger `regression`, and the commands `osq plan <id>` and `osq show <id>`

#### Scenario: Archived change that needs steering
- **WHEN** `vcs.enabled` is on and `osq land <id>` recorded a `sync_conflict` stop on an archived change's branch
- **THEN** there is no `land` item for it and exactly one `halt` item, with no task, `steering` of trigger `conflict`, and the commands `osq plan <id>` and `osq show <id>`

### Requirement: Dispatch order
`orderDispatchItems(projectRoot, config, dispatch, firstSeen)` SHALL return
the items with a `weight` and a `reason` each, in dispatch order.
`firstSeen` SHALL map `dispatchIdentity` values to dates and default to an
empty map. An item's weight SHALL be one plus the number of active changes,
in any tree, whose `depends_on` reaches the item's change directly or
through other active changes. Ids SHALL match folders as `matchesFolder`
does, and a cycle SHALL count each change once. The order SHALL be:

1. When `watcherIdle` is true, `approval` and `halt` items first.
2. Then higher weight first.
3. Then items with a first-seen time before items without one, and the
   earlier first-seen time first.
4. Then lower change id, then lower task number, with a change-level item
   before its task items.

The reason SHALL join, with `; `, `watcher idle; this gives it work` when
rule 1 applies to the item and
`holds up <weight - 1> change` or `holds up <weight - 1> changes` when the
weight is above one. When neither applies, it SHALL be
`waiting since <YYYY-MM-DD HH:MM>`, the item's first-seen time in local
time, when the item has one, and `in change order` otherwise.
The same files SHALL always give the same order.

`readDispatch(projectRoot, config, home)` and
`readDispatchQueue(projectRoot, config, home)` SHALL pass
`firstSeenTimes` of `readWaitLog(projectRoot, home)`, or an empty map when
there is no log, with `home` defaulting to `os.homedir()`.

#### Scenario: Weight orders
- **WHEN** an approval item's change has three active changes depending on it, one of them through another, and another approval item's change has none
- **THEN** the first item has weight 4 and reason `holds up 3 changes` and comes first

#### Scenario: Idle watcher
- **WHEN** `watcherIdle` is true and there is a heavy `land` item and a light `halt` item
- **THEN** the `halt` item comes first with reason `watcher idle; this gives it work`

#### Scenario: Equal items
- **WHEN** two items have the same kind group and weight
- **THEN** the lower change id comes first with reason `in change order`

#### Scenario: Dependency cycle
- **WHEN** two active changes depend on each other
- **THEN** each has weight 2

#### Scenario: First seen breaks ties
- **WHEN** two approval items have the same weight, and the wait log under the home has the higher change id first seen earlier
- **THEN** `readDispatch` with that home lists the higher change id first with reason `waiting since <YYYY-MM-DD HH:MM>` for its first-seen time

#### Scenario: Logged before unlogged
- **WHEN** only the higher change id of two equal approval items has a first-seen time
- **THEN** it comes first, and the other item's reason is `in change order`

### Requirement: Dispatch cards
`readDispatchCard(projectRoot, config, item)` SHALL return the card data
for one item:

- `approval`: the approval digest from `buildApprovalDigest`.
- `halt`: for a task, the task number and title, the dead or regressed
  reason, the number of `started` events in `.run/events/<n>.jsonl` as the
  attempt count, the last `limits.cardOutputLines` lines of the marker body,
  and the path of `.run/dead/<n>.patch` relative to the project root
  when that file exists. For a change-level regression, the reason and
  the last `limits.cardOutputLines` lines of `.run/regressed/change.md`'s
  body.
- `land`: the proposal's goal, one outcome line per task as
  `osq message` writes it, with `vcs.enabled` the message
  `buildSquashMessage` builds, or its refusal message when it refuses, the
  proposal's `check` command or null, and its `### After landing` steps,
  empty when it has none. `osq inbox` SHALL print the check as a `check:`
  line and the steps as an `after landing:` block after the squash message,
  and neither when it is null or empty.

The marker lines come from files osq already writes with paths relative
to the project root, and the card SHALL NOT add an absolute path.

#### Scenario: Approval card
- **WHEN** the card is read for an approval item
- **THEN** it holds the digest's goal, capabilities, decisions, and tasks with their scopes

#### Scenario: Halt card
- **WHEN** a task died with `verify_red` after two attempts and its marker body holds verify output
- **THEN** the card has attempt count 2, reason `verify_red`, the last lines of that output, and no string that contains the project root

#### Scenario: Halt card with a patch
- **WHEN** the dead task's change left `.run/dead/<n>.patch`
- **THEN** the card names that patch by its relative path

#### Scenario: Land card
- **WHEN** a change archived in its worktree with `vcs.enabled`
- **THEN** the card holds the goal, one outcome line per task, and the squash message with `Osq-Change` among its trailers

#### Scenario: Verify card
- **WHEN** a change with a `check` command and `### After landing` steps has archived in its worktree with `vcs.enabled`
- **THEN** its land card holds the check command and the steps, and `osq inbox` prints them after the squash message

### Requirement: Inbox sound
`createInboxSound(projectRoot, config, deps)` SHALL return an object with
`notify(now: Date): void`, which plays one sound for a batch of new inbox
items. `deps` SHALL hold `platform`, `path` (the `PATH` value), `spawn`,
`bell`, `warn`, and `exists`, each defaulting to the real one, so tests make no
sound. It SHALL resolve the sound from `config.inbox.sound`:

- `off`: `notify` does nothing.
- `bell`: `notify` calls `bell`, which writes `\u0007` to stdout by default.
- `default`: the file `sounds/inbox.wav` under the package root.
- any other value: that path resolved against the project root.

For a file that does not exist, it SHALL print
`osq inbox: inbox.sound: <path> does not exist; using the bell` to stderr
once, through `deps.warn`, and `notify` SHALL call `bell`. It SHALL pick the player once: on
`darwin`, `afplay`; on `linux`, the first of `pw-play`, `paplay`, and
`aplay`; each only when an executable file of that name is in a `PATH`
directory. With no player, `notify` SHALL call `bell`. With a player,
`notify` SHALL spawn it with the file as its one argument, ignore its
output, not wait for it, and call `bell` when the spawn emits an error.

`notify` SHALL do nothing when `now`, in local time, falls in
`inbox.quietHours`: from the start time, inclusive, to the end time,
exclusive, across midnight when the start is later than the end. It SHALL
do nothing when it played less than `inbox.soundWindowSeconds` before
`now`. Nothing under `src/watcher/` or `src/harness/` SHALL import this
module.

#### Scenario: Linux player order
- **WHEN** the platform is `linux` and `PATH` holds executable `paplay` and `aplay` but no `pw-play`
- **THEN** `notify` spawns `paplay` with the package's `sounds/inbox.wav`

#### Scenario: macOS player
- **WHEN** the platform is `darwin` and `PATH` holds executable `afplay`
- **THEN** `notify` spawns `afplay` with the sound file

#### Scenario: No player
- **WHEN** no player is in `PATH`
- **THEN** `notify` calls `bell` and spawns nothing

#### Scenario: Spawn error
- **WHEN** the spawned player emits an error
- **THEN** `bell` is called

#### Scenario: Bell and off
- **WHEN** `inbox.sound` is `bell`, and then `off`
- **THEN** `notify` calls `bell` without spawning, and then does nothing

#### Scenario: Own sound file
- **WHEN** `inbox.sound` is `sounds/ping.wav` and that file exists under the project root
- **THEN** `notify` spawns the player with that file's absolute path

#### Scenario: Missing sound file
- **WHEN** `inbox.sound` names a file that does not exist
- **THEN** `createInboxSound` warns `osq inbox: inbox.sound: <path> does not exist; using the bell` once, and `notify` calls `bell` without spawning

#### Scenario: Quiet hours across midnight
- **WHEN** `inbox.quietHours` is `22:00-07:00` and `notify` runs at 23:30, 06:59, and 07:00 local time
- **THEN** only the 07:00 call plays

#### Scenario: One sound per window
- **WHEN** `inbox.soundWindowSeconds` is 5 and `notify` runs at 0, 3, and 6 seconds
- **THEN** it plays at 0 and 6 seconds only

#### Scenario: Watcher stays silent
- **WHEN** every source file under `src/watcher/` and `src/harness/` is read
- **THEN** none imports `inbox-sound` or `dispatch-follow`

### Requirement: Inbox sound file
`scripts/make-inbox-sound.mjs [out]` SHALL write a short two-tone chime as a
mono 16-bit PCM WAV file, to `out` when given and to `sounds/inbox.wav`
otherwise, computing every sample itself so the sound is original. The same
script SHALL write the same bytes every time. `sounds/inbox.wav` SHALL be
that output, at most 4096 bytes. `package.json`'s `files` SHALL include
`sounds`, so the published package holds `sounds/inbox.wav`.

#### Scenario: Regenerated file matches
- **WHEN** the script writes to a temporary path
- **THEN** the bytes equal `sounds/inbox.wav`

#### Scenario: Small WAV
- **WHEN** `sounds/inbox.wav` is read
- **THEN** it starts with `RIFF` and `WAVE`, declares one channel and 16 bits per sample, and is at most 4096 bytes

#### Scenario: Shipped
- **WHEN** `package.json` is read
- **THEN** its `files` include `sounds`

### Requirement: Dispatch follow
`followDispatch(projectRoot, config, options)` SHALL print what
`formatDispatchText` prints for the current items, then
`Waiting for new items (Ctrl-C to stop).`, and then watch the change trees
through `createInvalidationHub`, with `inbox.eventDebounceMs` as its
debounce and the injectable `watch` and `schedule` from `options`. After
each batch, it SHALL derive the items again with `readDispatchItems` and
`orderDispatchItems` and print, in order, one line per item whose kind,
change folder, and task number were not among the previous derivation's
items: `<HH:MM> + ` in local time from `options.now`, then
`formatDispatchItemSummary`'s text. It SHALL then print one line per
previous item that is no longer there, `<HH:MM> - ` and the same text as
it was last derived. When at least one `+` line printed, it SHALL call
`options.sound.notify(now)` once; a `-` line alone SHALL make no sound. Items present at start SHALL
make no sound, and an item that went away and came back SHALL count as new.

It SHALL also derive every `inbox.pollSeconds`, through `options.every`,
a repeating timer seam that defaults to `setInterval` and returns a handle
with `cancel()`. Derivations SHALL run one at a time; a batch or poll that
arrives during one SHALL cause one more derivation after it. After each derivation, it SHALL read the
trees again through `options.trees`, which defaults to `changeTrees`, and
when their `treeWatchPaths` differ from the watched paths, it SHALL close the
hub, open a new one over the new trees, and derive once more. A derivation
that throws SHALL print `osq inbox: <message>` to stderr and keep
following. When `options.signal` aborts, it SHALL close the hub, cancel
the poll timer, and resolve. It SHALL write nothing to the project.

#### Scenario: New halt
- **WHEN** following starts with one approval item, then a task dies and the watcher fires
- **THEN** one `<HH:MM> + halt ...` line prints and `notify` is called once

#### Scenario: Start makes no sound
- **WHEN** following starts with two items and the watcher fires with no state change
- **THEN** no `+` line prints and `notify` is never called

#### Scenario: Item goes away
- **WHEN** following starts with a halt item, then its dead marker is removed and the watcher fires
- **THEN** one `<HH:MM> - halt ...` line prints and `notify` is never called

#### Scenario: Poll finds an item
- **WHEN** a task dies with no watcher event and the poll timer fires
- **THEN** its `+` line prints and `notify` is called once

#### Scenario: Two items in one batch
- **WHEN** two new items appear before one batch
- **THEN** two `+` lines print in dispatch order and `notify` is called once

#### Scenario: Item comes back
- **WHEN** a dead task's marker is removed, the watcher fires, then the marker returns and the watcher fires
- **THEN** the second derivation prints the halt item again and calls `notify`

#### Scenario: Empty inbox waits
- **WHEN** following starts on a project with no items
- **THEN** it prints `Nothing needs you.` and the waiting line, and keeps running until the signal aborts

#### Scenario: New tree
- **WHEN** `options.trees` returns a second tree after the first derivation
- **THEN** the loop opens a new watcher over the new paths, closes the old one, and derives once more

### Requirement: Dispatch watch
`watchDispatch(projectRoot, config, options, onItems)` SHALL derive the
ordered dispatch items with `readDispatchItems` and `orderDispatchItems`,
with `firstSeenTimes` of `readWaitLog(projectRoot, options.home)`,
after each `createInvalidationHub` batch and every `inbox.pollSeconds`
through `options.every`, one derivation at a time, with a batch or poll
during one causing one more after it. When it starts, it SHALL resolve the
tree record path once with `treeRecordPath(projectRoot, config)` and pass it
as `recordPath` to every hub it opens, so an osq git write that changes the
trees fires a batch. After each derivation it SHALL call
`onItems(items, at, idle)` with the items, the clock time the derivation
started, and the dispatch's `watcherIdle`, then read the trees again through
`options.trees`, and when their `treeWatchPaths` differ from the watched
paths, close the hub, open a new one, and derive once more. A derivation
that throws SHALL call `options.stderr` with `osq inbox: <message>` and keep
watching. It SHALL take the same `watch`, `schedule`, `every`, `trees`,
`now`, and `stderr` seams as `followDispatch`, and `home`, defaulting to
`os.homedir()`, and return `{ close(): Promise<void> }`, which closes the
hub and cancels the poll. It SHALL derive once as soon as it starts.
`followDispatch` SHALL be built on it and print what it printed before.

#### Scenario: Batch derives
- **WHEN** the fake watcher fires after a task dies
- **THEN** `onItems` receives items that include the new halt item

#### Scenario: Poll derives
- **WHEN** the manual poll timer fires with no watcher event
- **THEN** `onItems` is called again

#### Scenario: Close
- **WHEN** `close()` resolves
- **THEN** the fake watcher is closed, the poll is cancelled, and `onItems` is not called again

#### Scenario: Follow unchanged
- **WHEN** `tests/inbox-follow.test.ts` runs
- **THEN** every test passes unchanged

#### Scenario: Idle and first seen
- **WHEN** the watcher has no runnable change and the wait log under `options.home` has the higher of two equal approval items first seen earlier
- **THEN** `onItems` gets `idle` true and the higher change id first

#### Scenario: Tree record watched
- **WHEN** `watchDispatch` starts with `vcs.enabled` on a temporary repository's checkout
- **THEN** the fake watcher is given `<checkout>/.git/osq-trees.jsonl` among its paths

#### Scenario: Tree record fires
- **WHEN** the fake watcher fires on the tree record path and the manual poll timer never fires
- **THEN** `onItems` is called again and `options.trees` is read again

### Requirement: Card keys
`cardKeys(item)` SHALL map each of the item's commands to keys, in the
item's command order:

- `osq approve <id>`: `a`.
- `osq plan <id>`: `p`.
- `osq retry <id> <target>`: `r`.
- `osq reject <id> --reason <text>`: `x`, which asks `Reason: `; its
  arguments are `reject <id> --reason` and the answer.
- `osq show <id>`: `s`.

Each key SHALL carry its label (the command, or the command with
`--reason <text>` for reject) and its argument list without the leading
`osq`. A command that does not start with `osq `, or whose verb is not in
this list, SHALL be returned among `manual` commands, unchanged.

`formatCardScreen(total, item, card, keys)` SHALL return `Needs you (<total>):`,
then the card as `osq inbox` prints it up to but not including `Actions:`,
then `Keys:` with one `  <key>  <label>` line per key followed by
`  n  skip` and `  q  quit`, then, when there are manual commands,
`Run yourself:` with one `  <command>` line each. `dispatch-text.ts` SHALL
export `formatDispatchCardBody(item, card)`, the card lines before
`Actions:`, and `osq inbox` SHALL print what it printed before.

#### Scenario: Approval keys
- **WHEN** `cardKeys` runs on an approval item
- **THEN** it returns `a` with arguments `approve <id>` and `s` with `show <id>`, and no manual commands

#### Scenario: Change halt keys
- **WHEN** `cardKeys` runs on a change-level halt item
- **THEN** it returns `r`, `x` asking `Reason: `, and `s`

#### Scenario: Verify keys
- **WHEN** `cardKeys` runs on an item whose commands are `osq check 012`, `osq verified 012 --passed|--failed`, and `osq show 012`
- **THEN** it returns only `s`, and both other commands are manual

#### Scenario: Land in a worktree
- **WHEN** `cardKeys` runs on a land item archived in a worktree
- **THEN** `osq land <id>` is a manual command and `s` is the only key

#### Scenario: Screen
- **WHEN** `formatCardScreen` formats an approval item's card
- **THEN** it holds `Needs you (<n>):`, the card body without `Actions:`, and `Keys:` with `a`, `s`, `n`, and `q` lines

#### Scenario: Steering keys
- **WHEN** `cardKeys` runs on a halt item of a change that needs steering
- **THEN** it returns `p` with arguments `plan <id>` and `s` with `show <id>`, and no manual commands

### Requirement: Card session
`runCardSession(projectRoot, config, options)` SHALL run until the reviewer
quits. `options` SHALL hold `input` (`key(): Promise<string | null>` and
`line(question): Promise<string | null>`), `launch(args): Promise<number>`,
`sound`, `stdout`, `stderr`, `now`, `signal`, `recorder`, and the watch
seams of `watchDispatch`, `home` among them. The session SHALL keep at most
one pending `key()` read.

- It SHALL derive the ordered items with the first-seen times of the wait
  log under `options.home`, put the items skipped in this session after the
  rest in the order they were skipped, and print `formatCardScreen` for the
  first item with its card from `readDispatchCard`.
- A key from `cardKeys` SHALL print `── <label> ──`, await `launch` with its
  arguments, print `── exit <code> ──`, and derive again. The reject key
  SHALL first ask `Reason: ` through `input.line`; an empty or null answer
  SHALL show the same card without launching.
- After a launch, when the item's kind, change folder, and task number are
  gone, the next first item's card SHALL show; when it is still there, its
  card SHALL show again, read afresh.
- `n` SHALL move the item behind the others for the rest of the session and
  show the next card. A skipped item that goes away SHALL leave the list.
- `q`, `\u0003`, a null key, or `signal` aborting SHALL end the session.
  Any other key SHALL be ignored.
- With no items, it SHALL print
  `Nothing needs you. Waiting for new items (q to quit).`, watch with
  `watchDispatch`, and on the first derivation with items close the watch,
  call `sound.notify(at)` once, and show the first card. `q` while waiting
  SHALL end the session.
- It SHALL never call `sound.notify` while a card is shown. It SHALL write
  nothing to the project itself; only launched commands write there. It
  SHALL record through `options.recorder` as "Wait recording" says.

#### Scenario: Approve and move on
- **WHEN** the inbox holds an approval item and a halt item, the key `a` is pressed, and the recording launcher approves the change
- **THEN** the launcher got `approve <id>`, the separators print around it, and the halt item's card shows next

#### Scenario: Item still there
- **WHEN** the launcher returns 1 and changes nothing
- **THEN** `── exit 1 ──` prints and the same card shows again

#### Scenario: Reject asks for a reason
- **WHEN** `x` is pressed on a change-level halt and the reason is `wrong approach`
- **THEN** the launcher got `reject <id> --reason` and `wrong approach` as separate arguments

#### Scenario: Skip
- **WHEN** `n` is pressed on the first of two items
- **THEN** the second item's card shows, and after `n` again the first shows

#### Scenario: Empty then an item arrives
- **WHEN** the session starts with no items, then a task dies and the fake watcher fires
- **THEN** the waiting line prints, `notify` is called once, and the halt card shows

#### Scenario: No sound on an open card
- **WHEN** a card is shown and a new item appears before the next key
- **THEN** `notify` is never called and the new item takes its place in the order after the key

#### Scenario: Quit
- **WHEN** `q` is pressed on a card, or while waiting
- **THEN** the session resolves without launching anything

### Requirement: Inbox wait log
`resolveWaitLogPath(projectRoot, home)` SHALL return
`<home>/.osq/inbox/<hash>.jsonl`, where `<hash>` is the SHA-256 hex of the
project root's real path, as `resolveLastLookPath` computes it. The log
SHALL hold one JSON object per line, each with `type`, `at` (an ISO
timestamp), and `session` (a string), and by type:

- `start`: `mode`, `cards` or `follow`.
- `seen`: `item`, `idle`, and `unobserved`.
- `opened`: `item` and `idle`.
- `gone`: `item`, `idle`, and `unobserved`.
- `top`: `item` or null, and `idle`.
- `stop`: nothing more.

`item` SHALL be `{ kind, change, task }`, with the change folder and the
task number, or null for a change-level item. `idle` SHALL be the dispatch's
`watcherIdle` when the record was written. `dispatchIdentity(item)` SHALL
join the kind, the change folder, and the task number (empty when there is
none) with `\u0000`, for dispatch items and log items alike.

`readWaitLog(projectRoot, home)` SHALL return the records in file order,
leaving out any line that does not parse as JSON or lacks a known `type`, a
string `at`, or a string `session`. It SHALL return null when the file does
not exist.

`waitEpisodes(records)` SHALL fold the records in order. A `seen` SHALL open
an episode for its identity when none is open. An `opened` SHALL set the open
episode's opened time and session when they are unset. A `gone` SHALL close
the open episode. Any other `seen`, `opened`, or `gone` SHALL be ignored.
Each episode SHALL carry its item; its seen time, session, `idle`, and
`unobserved`; its opened time and session, or null; and its gone time,
session, `idle`, and `unobserved`, or null while open.

`firstSeenTimes(records)` SHALL map the identity of every open episode to
its seen time.

#### Scenario: Path
- **WHEN** `resolveWaitLogPath` runs for a project root and for a symlink to it, with home `/h`
- **THEN** both return the same `/h/.osq/inbox/<64 hex characters>.jsonl`

#### Scenario: Episodes
- **WHEN** the records are a `seen` for halt 002 task 1, a second `seen` for it from another session, an `opened`, a `gone`, and then another `seen` for it
- **THEN** there are two episodes: the first closed, with its opened time, and the second open

#### Scenario: First seen
- **WHEN** the log holds an open episode for halt 002 task 1 and a closed one for approval 001
- **THEN** `firstSeenTimes` holds only the halt's identity, with its seen time

#### Scenario: Unreadable lines
- **WHEN** the log holds a line that is not JSON and a record without `type` between two good records
- **THEN** `readWaitLog` returns the two good records

#### Scenario: No log
- **WHEN** the project has no wait log under the home
- **THEN** `readWaitLog` returns null

### Requirement: Inbox wait recorder
`createWaitRecorder(projectRoot, mode, options)` SHALL return
`{ observe(items, idle, at), opened(item, idle, at), stop(at) }`, where
`mode` is `cards` or `follow` and `options` holds `home` and `stderr`. Each
method SHALL resolve once its records are appended to
`resolveWaitLogPath(projectRoot, options.home)`, creating the directory when
it is missing, and appends SHALL happen in call order. Every record SHALL
carry the session id: the process id and the first `observe`'s time in
milliseconds, joined with `-`.

- The first `observe` SHALL append `start` with `mode`, then read the log
  and append a `gone` with `unobserved: true` for every open episode whose
  identity is not among `items`, and a `seen` with `unobserved: true` for
  every item with no open episode.
- A later `observe` SHALL append a `seen` with `unobserved: false` for every
  item that was not among the previous `observe`'s items, then a `gone` with
  `unobserved: false` for every previous item no longer among `items`.
- Every `observe` SHALL then append `top` with the first item, or null, and
  `idle`, when that pair differs from the last `top` this recorder appended.
- `opened` SHALL append `opened`. `stop` SHALL append `stop` when `start`
  was appended, and nothing otherwise.
- Every record an `observe` appends SHALL carry its `at` and `idle`.
- A failed append SHALL call `options.stderr` with
  `osq inbox: wait log: <message>` once per recorder, and no method SHALL
  reject.

#### Scenario: First observe
- **WHEN** the log holds an open episode for an item that is gone, and the first `observe` gets one new approval item
- **THEN** it appends `start`, a `gone` for the old item and a `seen` for the approval, both with `unobserved: true`, and a `top` naming the approval

#### Scenario: Later observe
- **WHEN** a second `observe` gets a halt item in place of the approval
- **THEN** it appends a `seen` for the halt and a `gone` for the approval, both with `unobserved: false`, and a `top` naming the halt

#### Scenario: Same top
- **WHEN** a third `observe` gets the same items and the same `idle`
- **THEN** it appends nothing

#### Scenario: Stop without start
- **WHEN** `stop` is called before any `observe`
- **THEN** no log file exists

#### Scenario: Unwritable home
- **WHEN** the home is a regular file and `observe` is called twice
- **THEN** both calls resolve and `stderr` got one `osq inbox: wait log: ` line

### Requirement: Wait recording
`runCardSession` and `followDispatch` SHALL take an optional `recorder`,
with the methods `createWaitRecorder` returns, and record nothing without
one.

- The card session SHALL call `recorder.observe(items, idle, at)` after
  every derivation, its own and the watch's, with the ordered items after
  the set-aside ones are moved behind, the dispatch's `watcherIdle`, and the
  time the derivation started from `options.now`. It SHALL call
  `recorder.opened(item, idle, at)` each time it prints a card, and
  `recorder.stop(at)` when it ends.
- `followDispatch` SHALL call `recorder.observe` with the items it prints
  at start and after every derivation, and `recorder.stop(at)` when
  `signal` aborts.

#### Scenario: Approve recorded
- **WHEN** a card session with a recorder under a temporary home starts on an approval item and a halt item, `a` approves the change, and `q` quits
- **THEN** the log holds, in order, `start`, a `seen` for each item, `top` for the approval, `opened` for the approval, `gone` for the approval, `top` for the halt, `opened` for the halt, and `stop`

#### Scenario: Follow recorded
- **WHEN** `followDispatch` with a recorder starts on an empty inbox, a task dies, the fake watcher fires, and the signal aborts
- **THEN** the log holds `start`, `top` with a null item, a `seen` for the halt with `unobserved: false`, `top` for the halt, and `stop`

#### Scenario: No recorder
- **WHEN** a card session runs without a recorder
- **THEN** nothing is written under the home

### Requirement: Last sync in status
For a change that runs in a worktree, `getStatusOverview` SHALL read the
change folder's `.run/events/change.jsonl` and carry its last `synced` event in
that change's `worktrees` entry as `lastSync`, holding the event's
`timestamp` and its data's `defaultBranch` and `commits`. When the file's last
`sync_stopped` event comes after its last `synced` event, or there is no
`synced` event, it SHALL also carry that event as `lastSyncStop`, holding its
`timestamp` and its data's `reason` and `message`. It SHALL skip lines that do
not parse, and leave out each field whose event does not exist.

`osq status` SHALL print `  last sync: <timestamp>, <n> commits from <default
branch>`, with `commit` when `<n>` is 1, then `  sync stopped: <timestamp>
(<reason>); run osq sync <id> again once it is fixed` when `lastSyncStop` is
set, then the first line of the stop's message on the next line, indented four
spaces. These lines go below the change's worktree line and its warnings and
above its `next:` line. A change without either field SHALL print no such
line.

#### Scenario: Last of several syncs
- **WHEN** a change in a worktree has two `synced` events, the second at `2026-09-29T10:00:00.000Z` with `defaultBranch` `main` and `commits` 1
- **THEN** status prints `  last sync: 2026-09-29T10:00:00.000Z, 1 commit from main` once, directly above the change's `next:` line

#### Scenario: Never synced
- **WHEN** a change in a worktree has no `synced` or `sync_stopped` event
- **THEN** status prints no `last sync:` or `sync stopped:` line, and the overview's `worktrees` entry has neither `lastSync` nor `lastSyncStop`

#### Scenario: Broken line
- **WHEN** the change's `.run/events/change.jsonl` holds a line that is not JSON before a `synced` event
- **THEN** status prints the last sync from that event

#### Scenario: Stopped after the last sync
- **WHEN** a change has a `synced` event, then a `sync_stopped` event at `2026-09-29T11:00:00.000Z` with reason `sync_conflict` and a message naming `src/app.txt`
- **THEN** status prints the `last sync:` line, then `  sync stopped: 2026-09-29T11:00:00.000Z (sync_conflict); run osq sync <id> again once it is fixed`, then the message's first line indented four spaces

#### Scenario: Stop cleared by a later sync
- **WHEN** a change has a `sync_stopped` event followed by a `synced` event
- **THEN** status prints only the `last sync:` line, and the overview has no `lastSyncStop`

### Requirement: Show after-landing notes
For an active or archived change whose proposal has `### After landing` steps,
`osq show <id>` SHALL print `After landing:` after the `Verification:`
section's place, then each line of the steps indented by two spaces, and
`--json` SHALL carry the steps' text as `afterLanding`. A change without such
steps SHALL have neither.

#### Scenario: After-landing notes
- **WHEN** `osq show 012` runs on an archived change whose `### After landing` reads `- Tell support the export moved.`
- **THEN** it prints `After landing:` followed by `  - Tell support the export moved.`, and `--json` carries that text as `afterLanding`

### Requirement: Steering triggers
A change needs steering when one of a fixed list of triggers is active. The
list SHALL be exactly these, and adding a trigger SHALL be a change to this
requirement:

- `stuck`: a task whose active `.run/dead/<n>.md` has `stuck: true`.
- `blocked`: a task whose active `.run/dead/<n>.md` has `reason: blocked` or
  `reason: entry_missing`.
- `regression`: a task with an active `.run/regressed/<n>.md`, whatever its
  reason, except a `scope_regression` marker with `verification_passed: true`,
  or an active `.run/regressed/change.md` whose reason is `verify_red`,
  `verify_path_missing`, or `sync_verify_red`.

A task's `scope_regression` marker whose recorded verify passed is no trigger:
the task's own verify still holds, so `osq retry <id> <n>` recertifies it in
place and no planner is needed.
- `conflict`: an active `.run/regressed/change.md` whose reason is
  `sync_conflict`.
- `requirement_changed`: an active `.run/regressed/change.md` whose reason is
  `requirement_changed`.

The last two, and a `regression` whose reason is `sync_verify_red`, are the
default-branch triggers: the watcher's sync writes their marker for an active
change, and `osq land` commits it for an archived one. `isDefaultBranchTrigger(trigger)`
in `src/core/status/steering.ts` SHALL be true for exactly these.

`deriveSteering(snapshot)` in `src/core/status/steering.ts` SHALL return,
without reading anything beyond the `ChangeFolderSnapshot`, one
`{ target, trigger, reason }` per active trigger of an approved change, active
or archived, where
`target` is `change` or the task number and `reason` is the marker's `reason`.
The change-level trigger SHALL come first, then tasks in numeric order. An
unapproved change, a dead task with a done marker, and a change-level
regression with any other reason, such as `worktree_dirty` or `sync_failed`,
SHALL yield none. `deriveSpecState` SHALL set `steering` to that list on the
derived state only when it is not empty. `describeTrigger(trigger)` SHALL
render `task <n> <trigger> (<reason>)`, or `change <trigger> (<reason>)` for
the change target.

#### Scenario: Stuck task
- **WHEN** an approved change's task 2 has an active dead marker with `reason: verify_red` and `stuck: true`
- **THEN** `deriveSteering` returns `{ target: "2", trigger: "stuck", reason: "verify_red" }` and the derived state carries it as `steering`

#### Scenario: Blocked task
- **WHEN** a task's active dead marker has `reason: blocked`
- **THEN** it is a `blocked` trigger

#### Scenario: Missing entry file
- **WHEN** an approved change's task 2 has an active dead marker with `reason: entry_missing`
- **THEN** `deriveSteering` returns `{ target: "2", trigger: "blocked", reason: "entry_missing" }` and `describeTrigger` renders `task 2 blocked (entry_missing)`

#### Scenario: Archive regression
- **WHEN** `.run/regressed/change.md` has `reason: verify_red`
- **THEN** it is a `regression` trigger with target `change`, listed before any task trigger

#### Scenario: Not a trigger
- **WHEN** a task's active dead marker has `reason: verify_red` without `stuck`, and `.run/regressed/change.md` has `reason: worktree_dirty`
- **THEN** `deriveSteering` returns no trigger and the derived state has no `steering` key

#### Scenario: Default-branch triggers
- **WHEN** `.run/regressed/change.md` has `reason: sync_conflict`, then `reason: requirement_changed`, then `reason: sync_verify_red`
- **THEN** `deriveSteering` returns a `conflict`, a `requirement_changed`, and a `regression` trigger with target `change`, and `isDefaultBranchTrigger` is true for each

#### Scenario: Run trigger is not a default-branch trigger
- **WHEN** `.run/regressed/change.md` has `reason: verify_red`
- **THEN** `isDefaultBranchTrigger` is false for its `regression` trigger

#### Scenario: Archived change
- **WHEN** an archived folder in an osq worktree has `.run/approved` and `.run/regressed/change.md` with `reason: sync_conflict`
- **THEN** its derived state carries the `conflict` trigger as `steering`

#### Scenario: Passing scope regression
- **WHEN** an approved change's task 3 has an active `.run/regressed/3.md` with `reason: scope_regression` and `verification_passed: true`, and task 4 has none
- **THEN** `deriveSteering` returns no trigger and the derived state has no `steering` key

#### Scenario: Failing scope regression
- **WHEN** an approved change's task 3 has an active `.run/regressed/3.md` with `reason: scope_regression` and `verification_passed: false`
- **THEN** `deriveSteering` returns `{ target: "3", trigger: "regression", reason: "scope_regression" }`

### Requirement: Steering inbox items
A change whose derived state has `steering` SHALL have exactly one needs-you
item and at most one dispatch item. The needs-you item SHALL be the halt item
of its first trigger's target (`change-regressed` for `change`, else
`task-dead` or `task-regressed` for that task), with command `osq plan <id>`
and `steering: { trigger, reason }` from that trigger; for a `blocked` trigger
it SHALL also carry `blocked: { need }` as "Blocked inbox items" says. Every
other halt item of that change SHALL be left out. Its text row SHALL be
`<row> — needs steering: <trigger> (<reason>) — osq plan <id>`, where `<row>`
is the task row for a task target and `  <id>: <title>` for the change target,
and a blocked trigger adds `: <need>` after `(<reason>)`, with whitespace in the
need collapsed to single spaces. When the item has no task, no `autoSteer`,
and steering trigger `regression` with reason `sync_verify_red`, the row SHALL
end `— osq plan <id>, or osq retry <id> change if the red verify came from
outside the change` instead. In `osq inbox`, the item's card SHALL print
`  needs steering: <describeTrigger>` on the line after `  why:`.

#### Scenario: One item for a change with two triggers
- **WHEN** an approved change has a `verify_red` change regression and a stuck task 2
- **THEN** `osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "regression", reason: "verify_red" }` and command `osq plan <id>`, and no item for task 2

#### Scenario: Stuck task row
- **WHEN** task 1 of change 002, titled `First dead`, is stuck with reason `verify_red`
- **THEN** its text row is `  002: <title> — task 1: First dead — needs steering: stuck (verify_red) — osq plan 002`

#### Scenario: Steering card
- **WHEN** `osq inbox` prints the card of a change whose task 3 is blocked
- **THEN** the card's line after `  why:` is `  needs steering: task 3 blocked (blocked)`

#### Scenario: Red verify after sync row
- **WHEN** change 001, titled `Order flow`, archived in its worktree and `osq land 001` stopped with `sync_verify_red`
- **THEN** `osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "regression", reason: "sync_verify_red" }` and command `osq plan 001`, and its text row is `  001: Order flow — needs steering: regression (sync_verify_red) — osq plan 001, or osq retry 001 change if the red verify came from outside the change`

### Requirement: Archived change that needs steering
`findSteeringChange(projectRoot, config, id)` in
`src/core/status/steering-change.ts` SHALL return the active change
`findChange` finds for the id; else the archived change in an osq worktree
whose folder name the id matches, as `matchesFolder` does, and whose derived
state has `steering`; else null. `listArchivedSteering(projectRoot, config)`
SHALL return, in numeric order, every archived change in an osq worktree whose
derived state has `steering`, each with its derived state. Both SHALL derive
state in the change's own tree and write nothing.

`readInbox` SHALL add to the needs-you group, for each change
`listArchivedSteering` returns, one `change-regressed` item with no task,
command `osq plan <id>`, and `steering` from its first trigger, so its text row
is the change row of "Steering inbox items".

#### Scenario: Archived change found for steering
- **WHEN** change 002 archived in its worktree with a recorded `sync_conflict` stop, and change 003 archived in its worktree with none
- **THEN** `findSteeringChange` returns 002's archived folder for `002` and null for `003`, and `listArchivedSteering` returns only 002

#### Scenario: Inbox row for an archived change
- **WHEN** change 002, titled `Orders`, archived in its worktree with a recorded `sync_conflict` stop
- **THEN** `osq --json` holds one needs-you item for it, a `change-regressed` item with `steering: { trigger: "conflict", reason: "sync_conflict" }` and command `osq plan 002`, and its text row is `  002: Orders — needs steering: conflict (sync_conflict) — osq plan 002`

### Requirement: Queue report shares the report's reads
The queue report's archive time SHALL come from the first valid `archived`
event in the change's `change.jsonl`, read through the report's shared event
reader, so a report run that already read that stream does not read it again.

#### Scenario: Archived queue item inside a report run
- **WHEN** `osq report` lists a queue item whose change is archived
- **THEN** that change's `change.jsonl` is read once in the run, and the item's archive time is the first valid `archived` event's timestamp

### Requirement: Change snapshots share the report's reads
A change folder snapshot SHALL read its task files, and the queue scan SHALL
read each change's `brief.md`, through the report's shared change-file reads,
so one `osq report` run reads each of those files once however many times it
scans the queue or reads a change's state. Outside a report run, each SHALL
read from disk as before: a task file that cannot be read fails the snapshot,
and a missing or unreadable brief leaves the change out of the queue scan.

#### Scenario: Queue scanned several times in one report run
- **WHEN** one `osq report` run scans the queue four times over archived changes whose briefs name queue items
- **THEN** each `brief.md` is read once, and each change's task files are read once

### Requirement: Change detail model
`SpecDetails` SHALL be built by model modules that read the change folder and
rendered by modules that read no files, with `src/core/status/show.ts` a
facade of re-exports. From both `getSpecDetails` and
`getSpecDetailsFromFolder` it SHALL carry the proposal's Surface, Decisions
and Before approval text as `surface`, `decisions` and `beforeApproval`,
empty when absent, and as `digest` the `buildApprovalDigest` digest for a
change without `.run/approved`, else null.

#### Scenario: Unapproved change carries its approve view
- **WHEN** `getSpecDetails` reads an unapproved change whose proposal has a Surface line, a Decisions line and a Before approval step
- **THEN** `surface`, `decisions` and `beforeApproval` hold those texts and `digest` equals `buildApprovalDigest` for the folder

#### Scenario: Approved change has no digest
- **WHEN** `getSpecDetails` or `getSpecDetailsFromFolder` reads a change with `.run/approved`
- **THEN** `digest` is null and the three proposal fields still hold the proposal's text

#### Scenario: Renderer reads no files
- **WHEN** the show renderer modules are inspected
- **THEN** none imports `node:fs` or `node:fs/promises`, and `show.ts` defines no function of its own

### Requirement: Show output from the model
`formatShowText` SHALL print the change detail followed, when the model has a
digest, by the digest and flag lines `osq approve` prints. `formatShowJson`
SHALL print the model as JSON without `surface`, `decisions` and
`beforeApproval` and with `digest` as its last key. `osq show` and
`osq show --json` SHALL print through them and print what they printed
before. The show modules SHALL pass the source-line and function budgets
without allow-list or grandfather entries.

#### Scenario: Output is unchanged
- **WHEN** `osq show <id> --json` runs on an unapproved change
- **THEN** the JSON has no `surface`, `decisions` or `beforeApproval` key and `digest` is its last key

#### Scenario: Text keeps the digest last
- **WHEN** `osq show <id>` runs on an unapproved change
- **THEN** the output ends with the same digest and flag lines `osq approve` would print

### Requirement: Validation in show
For an archived change whose timeline holds a `validator_ran` event,
`SpecDetails` SHALL carry `validation`, the data of the latest such event,
built by `buildValidation` in `src/core/status/show-model-validation.ts` from
the timeline. `osq show` SHALL print it after the task section, rendered by
`src/core/status/show-validation-lines.ts`:

- a blank line, then the headline. A `not_run` event prints
  `Validation: not run (<reason>)`. Any other run prints
  `Validation: <outcome> by <harness>/<model> in <duration>s`, with the
  duration rounded to whole seconds, and a validated run adds
  `, <scenarios> scenarios judged, <n> findings`
- for a validated run, one line per finding:
  `  - <capability>: <requirement> / <scenario>: <words>. <detail>`, where
  the words are `no code meets it`, `no test covers it`, or
  `its test passes without the change`
- when `restored` is not empty, `  Restored: <path>, <path>`

`osq show --json` SHALL carry `validation` before `digest`. A change without
a `validator_ran` event SHALL have no `validation`, and its text and JSON
SHALL be unchanged.

#### Scenario: Findings shown
- **WHEN** archived change 042's `change.jsonl` holds a validated `validator_ran` event by `claude/claude-opus-5-5` taking 61.4 seconds, judging 3 scenarios, with one `no_test` finding for `pricing: Volume discount / Ten or more` detailed `Only the five-item tier is tested.`
- **THEN** `osq show 042` prints `Validation: validated by claude/claude-opus-5-5 in 61s, 3 scenarios judged, 1 findings` and `  - pricing: Volume discount / Ten or more: no test covers it. Only the five-item tier is tested.` after the task section

#### Scenario: Run that never started shown
- **WHEN** an archived change's latest `validator_ran` event has outcome `not_run` with reason `no_base`
- **THEN** `osq show` prints `Validation: not run (no_base)` and no finding lines

#### Scenario: No validator event
- **WHEN** an archived change has no `validator_ran` event
- **THEN** `osq show` prints no `Validation:` line and `osq show --json` has no `validation` key

### Requirement: Land view model
`readLandView(projectRoot, details, config)` in
`src/core/status/show-land-model.ts` SHALL return null unless
`details.location` is `archived`, and otherwise a `LandView` built only from
files and refs osq already writes. It SHALL write nothing.

`gates` SHALL list the gate runs of the archive: of the events in
`details.timeline` at or before the last `archived` event's timestamp, for
each numbered task stream in task order the last `verify_ran` event without a
`phase` (kind `task`), then the last `change` stream `verify_ran` whose
command is the proposal's `verify` (kind `verify`), then, when the proposal
declares `check:`, the last whose command is that check (kind `check`), then
the last `validator_ran` (kind `validator`). A gate SHALL carry its command
(`<harness>/<model>` for the validator), its outcome (`passed` for exit code
0, `failed` otherwise, and the validator's own outcome), its exit code, its
recorded `duration` in seconds, its timestamp, and for the validator the
number of findings. A change without an `archived` event SHALL have no gates.

`capabilities` SHALL be the `capabilities` of `readArchivedChange` for the
change. `disclosures` SHALL hold, from `readChangeDisclosures`, each task with
a `## Deviated` or `## Outside scope` section and those two texts. `halt`
SHALL be the change-level `.run/regressed/change.md` marker's `reason` and
body, null without one; `lastSync` and `lastSyncStop` SHALL be what
`readLastSync` reads, null when absent.

With git off, `landed`, `defaultBranch`, `mainCommits` and `diff` SHALL be
null. Otherwise `defaultBranch` SHALL be the port's default branch and
`landed` SHALL be true exactly when `readDependencyState` says `landed`.
`mainCommits` SHALL be `countCommits(osq/<folder>, <default branch>)` for a
change that has not landed and whose `osq/<folder>` branch exists, else null.
`diff` SHALL be `diffStat(<default branch>, osq/<folder>,
[<openspec root>])` when the branch exists, else null. No value SHALL be
estimated.

#### Scenario: Default branch moved after archive
- **WHEN** an archived change's `osq/` branch is two commits behind the default branch
- **THEN** `landed` is false and `mainCommits` is 2

#### Scenario: Landed change
- **WHEN** the default branch holds the change's archive folder
- **THEN** `landed` is true and `mainCommits` is null

#### Scenario: Gates at archive
- **WHEN** an archived change's task 1 stream holds a `pre_spawn` `verify_ran` and two later `verify_ran` events, and `change.jsonl` holds two `verify_ran` events of the proposal's verify, a `validator_ran` with one finding, `archived`, then a sync's `verify_ran`
- **THEN** `gates` holds task 1's last pre-archive run, the second proposal verify, and the validator with 1 finding, and no gate after `archived`

#### Scenario: Active change
- **WHEN** `readLandView` is given an active or rejected change
- **THEN** it returns null

#### Scenario: Git off
- **WHEN** the project has no git
- **THEN** `landed`, `defaultBranch`, `mainCommits` and `diff` are null and `gates`, `capabilities` and `disclosures` are still read

### Requirement: Land in show
For an archived change `SpecDetails` SHALL carry `land`, the `readLandView`
result, so `osq show --json` carries it before `digest`. `osq show` SHALL
print it after the change detail, rendered by
`src/core/status/show-land-lines.ts`, which reads no files:

- a blank line, then the headline: `Land: landed`; `Land: git is off`;
  `Land: not landed; <branch> has <n> new commits since archive, so osq land
  will sync and verify again`; `Land: not landed; <branch> has not moved since
  archive`; or `Land: not landed; branch osq/<folder> not found`, with
  `commit` for one commit
- `  Gates at archive:`, then one line per gate:
  `    <name>: <outcome> in <s>s (<command>)`, where `<name>` is `task <n>`,
  `verify`, `check` or `validator`, `<s>` is the duration rounded to whole
  seconds, a failed gate adds ` exit <code>` after its outcome, and the
  validator adds `, <n> findings`; or `  Gates at archive: none recorded`
- `  Diff: <files> files, +<added> -<removed>` when `diff` is set
- `  Spec changes:`, then `    <capability>: <a> added, <m> modified, <r>
  removed, <n> renamed` per capability, when there is any
- `  Disclosures: task <n> deviated, task <n> outside scope` naming each
  section present, when there is any
- `  Halted: <reason>: <first line of the message>` when `halt` is set, and
  `  Sync stopped: <reason>: <first line of the message>` when `lastSyncStop`
  is set

An active or rejected change SHALL have no `land` and print no `Land:` line.

#### Scenario: Show prints the land summary
- **WHEN** `osq show` runs on an archived change whose branch is 2 commits behind `main`
- **THEN** it prints `Land: not landed; main has 2 new commits since archive, so osq land will sync and verify again` and a `Gates at archive:` line

#### Scenario: Active change unchanged
- **WHEN** `osq show` runs on an active change
- **THEN** it prints no `Land:` line and `--json` has no `land` key

### Requirement: Watcher line
`formatWatcherLine` in `src/core/status/watcher-line.ts` SHALL render the
watch state that `readWatchState` returns as one line:

| Live `service.json` | Live `watcher.json` | Line |
|---|---|---|
| yes | yes | `Watcher: running in the background, osq v<version> (<commit>), pid <service pid>` |
| yes | no | `Watcher: restarting in the background, pid <service pid>` |
| no | yes | `Watcher: running in a terminal, osq v<version> (<commit>), pid <watcher pid>` |
| no | no | `Watcher: not running — osq watch --background` |

When the live `watcher.json` has a `waiting` reason, the line SHALL end with
`, waiting: <reason>`. Text output of `osq` SHALL print the inbox text, then
this line. `osq status` SHALL print its overview, an empty line, this line,
and then `Log: <log path>` when `watch.log` exists. `osq --json` SHALL print
the inbox object unchanged, without the line. Neither command SHALL write a
watch record.

#### Scenario: Background service with its build
- **WHEN** `service.json` names live pid 4100 and `watcher.json` names a live pid with version `0.2.4`, commit `f532410` and `waiting` null
- **THEN** the line is `Watcher: running in the background, osq v0.2.4 (f532410), pid 4100`

#### Scenario: Waiting for a build
- **WHEN** the live `watcher.json` has `waiting` set to `a new osq build is being written`
- **THEN** the line ends with `, waiting: a new osq build is being written`

#### Scenario: Nothing running
- **WHEN** neither record is live
- **THEN** `osq` ends its text with `Watcher: not running — osq watch --background`, and `osq --json` prints an object whose only keys are `needsYou`, `running` and `landed`

#### Scenario: Status shows the log
- **WHEN** `osq status` runs with a live service and an existing `watch.log`
- **THEN** its last two lines are the watcher line and `Log: <absolute path of watch.log>`

### Requirement: Landed next step reads the default branch
For an archived change that needs no steering, when `vcs.enabled` is true and
the version-control port is git, `readNextStep` SHALL return `landed` only when
`readDependencyState` reads the change's folder as `landed`, and `archived`
for any other state. Without `vcs.enabled`, or without git, it SHALL return
`landed` and read nothing from git.

#### Scenario: Archived change the default branch does not hold
- **WHEN** with `vcs.enabled`, change 007 archived in its worktree on branch `osq/007-pricing`, and `main` does not hold `openspec/changes/archive/007-pricing`
- **THEN** its next step is `archived` with command `osq land 007` and detail `not landed`

#### Scenario: Archived change the default branch holds
- **WHEN** with `vcs.enabled`, `main` holds `openspec/changes/archive/007-pricing` after `osq/007-pricing` merged into it
- **THEN** its next step is `landed` with a null command

#### Scenario: Archived change without version control
- **WHEN** `vcs.enabled` is not set and the project is a git repository whose default branch does not hold archived change 007
- **THEN** its next step is `landed` with a null command

### Requirement: Changes waiting to land in status
With `vcs.enabled`, `getStatusOverview` SHALL hold, in numeric order, each
`findLandCandidates` change whose `readNextStep` state is `archived` as
`notLanded: [{ id, folderName, title }]`, with the proposal title or the
folder name. It SHALL omit an empty `notLanded`, and without `vcs.enabled`
call neither function. `osq status` SHALL print, after `Archived specs: <n>`,
`Not landed:` and one `  <id>: <title> — osq land <id>` line per entry.

#### Scenario: Archived changes that have not landed
- **WHEN** with `vcs.enabled`, changes 007 `Pricing` and 009 `Billing` archived in their worktrees, `main` holds neither, and change 008 archived and merged into `main`
- **THEN** `osq status` prints `Not landed:`, then `  007: Pricing — osq land 007`, then `  009: Billing — osq land 009`, directly after `Archived specs:`, and no line for 008

#### Scenario: Every archived change landed
- **WHEN** with `vcs.enabled`, every archived change is held by `main`
- **THEN** the overview has no `notLanded` key and `osq status` prints no `Not landed:` line

#### Scenario: Not landed needs steering first
- **WHEN** with `vcs.enabled`, change 007 archived in its worktree, `main` does not hold it, and `osq land 007` recorded a `sync_conflict` stop on its branch
- **THEN** `osq status` prints no `Not landed:` line for 007

### Requirement: Failed after-land command in status and inbox
When the project's `after-land.json`, as version-control "Land runs the
after-land command" writes it, names a change, `readInbox` SHALL add one
needs-you item `{ kind: 'after-land-failed', change: { id, title }, task:
null, command: 'osq land <id>' }`, with the title from the change's proposal or
else its folder name, sorted with the other items by id. `formatInboxText`
SHALL render it as `  <id>: <title> — after-land command failed — osq land
<id>`. `osq status` SHALL print `After-land command failed for <id>: <command>
— osq land <id>` after its watcher line. Without the file, both SHALL print
what they print today. Both SHALL read the file through the injectable home
they already take.

#### Scenario: Failed after-land command waiting
- **WHEN** `after-land.json` names `007-pricing` with command `pnpm build`, and change 007 is titled `Pricing`
- **THEN** `osq --json` holds one needs-you item `{ kind: "after-land-failed", change: { id: "007", title: "Pricing" }, task: null, command: "osq land 007" }`, its text row is `  007: Pricing — after-land command failed — osq land 007`, and `osq status` prints `After-land command failed for 007: pnpm build — osq land 007`

#### Scenario: No failure recorded
- **WHEN** no `after-land.json` exists
- **THEN** the inbox has no `after-land-failed` item and `osq status` prints no `After-land command failed` line

### Requirement: Runs after in show
`readRunsAfter(projectRoot, config, folderPath)` in
`src/core/status/show-runs-after.ts` SHALL return the changes an active
change runs after, as `{ folder, capabilities }`, where `capabilities` is the
overlap's capabilities, or null for a declared `depends_on` entry. An entry
whose awaited entry carries `reapproved: true` SHALL carry
`reapproved: true` too, and every other entry no `reapproved` key. With
`vcs.enabled` and `GitVcs` selected, it SHALL give, for a folder without
`.run/approved`, what `awaitedForApproval` returns, and for a folder with
it, what `awaitedDependencies` returns. Otherwise it SHALL give an empty
list. `projectRoot` is the checkout's project root, never a worktree's.

`osq show <id>` for an active change SHALL set `runsAfter` in the details when
that list is not empty, and leave it out otherwise, so `osq show --json`
carries it only then. The text output SHALL then print
`Runs after: <entries>` right after the `Depends on:` line, the entries
joined with `, `, each `<folder> (depends_on)` or
`<folder> (also writes <capabilities joined with ", ">)`, and
`<folder> (also writes <capabilities joined with ", ">; approved again since)`
for an entry with `reapproved`. Archived and rejected changes SHALL carry no
`runsAfter`.

#### Scenario: Show a change that runs after another
- **WHEN** `osq show` runs for the change below, in a temporary repository where `001-a`, which writes `orders`, is approved into a worktree
- **THEN** it prints the line below after `Depends on:`, or none:

| Change | Line |
|---|---|
| draft `002-b` writing `orders` | `Runs after: 001-a (also writes orders)` |
| `002-b` writing `orders`, approved and stacked | `Runs after: 001-a (also writes orders)` |
| draft `002-b` writing `billing` with `depends_on: ["001"]` | `Runs after: 001-a (depends_on)` |
| draft `002-b` writing only `billing` | none |

#### Scenario: Runs after in show JSON
- **WHEN** `osq show 002 --json` runs for the stacked `002-b` that overlaps `001-a` on `orders`, and again after `001-a` has landed
- **THEN** the first output's `runsAfter` is `[{ "folder": "001-a", "capabilities": ["orders"] }]`, and the second has no `runsAfter` key

#### Scenario: Show an overlap approved again since
- **WHEN** in a temporary repository `001-a`, which writes `orders`, is approved into a worktree, `002-b`, writing `orders`, is approved and stacked, and then `001-a`'s approved hash changes, and `osq show 002` runs with and without `--json`
- **THEN** the text prints `Runs after: 001-a (also writes orders; approved again since)` after `Depends on:`, and the JSON's `runsAfter` is `[{ "folder": "001-a", "capabilities": ["orders"], "reapproved": true }]`

### Requirement: Validator failing in status and inbox
`readValidatorFailing(projectRoot, config)` in
`src/core/status/validator-failing.ts` SHALL read the `validator_ran` events
of every archived change that `listChanges` finds, leave out `not_run` ones,
and order the rest by event timestamp. When the latest has outcome `failed`,
`timed_out` or `unreadable`, it SHALL return
`{ change: <folder name>, outcome, runs, error }`: `change` and `outcome` are
the latest run's, `runs` counts the latest runs in a row with one of those
outcomes, and `error` is the first non-blank line of the latest run's
`output`, trimmed, or its outcome when the output is absent or blank.
Otherwise it SHALL return null, so one `validated` run clears it. It SHALL
write nothing, and the archive SHALL never wait on it.

When it returns a value, `readInbox` SHALL add one needs-you item
`{ kind: 'validator-failing', change: { id, title }, task: null, command: 'osq show <id>', validatorFailing: { outcome, runs, error } }`
for that change, with the title from the change's proposal or else its folder
name, sorted with the other items by id. `formatInboxText` SHALL render it as
`  <id>: <title> — validator <outcome> <runs>× in a row: <error> — osq show <id>`.
`osq status` SHALL print
`Validator <outcome> <runs>× in a row, last on <id>: <error> — osq show <id>`
after its watcher line, its `Log:` line and its after-land line. When it
returns null, both SHALL print what they print today.

#### Scenario: Validator failing
- **WHEN** archived changes `001-a` titled `A` and `002-b` titled `B` each hold one `validator_ran` event, in time order, as in the row
- **THEN** the inbox and `osq status` show what the row says:

| `001-a` run | `002-b` run | needs-you item | `osq status` line |
| --- | --- | --- | --- |
| `failed`, output `[claude-code:unrecognized_model] {"model":"claude-opus-5-5"}\n\nClaude Code result: success` | the same | `{ kind: "validator-failing", change: { id: "002", title: "B" }, task: null, command: "osq show 002", validatorFailing: { outcome: "failed", runs: 2, error: "[claude-code:unrecognized_model] {\"model\":\"claude-opus-5-5\"}" } }`, text `  002: B — validator failed 2× in a row: [claude-code:unrecognized_model] {"model":"claude-opus-5-5"} — osq show 002` | `Validator failed 2× in a row, last on 002: [claude-code:unrecognized_model] {"model":"claude-opus-5-5"} — osq show 002` |
| `validated` | `timed_out`, no output | `validatorFailing: { outcome: "timed_out", runs: 1, error: "timed_out" }` for `002` | `Validator timed_out 1× in a row, last on 002: timed_out — osq show 002` |
| `failed`, output `boom` | `not_run` | `validatorFailing: { outcome: "failed", runs: 1, error: "boom" }` for `001` | `Validator failed 1× in a row, last on 001: boom — osq show 001` |
| `failed`, output `boom` | `validated` | none | none |

#### Scenario: No validator runs
- **WHEN** no archived change holds a `validator_ran` event
- **THEN** the inbox has no `validator-failing` item and `osq status` prints no `Validator` line

### Requirement: Revised plan from the automatic planner
For a change whose derived state has `steering` and for which
`currentAutoSteer` returns a record, this requirement SHALL take precedence
over "Steering inbox items", "Dispatch items", "Next step commands" and "Next
step detail and format" wherever they give `osq plan <id>`. Without such a
record, every item, card and next step SHALL be exactly as those requirements
say.

With outcome `ready`:

- The change's needs-you item SHALL have command `osq approve <id>` and
  `autoSteer: { outcome: "ready", changed }`, and keep its `steering`. Its
  text row SHALL be `<row> — revised plan ready after <trigger> (<reason>):
  changed <changed joined by ", "> — osq approve <id>`, with `<row>` as
  "Steering inbox items" defines it.
- Its one dispatch `halt` item SHALL carry the record as `autoSteer` and the
  commands `osq approve <id>`, `osq plan <id>` and `osq show <id>`, in that
  order, so `osq inbox` maps `a` to the approval and the dashboard's change
  view offers the `approve` action.
- `readNextStep` SHALL return state `dead`, command `osq approve <id>`, and
  detail `revised plan ready`.

With any other outcome, the item SHALL keep command `osq plan <id>`, carry
`autoSteer: { outcome, changed }`, and its text row SHALL put
` — automatic planner <outcome>` just before ` — osq plan <id>`. The next step
SHALL stay as "Next step commands" says.

In `osq inbox`, the card of a halt item with `autoSteer` SHALL print
`  automatic planner: <outcome>` on the line after `  needs steering:`, with
`, changed <changed joined by ", ">` appended when `changed` is not empty.

#### Scenario: Ready plan in the inbox
- **WHEN** change 001, titled `Order Flow`, has task 2, titled `Second task`, dead with `reason: blocked`, and a current `ready` record with `changed` `["tasks/2.md"]`
- **THEN** `readInbox` holds one needs-you item for 001, a `task-dead` item with command `osq approve 001`, `steering: { trigger: "blocked", reason: "blocked" }` and `autoSteer: { outcome: "ready", changed: ["tasks/2.md"] }`, and its text row is `  001: Order Flow — task 2: Second task — revised plan ready after blocked (blocked): changed tasks/2.md — osq approve 001`

#### Scenario: Ready plan offers approve
- **WHEN** change 001 has that current `ready` record
- **THEN** `readDispatchItems` gives one `halt` item for 001 with the commands `osq approve 001`, `osq plan 001`, `osq show 001`, `getWebActions` for 001 lists an `approve` action with command `osq approve 001`, and `formatNextStep` renders `dead (revised plan ready) — osq approve 001`

#### Scenario: Ready plan card
- **WHEN** `formatDispatchCardBody` renders the halt item of change 001 with that current `ready` record
- **THEN** the line after `  needs steering: task 2 blocked (blocked)` is `  automatic planner: ready, changed tasks/2.md`

#### Scenario: Automatic planner left lint red
- **WHEN** change 001's task 2 is dead with `reason: blocked`, its result file's `## Blocked` section is `Needs src/three.txt`, and the current record has outcome `lint_red` and `changed` `["tasks/2.md"]`
- **THEN** its needs-you item has command `osq plan 001` and `autoSteer: { outcome: "lint_red", changed: ["tasks/2.md"] }`, its text row is `  001: Order Flow — task 2: Second task — needs steering: blocked (blocked): Needs src/three.txt — automatic planner lint_red — osq plan 001`, and its dispatch commands are `osq plan 001` and `osq show 001`

#### Scenario: Record for an earlier trigger
- **WHEN** change 001's `.run/auto-steer.md` holds a `ready` record whose key does not match its current triggers
- **THEN** its needs-you item has command `osq plan 001` and no `autoSteer`, and its next step is `dead` with command `osq plan 001` and detail `needs steering`

### Requirement: Paused task in the inbox
`readInbox` SHALL add one running item for each approved active change whose
`readActivePause` returns a pause naming one of its task numbers. The item is
`{ change: { id, title }, task: { number, title }, pausedUntil, command }`,
where `pausedUntil` is the pause's `until` and `command` is `osq show <id>`.
These items SHALL be sorted with the live running items by numeric change and
task order. `formatInboxText` SHALL render one as
`  <id>: <title> — task <n>: <task title> — paused until <time> — osq show <id>`,
with `<time>` from `formatPauseUntil`. A pause whose `until` has passed SHALL add
no item.

#### Scenario: Paused task
- **WHEN** approved change `007` titled `Pricing` has pending task 2 titled `Prices`, and its `.run/paused.md` holds task `2` until `2099-01-01T09:30:00.000Z`
- **THEN** `osq --json` holds the running item `{ change: { id: "007", title: "Pricing" }, task: { number: "2", title: "Prices" }, pausedUntil: "2099-01-01T09:30:00.000Z", command: "osq show 007" }`, and the text row under `Running` is `  007: Pricing — task 2: Prices — paused until 2099-01-01 09:30 UTC — osq show 007`

#### Scenario: No item for a passed pause
- **WHEN** the change's `.run/paused.md` holds task `2` until `2000-01-01T00:00:00.000Z`
- **THEN** the inbox has no running item for the change

### Requirement: Planning next step
For an active change whose derived state has a planner that
`readLivePlanner(state)` returns, `readNextStep` SHALL return state
`planning`, command `osq show <id>`, and detail `since <time>`, with `<time>`
from `formatPauseUntil` of the planner's `since`. This rule SHALL come before
every other rule for an active change in "Change next step", approved or not.
`planning` SHALL be one of the `NextStepState` values, and `formatNextStep`
renders it as it renders every state. `osq show <id>` and `osq status` SHALL
print it on their next step lines.

#### Scenario: Planning format
- **WHEN** unapproved change 007 has a brief and the sentinel verify, and its `.run/plan-run.md` holds a `running` record with `at` `2026-10-14T09:30:00.000Z` and the test's own pid
- **THEN** `formatNextStep` renders `planning (since 2026-10-14 09:30 UTC) — osq show 007`, `osq show 007` prints `Next: planning (since 2026-10-14 09:30 UTC) — osq show 007`, and `osq status` prints `  next: planning (since 2026-10-14 09:30 UTC) — osq show 007` under the change

#### Scenario: Steering while planning
- **WHEN** approved change 007 has task 2 dead with `reason: blocked` and a current `.run/auto-steer.md` `running` record with the test's own pid
- **THEN** its next step is `planning` with command `osq show 007`

#### Scenario: Planner that stopped
- **WHEN** change 007's `running` record names a pid whose process has exited
- **THEN** its next step is `unplanned` with command `osq plan 007`, as without the record

### Requirement: Planner start eligibility
`canStartPlanner(next, location, config)` in
`src/core/status/plan-run-eligible.ts` SHALL be true only when `location` is
`active`, `vcs.enabled` is true, and `next.state` is `unplanned` or
`ready-for-approval`, or is `dead` with a detail that starts with
`needs steering`. It SHALL read nothing else.

#### Scenario: Who may start a planner
- **WHEN** `canStartPlanner` reads each next step and location below with `vcs.enabled` on, unless the row says otherwise
- **THEN** it returns:

| Next step | Location | Result |
|---|---|---|
| `unplanned` | `active` | true |
| `ready-for-approval` | `active` | true |
| `dead`, detail `needs steering` | `active` | true |
| `dead`, detail `revised plan ready` | `active` | false |
| `dead`, detail null | `active` | false |
| `planning` | `active` | false |
| `running` | `active` | false |
| `dead`, detail `needs steering` | `archived` | false |
| `unplanned`, `vcs.enabled` off | `active` | false |

#### Scenario: Planner start after a red verify after sync
- **WHEN** `canStartPlanner` reads a `dead` next step with detail `needs steering, or osq retry 001 change if the red verify came from outside the change`, with `vcs.enabled` on
- **THEN** it returns true for location `active` and false for `archived`

### Requirement: Queue approval record
`osq queue approve` SHALL write `<openspecRoot>/.run/queue-approval.md`. Its
frontmatter holds `approved_at`, an ISO time; `approver`, the git user as
`<name> <<email>>` or empty without one; and `items`, each queue item's slug
mapped to its hash, in queue order. The approval's hash SHALL be `sha256:`
and the hex SHA-256 of the file's text. A missing or unparsable file reads as
no approval.

#### Scenario: Item approval
- **WHEN** a queue item is checked against the queue approval
- **THEN** its approval is this

| record | item's slug in the record | approval |
| --- | --- | --- |
| none | – | `unapproved` |
| present | absent | `unapproved` |
| present | with the item's hash | `approved` |
| present | with another hash | `changed` |

### Requirement: Queue view shows the approval
Without a queue approval `osq queue` SHALL print exactly what it printed
before. With one it SHALL print
`Approved by <approver> at <approved_at> (<hash>)` right after the `Queue:`
line and end each item line with ` approved`, ` changed since approval` or
` not approved` for the item's approval.

#### Scenario: Queue view with an approval
- **WHEN** `osq queue` runs after `osq queue approve` and the second of two items was then edited
- **THEN** its second line is `Approved by <approver> at <approved_at> (<hash>)`, the first item's line ends ` approved`, and the second item's line ends ` changed since approval`

#### Scenario: Queue view without an approval
- **WHEN** `osq queue` runs with no queue approval record
- **THEN** it prints exactly what `formatQueue` returns for the projection

### Requirement: Autopilot stop record
An autopilot stop SHALL be one file, `<openspecRoot>/.run/autopilot-stop.md`.
Its frontmatter holds `reason`, `item`, `change` (the change id, absent before
the item has a change), `command` and `at`; its body is the detail, empty when
there is none. A missing or unparsable file SHALL read as no stop, and
removing a missing file SHALL succeed.

#### Scenario: Stop record round trip
- **WHEN** a stop with reason `land_stopped`, item `orders`, change `003`, command `osq land 003` and detail `exit code 1` is written and read back
- **THEN** the read stop has exactly those fields and its `at`, and after it is removed it reads as no stop

### Requirement: Autopilot change marker
A change autopilot creates SHALL hold `.run/autopilot.md`, whose frontmatter
holds `item`, `queue_approval` (the queue approval's hash) and `created_at`,
then `planner_started_at` and `approved_at` once autopilot reaches them. A
change without the marker belongs to a human, and autopilot never plans or
approves it.

#### Scenario: Marker round trip
- **WHEN** a marker with item `orders`, a queue approval hash and `created_at` is written, then `planner_started_at` is added
- **THEN** reading it gives all four fields, and `approved_at` is absent

### Requirement: Autopilot next step
For the first queue item that has not landed, osq SHALL name one next step:
`done`, `wait`, `plan-next`, `plan`, `approve`, `land`, or `stop` with a
reason and the command that resumes the queue. The table's rows are checked
in order and the first that matches wins. Another approved change means an
active, approved change that is not the item's own.

#### Scenario: Autopilot steps
- **WHEN** autopilot's next step is read in this state
- **THEN** it is this step

| state | step |
| --- | --- |
| no queue file | `done` |
| the queue file does not parse | `stop`, `queue_unreadable`, `osq queue` |
| a usage-limit pause is active | `wait` |
| every item landed | `done` |
| another approved change is active | `wait` |
| the item has no change and no recorded hash | `stop`, `not_approved`, `osq queue approve` |
| the item has no change and another recorded hash | `stop`, `changed_since_approval`, `osq queue approve` |
| the item was rejected | `stop`, `rejected`, `osq plan --next --replan` |
| the item is unplanned | `plan-next` |
| its change is unapproved and has no marker | `wait` |
| its marker has no `planner_started_at` | `plan` |
| its planner is `running` | `wait` |
| its planner is `ready` | `approve` |
| its planner is `lint_red` | `stop`, `planner_not_ready`, `osq plan <id>` |
| its planner started and no planner run is current | `wait` |
| its change is approved and its next step is `running` or `blocked` | `wait` |
| its change's next step is `dead` | `stop`, `halted`, the next step's command |
| its change is archived and not landed | `land` |

### Requirement: Autopilot stop in the inbox
With a stop record, the inbox SHALL hold one needs-you item of kind
`autopilot-stopped`, with `task` null, the record's command, and
`autopilotStopped` holding the reason, item, change id or null, and detail.
Its change SHALL be the change's id and title, or the item's slug and queue
title before the item has a change. Its text line SHALL read
`<id>: <title> — autopilot stopped: <reason>`, then `: <detail>` with
whitespace collapsed when there is a detail, then ` — <command>`.

#### Scenario: Stop with a change in the inbox
- **WHEN** the stop record holds reason `halted`, item `orders`, change `003` titled `Orders`, command `osq retry 003 1` and detail `task 1 dead`
- **THEN** the inbox holds one `autopilot-stopped` item for change `003` titled `Orders` with `autopilotStopped` `{ reason: "halted", item: "orders", change: "003", detail: "task 1 dead" }`, and its line reads `  003: Orders — autopilot stopped: halted: task 1 dead — osq retry 003 1`

#### Scenario: Stop before a change in the inbox
- **WHEN** the stop record holds reason `not_approved`, item `orders`, no change and command `osq queue approve`, and the queue item `orders` is titled `Orders are totalled`
- **THEN** the item's change is `{ id: "orders", title: "Orders are totalled" }`, its `autopilotStopped.change` is null, and its line reads `  orders: Orders are totalled — autopilot stopped: not_approved — osq queue approve`

#### Scenario: No stop in the inbox
- **WHEN** no stop record exists
- **THEN** the inbox holds no `autopilot-stopped` item

### Requirement: Autopilot stop in status
`osq status` SHALL add one line after its other lines when a stop record
exists: `Autopilot stopped at <item>`, then ` (change <id>)` when the stop
names a change, then `: <reason> — <command>`. Without one it SHALL add
nothing.

#### Scenario: Stop in status
- **WHEN** `osq status` runs with this stop record
- **THEN** its last line is this

| stop | last line |
| --- | --- |
| reason `land_stopped`, item `orders`, change `003`, command `osq land 003` | `Autopilot stopped at orders (change 003): land_stopped — osq land 003` |
| reason `not_approved`, item `orders`, no change, command `osq queue approve` | `Autopilot stopped at orders: not_approved — osq queue approve` |

### Requirement: Archived change with a failed archive commit
An archived change in an osq worktree whose `.run/regressed/change.md`
has reason `commit_failed` SHALL have, when it needs no steering, the next
step `{ state: 'dead', command: 'osq retry <id> change', detail: 'archive
commit failed' }`, so `osq show` and `osq status` print it and it is not
among the changes waiting to land. `readInbox` SHALL add, after the
archived steering items, one `change-regressed` needs-you item with no
task and the command `osq retry <id> change` for each such change, in
numeric order, so its text row is
`  <id>: <title> — change regressed — osq retry <id> change`.
`readDispatchItems` SHALL give such a change one `halt` item with no task
and the commands `osq retry <id> change` and `osq show <id>`, and no
`land` item.

#### Scenario: Failed archive commit in show and the inbox
- **WHEN** change 002, titled `Orders`, archived in its worktree, and its archived folder's `.run/regressed/change.md` has reason `commit_failed`
- **THEN** its next step formats as `dead (archive commit failed) — osq retry 002 change`, `osq --json` holds one needs-you `change-regressed` item for it with command `osq retry 002 change` and no `change-archived` item, its inbox text row is `  002: Orders — change regressed — osq retry 002 change`, and `readDispatchItems` holds one `halt` item for 002 with the commands `osq retry 002 change` and `osq show 002` and no `land` item

#### Scenario: Other archived halts unchanged
- **WHEN** change 002 archived in its worktree with a recorded `sync_conflict` stop
- **THEN** its next step command is still `osq plan 002` and its inbox row is still the steering row

### Requirement: Dead task steering
`humanSteering(state)` in `src/core/status/steering.ts` SHALL give the
triggers a human may steer an approved change by, reading only the derived
`SpecState`. When `state.steering` is not empty it SHALL return that list
unchanged. Otherwise it SHALL return one
`{ target: <task number>, trigger: "dead", reason: <deadReason or ""> }` for
each task whose status is `dead`, in task order, and an empty list when
there is none. `describeTrigger` SHALL render such a trigger as
`task <n> dead (<reason>)`.

`deriveSteering` SHALL never return a `dead` trigger, so `deriveSpecState`,
the watcher, the inbox, land and auto-steer see no change. Only `osq plan
<id>` and `osq approve <id>` read `humanSteering`, for a change in an osq
worktree.

#### Scenario: Dead task without a trigger
- **WHEN** an approved change's task 1 is done and task 2 has an active dead marker with `reason: timeout` and no `stuck`
- **THEN** `deriveSteering` returns no trigger, and `humanSteering` returns `[{ target: "2", trigger: "dead", reason: "timeout" }]`, which `describeTrigger` renders as `task 2 dead (timeout)`

#### Scenario: Run triggers win
- **WHEN** an approved change's task 1 has an active dead marker with `reason: blocked` and task 2 one with `reason: timeout`
- **THEN** `humanSteering` returns only the `blocked` trigger for task 1, the same list as `deriveSteering`

#### Scenario: Nothing died
- **WHEN** an approved change has a done task and a pending task and no marker
- **THEN** `humanSteering` returns an empty list

### Requirement: Overlap approved again in the inbox
`readOverlapReapproved(projectRoot, config)` in
`src/core/status/inbox-overlap.ts` SHALL, with `vcs.enabled` and `GitVcs`
selected, visit every change `listChanges` returns with location `active`
and `.run/approved` in its folder, counted once by folder name. For each
entry of its `awaitedDependencies` that carries `reapproved: true`, it SHALL
give one needs-you item. Otherwise it SHALL give no item, and it SHALL write
nothing.

The item SHALL be
`{ kind: 'overlap-reapproved', change: { id, title }, task: null, command: 'osq show <id>', overlapReapproved: { folder, capabilities } }`,
with the waiting change's id and title, the title from its proposal or else
its folder name, and the entry's folder and overlap. `readInbox` SHALL add
these items to the needs-you group, sorted with the other items by id.
`formatInboxText` SHALL render one as
`  <id>: <title> — waits for <folder> (also writes <capabilities joined with ", ">), approved again since — osq show <id>`.

#### Scenario: Overlap approved again in the inbox
- **WHEN** in a temporary repository `001-a`, which writes `orders`, is approved into a worktree, `002-b` titled `Two`, writing `orders`, is approved and stacked, and `001-a`'s approved hash is in the state below
- **THEN** `osq --json` and the text inbox hold what the row says:

| `001-a` | needs-you item for `002` | text row |
|---|---|---|
| approved with the hash `002-b` recorded | none | none |
| approved with another hash | `{ kind: "overlap-reapproved", change: { id: "002", title: "Two" }, task: null, command: "osq show 002", overlapReapproved: { folder: "001-a", capabilities: ["orders"] } }` | `  002: Two — waits for 001-a (also writes orders), approved again since — osq show 002` |
| landed | none | none |

### Requirement: Change halt in show
For an active change whose `.run/regressed/change.md` exists, `SpecDetails`
SHALL carry `halt: { reason, message }`, read as the land view reads its
halt: `reason` is the marker's `reason`, or null when absent or blank, and
`message` is its trimmed body. `osq show` SHALL print `Halted: <reason>:
<first line of the message>` on the line after `Next:`, with `unknown` for a
null reason, and `osq show --json` SHALL carry `halt`. An active change
without the marker, and every archived or rejected change, SHALL carry no
`halt` and print no such line; an archived change keeps its `Halted:` line in
the `Land:` section.

#### Scenario: Halted active change
- **WHEN** active change `002`'s `.run/regressed/change.md` has `reason: sync_conflict` and the body `002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files`
- **THEN** `osq show 002` prints `Halted: sync_conflict: 002-b: a trial merge with main conflicts at src/app.txt; run osq plan 002, and approving the revised plan merges main and reopens the tasks that own those files` on the line after `Next:`, and `--json` holds `halt` with that reason and message

#### Scenario: No halt line
- **WHEN** `osq show` runs on an active change without `.run/regressed/change.md`, and on an archived change with one
- **THEN** neither prints a `Halted:` line before `Location:`, and neither `--json` has a `halt` key
