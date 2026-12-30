## ADDED Requirements

### Requirement: Show notices
For a change that is active and not approved, `show` SHALL print rust-specs
"Notice lines" of its folder, read with the config's `notices`, right before
the digest's `Change:` line, and the change document's review SHALL hold
`notices`: an object with `notices`, each with `id`, `severity`, `label` and
`detail`, then `maxShown` and `unusual`. For any other change `show` prints no
notice line. `show --json` does not change.

#### Scenario: Notices of an open plan
- **WHEN** a copy of `show-project` has the notice settings `maxShown = 1`, `maxTasks = 1` and `rulePaths = ["src/beta.ts"]`, and `007-unplanned` has the one assumption `It is fast.`
- **THEN** `show` prints for `001-active` the lines `Notices:`, `  RED scope reaches osq's rules — task 3: src/beta.ts` and `  6 more: removes requirements, departs from an ADR, 3 tasks, package.json in scope, tests.modify, new capability` before its `Change:` line, and for `007-unplanned` the lines `Notices: Nothing unusual` and `  GREY 1 assumption — It is fast.`; their documents have `unusual` true and false, and the first `maxShown` 1 and the first notice `rules_path`; and `002-approved` and `011-rejected` have no notice line and a null review

## MODIFIED Requirements

### Requirement: Show text
`show` SHALL return `Output::text` holding TypeScript's `formatShowText`
for the found change and one newline, as `osq show <id>` prints it with
vcs off, with the lines of "Show notices" before the digest. Event data values print as JavaScript's `String()` prints them,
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

### Requirement: Change document
The document of a change SHALL be the one TypeScript's `getWebChange` gives for
`/api/changes/<id>`, with the same members and values, without `runsAfter`,
which a client treats as optional. Its members are:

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

### Requirement: Change document review
`review` SHALL be null unless the change is active and not approved. Then it
holds what a person reads before approving: the proposal's `goal`, `nonGoals`,
`surface`, `decisions`, `humanSteps` and `contract`, each without HTML comments
and trimmed; `digest`, the `digest` object of `show --json`, and `digestText`,
the digest's lines as `show` prints them, without the `Flag:` lines;
`notices`, as "Show notices" says; and `deltas`, one object per capability the change writes, in name order, with its
`capability` and `requirements`.

A delta's requirements come in the order added, modified, removed, renamed.
Each has `operation`, `name`, `from`, the old name of a renamed one or null,
`proposed`, the block the delta holds for an added or modified one or null, and
`living`, the block of that name, for a renamed one of its old name, in the
project's living spec, or null when there is none and for an added one.

#### Scenario: Fixture change reviews
- **WHEN** the operation is called with the row's input on a `checkout` set up as "Fixture change documents" says
- **THEN** the document, changed the same way, equals the row's golden:

| Input | Golden | What it proves |
|---|---|---|
| `1` | `active-001.json` | a review without living specs |
| `001-active` | `review-001.json` | every kind of delta requirement, a brief and a prompt |
| `007` | `unplanned-007.json` | a template proposal |
| `7` | `planned-007.json` | a planner run that ended with lint errors |
| `7` | `planning-007.json` | a planner run of a live process |
