# Spec Delta: rust-show

## ADDED Requirements

### Requirement: Show runs after
With git on, `show` SHALL say what an active change waits for: the entries of
rust-vcs "Awaited changes" once it is approved, and of "Awaited for approval"
before that. With git off, and for a change that is not active or waits for
nothing, there SHALL be no line and no member.

The text SHALL have the line `Runs after: <entries>` right after
`Depends on:`, the entries joined by `, `: `<folder> (depends_on)`, or
`<folder> (also writes <capabilities>)` with the capabilities joined by `, `
and `; approved again since` before the closing bracket when the entry is
`reapproved`. `show --json` and the change document SHALL have `runsAfter`, one
object per entry with `folder`, `capabilities`, null for a declared entry, and
`reapproved`, true, only when it is.

#### Scenario: A change that runs after another
- **WHEN** `001-a` is approved and writes `orders`, and `show`, `show --json` and the change document read `002-b` as the row says
- **THEN** all three say the same:

| `002-b` | Line | `runsAfter` |
|---|---|---|
| not approved, writes `orders` | `Runs after: 001-a (also writes orders)` | `[{"folder":"001-a","capabilities":["orders"]}]` |
| not approved, writes `billing`, depends on `001` | `Runs after: 001-a (depends_on)` | `[{"folder":"001-a","capabilities":null}]` |
| not approved, writes `billing` | none | none |
| approved, with the line `001-a sealed overlap orders`, `001-a`'s hash | `Runs after: 001-a (also writes orders)` | `[{"folder":"001-a","capabilities":["orders"]}]` |
| approved, with the line `001-a old overlap orders` | `Runs after: 001-a (also writes orders; approved again since)` | `[{"folder":"001-a","capabilities":["orders"],"reapproved":true}]` |
| archived | none | none |
| not approved, depends on `001`, git off | none | none |

## MODIFIED Requirements

### Requirement: Show text
`show` SHALL return `Output::text` holding TypeScript's `formatShowText`
for the found change and one newline, as `osq show <id>` prints it with
vcs off, with the line of
"Show runs after" below `Depends on:` and the lines of "Show notices" before the
digest. Event data values print as JavaScript's `String()` prints them,
keys in file order. The goldens in `tests/fixtures/golden/` are
TypeScript's output for `tests/fixtures/show-project`, printed by
`print-goldens.mjs.txt` beside them, which adds the notice lines TypeScript's
`osq approve` prints, changed as rust-specs "Approval notices" says, and also writes the
`.run/running/1.pid` marker of `003-running` that git does not keep.

#### Scenario: Show text equals TypeScript's
- **WHEN** a test runs `show` with the row's argument on a scratch copy of `tests/fixtures/show-project`
- **THEN** the output text equals the row's golden in `tests/fixtures/golden/`, byte for byte:

| Argument | Golden |
|---|---|
| `1` | `active-001.txt` |
| `approved` | `approved-002.txt` |
| `003` | `running-003.txt` |
| `004-dead` | `dead-004.txt` |
| `5` | `steering-005.txt` |
| `006` | `blocked-006.txt` |
| `007` | `unplanned-007.txt` |
| `10` | `archived-010.txt` |
| `openspec/changes/archive/010-archived` | `archived-010.txt` |
| `011` | `rejected-011.txt` |

#### Scenario: Show outline
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's outline equals its golden's outline, and for the arguments `5` and `006` the whole output equals the golden. The outline of a text is its lines before the line `Planning Sessions:`, without the `Verification:` and `Validation:` blocks (each heading line and the lines after it that start with a space) and without the run lines: lines that start, after their indent, with `Pre-spawn verify:`, `Retries:`, `Stuck:`, `Focused runs:`, `Mutation:`, `Survived:`, `Dependencies added:`, `Instructions changed after approval:` or `Disclosures:`

#### Scenario: Show run history
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's `Tasks:` and `Event Timeline:` sections equal its golden's, and for the arguments `approved`, `003` and `004-dead` the whole output equals the golden. A section is its heading line and the lines after it that start with a space

#### Scenario: Show approval digest
- **WHEN** a test runs `show` with each argument of "Show text equals TypeScript's" on a scratch copy of the fixture
- **THEN** the output's `Planning Sessions:` section (its heading line and the lines after it that start with a space) equals its golden's; for the arguments `1` and `007` the digest without its flag lines equals the golden's; and for the argument `011` the whole output equals the golden. The digest is the text from its line that starts with `Change: ` to the end, and its flag lines are the lines that start with `Flag: `

#### Scenario: Show digest flags
- **WHEN** a test runs `show` with the arguments `1` and `007` on a scratch copy of the fixture
- **THEN** each whole output equals its golden

#### Scenario: Show archived change
- **WHEN** a test runs `show` with the arguments `10` and `openspec/changes/archive/010-archived` on a scratch copy of the fixture
- **THEN** each whole output equals `archived-010.txt`

### Requirement: Show JSON
With `--json`, `show` SHALL return `Output::text` holding TypeScript's
`formatShowJson` for the found change and one newline, as `osq show <id>
--json` prints it: JavaScript's `JSON.stringify` of the change details with
two-space indentation. Every value is the one the text view derives for the
same change; nothing is read twice in a different way.

The document's members are, in this order, each optional member left out
when absent: `id`, `folderName`, `folderPath` (the found folder's path),
`isArchived`, `location`, `title`, `status`, `approvedHash`, `dependsOn`,
`features` (`reads`, `writes`), `goal`, `contract`, `nonGoals`, `delta`,
`tasks`, `planningSessions`, `recertifications`, `timeline`; then, for an
active or archived change, `next` (`state`, `command`, `detail`) and
`afterLanding` when the after-landing steps are not empty; then `runsAfter`, as
"Show runs after" says; then, for an archived change, `validation` when its change stream holds a
`validator_ran` event, `land`, and `verification` when its events hold a
check or verification row; and last `digest`, the approval digest of a
change without an approval seal and `null` for every other change.

- A task is `taskNumber`, `fileName`, `title`, `status`, `verify`, `scope`, `entry`, `skills`, `acceptance`, then each of `deadReason`, `deadDiagnostic`, `regressedReason`, `regressedDiagnostic` and `resultContent` that is set, then `events`.
- An event is `taskNumber`, `type`, `timestamp`, then `data` when the line holds object or array data.
- A planning session is `sessionId`, `startTime`, `harness`, `model`, `agent` when set, `exitCode`, `wallSeconds`.
- A recertification is `taskNumber`, `timestamp`, `outcome`, `differingPaths`, `attribution` (each `path`, `attribution`), `verify`, `exitCode`, `timedOut`.
- `validation` is the data of the latest `validator_ran` event of the change stream by timestamp, as the file holds it.
- `land` is `folderName`, `landed`, `defaultBranch`, `mainCommits`, `gates` (each `kind`, `task`, `command`, `outcome`, `exitCode`, `durationSeconds`, `timestamp`, `findings`), `diff` (`files`, `added`, `removed`), `capabilities` (each `name`, `added`, `modified`, `removed`, `renamed`, a rename being `from`, `to`), `disclosures` (each `task`, `deviated`, `outsideScope`), `halt` (`reason`, `message`), `lastSync` (`timestamp`, `defaultBranch`, `commits`) and `lastSyncStop` (`timestamp`, `reason`, `message`). With git off, `landed`, `defaultBranch` and `mainCommits` are `null`.
- `verification` is `checks` (each `time`, `command`, `exitCode`) and `outcomes` (each `time`, `outcome`, `note`).
- `digest` is `change`, `goal`, `tasks` (each `number`, `title`, `scopeFiles`, `testsModify`, `existingTests`), `capabilities` (each `name`, `added`, `modified`, `removed`, `creates`), `decisions` (each `number`, `rule`), `humanSteps`, `beforeApproval` and `flags` (each `id`, `label`, `excerpt`), a flag's `id` being one of `shared_file`, `sensitive_path`, `verify_without_test`, `removed_requirement`, `unknown_capability`, `verify_starts_conflict`, `adr_departure` and `adr_check_modified`.

Strings are escaped as `JSON.stringify` escapes them. A number prints as
JavaScript prints the same 64-bit float: `1.0` in a file prints `1`. Event
data and `validation` keep the file's keys in JavaScript's own-property
order: keys that are canonical array indexes first, ascending, then the
others in file order, a repeated key keeping its first place and its last
value. A task's `scenarios` are never printed, as the text view does not
print them.

The goldens in `tests/fixtures/json-golden/` are TypeScript's output,
printed by `print-json-goldens.mjs.txt` beside them, with the scratch base
folder's path replaced by `<base>`. Each case's base folder holds
`checkout`, a copy of `tests/fixtures/show-project` with `003-running`'s
`.run/running/1.pid` marker written, `home`, its HOME, and for a worktree
setup `worktree`. A test replaces its own base folder's path, as given and
with symlinks resolved, by `<base>` in the output before it compares. Git
setups match "Show land lines": `landed` commits every file on `main`;
`no branch` commits every file but `openspec/changes/archive/010-archived`
on `main` and leaves that folder untracked; `worktree <folder>, <m> moves`
commits every file but `<folder>` on `main`, adds the worktree on a new
branch `osq/<folder name>`, copies the folder there, adds the line `export
const more = 2;` to that worktree's `src/alpha.ts`, commits both on the
branch, then commits on `main` `<m>` times, the `<k>`th time adding the line
`export const move<k> = <k>;` to `src/beta.ts`; `sync stopped` runs no git
and appends the `synced` and `sync_stopped` events "Show land lines" names.
A row with `vcs.enabled` writes `osq.toml` with `[vcs]` holding `enabled =
true` and `author = "osq <osq@example.com>"` before the first commit, where
the script writes the same two keys in `osq.config.ts`.

#### Scenario: Show JSON of a change that is not archived
- **WHEN** a test runs `show` with the row's argument and `--json` on the `checkout` of a fresh base folder, with no git
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals the row's golden in `tests/fixtures/json-golden/`, byte for byte:

| Argument | Golden |
|---|---|
| `1` | `active-001.json` |
| `approved` | `approved-002.json` |
| `003` | `running-003.json` |
| `004-dead` | `dead-004.json` |
| `5` | `steering-005.json` |
| `006` | `blocked-006.json` |
| `007` | `unplanned-007.json` |
| `011` | `rejected-011.json` |

#### Scenario: Show JSON head of an archived change
- **WHEN** a test runs `show` with the argument `10`, and then `openspec/changes/archive/010-archived`, and `--json` on the `checkout` of a fresh base folder, with no git
- **THEN** the head of each output, with the base folder's path replaced by `<base>`, equals the head of `archived-010.json`, where the head of a text is its text before its first line that starts with `  "validation": `, `  "land": `, `  "verification": ` or `  "digest": `

#### Scenario: Show JSON of an archived change
- **WHEN** a test builds the row's setup in a fresh base folder, with `vcs.enabled` when the row says yes, and runs `show` with the row's argument and `--json` on its `checkout`
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals the row's golden in `tests/fixtures/json-golden/`, byte for byte:

| Setup | vcs.enabled | Argument | Golden |
|---|---|---|---|
| none | no | `10` | `archived-010.json` |
| none | no | `openspec/changes/archive/010-archived` | `archived-path-010.json` |
| landed | no | `10` | `land-landed-010.json` |
| no branch | yes | `10` | `land-no-branch-vcs-010.json` |
| worktree `openspec/changes/archive/010-archived`, 0 moves | yes | `10` | `land-unmoved-010.json` |
| worktree `openspec/changes/archive/010-archived`, 2 moves | yes | `10` | `land-two-commits-010.json` |
| sync stopped | no | `10` | `land-sync-stopped-010.json` |

#### Scenario: Show JSON of a worktree change
- **WHEN** a test builds the setup worktree `openspec/changes/002-approved`, 1 moves, in a fresh base folder with `vcs.enabled`, and runs `show 2 --json` on its `checkout`
- **THEN** the output text, with the base folder's path replaced by `<base>`, equals `worktree-002.json`, byte for byte, whose `folderPath` is `<base>/worktree/openspec/changes/002-approved`

### Requirement: Change document
The document of a change SHALL be the one TypeScript's `getWebChange` gives for
`/api/changes/<id>`, with the same members and values. Its members are:

- `folderKey`, the folder name; `id`, its leading number or null; `slug`, the
  name after that number and a hyphen; `title`, else the folder name; `state`
  and `location`, both `active`, `archived` or `rejected`.
- `planner`, `rejection` (`reason` and `timestamp`, null unless rejected), from
  rust-storage "Change document facts".
- `brief`, the text of `brief.md` below its frontmatter, or null; `goal`;
  `dependsOn`, `reads` and `writes`.
- `review`, as "Change document review" says.
- `land`, the `land` object of `show --json`, or null for a change that is not
  archived.
- `nextStep`, the `state`, `command` and `detail` of `show`'s next step, or
  null for a rejected change.
- `planHandoff`, null for a rejected change, else `text`, two lines that hand
  the change's `plan-prompt.md` to a planner, and `promptReady`, whether that
  file exists.
- `autoSteer`, always null: Rust osq does not steer on its own.
- `planRun`, null unless an active change has a `read_plan_run` record, else
  its `outcome`, `detail` and `startedAt`, the record's time only while it is
  `running`.
- `asOf`, the time of the call as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
- `tasks`, as "Change document tasks" says.
- `runsAfter`, as "Show runs after" says.

The fixtures in `tests/fixtures/document-golden/` are TypeScript's output,
printed by the script `print-document-goldens.mjs.txt` beside them with the
clock `2026-10-02T12:00:00.000Z`.

#### Scenario: Fixture change documents
- **WHEN** the operation is called with the row's input on the `checkout` of a fresh base folder that is set up as the row's case in `print-document-goldens.mjs.txt` says, with `vcs.enabled` where the case has it
- **THEN** `asOf` is a time after the goldens' clock, and with it set to that clock, the running task's elapsed seconds counted to that clock, and the base folder's path replaced by `<base>`, the document equals the row's golden:

| Input | Golden |
|---|---|
| `002` | `approved-002.json` |
| `003` | `running-003.json` |
| `004-dead` | `dead-004.json` |
| ` 5 ` | `steering-005.json` |
| `006` | `blocked-006.json` |
| `011` | `rejected-011.json` |
| `2` | `measured-002.json` |
| `2` | `worktree-002.json` |
| `10` | `archived-010.json` |
| `10` | `land-landed-010.json` |
| `10` | `land-no-branch-vcs-010.json` |
| `10` | `land-unmoved-010.json` |
| `10` | `land-two-commits-010.json` |
| `10` | `land-sync-stopped-010.json` |

#### Scenario: Change document fallbacks
- **WHEN** the operation is called on a copy of `show-project` where `001-active` has a brief of the planner `claude` and the text `Text.` and a manifest of the planner `codex`, `011-rejected` has only its `rejected.md` with the reason `From the marker` and a time, and `020-no-title` has a proposal without a title
- **THEN** the documents give the planner `codex`, the brief `Text.` and a newline, that reason and time, and the title `020-no-title`, and the rejection is null once the marker has no time
