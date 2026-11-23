## ADDED Requirements

### Requirement: Plan run record
`osq-kernel-storage` SHALL read and write a change folder's
`.run/plan-run.md` as TypeScript's `readPlanRunRecord` and
`writePlanRunRecord` do. `PlanRunRecord` SHALL be public, exported from the
crate root, derive `Debug`, `Clone`, `PartialEq` and `Eq`, and hold
`outcome: AutoSteerOutcome` from osq-core, `changed: Vec<String>`, `at:
String`, `pid: Option<u32>`, `hash: Option<String>` and `detail:
Option<String>`.

`write_plan_run(folder: &Path, record: &PlanRunRecord) -> io::Result<()>`
SHALL create `<folder>/.run/` when needed and write the file through
`write_durable`, with the bytes TypeScript's `writePlanRunRecord` writes for
the same record: `---\n`, the frontmatter keys `outcome`, `changed`, `at`,
then `pid` and `hash` only when set, as the `yaml` package's `stringify`
writes them, `---\n`, then the detail followed by `\n` unless it already
ends with one, or nothing when there is no detail.

`read_plan_run_record(folder: &Path) -> Option<PlanRunRecord>` SHALL return
`None` for a missing or unreadable file, a frontmatter that does not parse,
an `outcome` that is not one of `AutoSteerOutcome`'s values, a `changed`
that is not a list of strings, or an `at` that is not a string. `pid` and
`hash` are read when they are an integer and a string. `detail` is the body
with one trailing `\n` removed, and `None` when the body is empty or only
whitespace.

`read_plan_run(folder: &Path, proc_root: &Path) -> Option<PlanRunRecord>`
SHALL give the planner run that counts for an unapproved change, as
TypeScript's `currentPlanRun` does for one: `None` when the folder holds
`.run/approved` or no record. A `running` record counts as it is while its
`pid` is set and `<proc_root>/<pid>` exists. Otherwise it reads as `failed`,
with the record's `changed` and `at`, no `pid`, and the detail
`interrupted: the planner process stopped`, and the file is left unchanged.
Any other record counts only while its `hash` equals the text of
`change_folder_seal` for the folder, and is `None` otherwise.

#### Scenario: Plan run records match TypeScript
- **WHEN** `write_plan_run` writes each record of the TypeScript-printed fixtures, and `read_plan_run_record` reads each fixture file
- **THEN** each file it writes is byte for byte the fixture TypeScript's `writePlanRunRecord` printed for that record, and each read gives the fixture's record:

| Record |
|---|
| outcome `running`, no changed paths, at `2026-11-21T10:00:00.000Z`, pid 4242 |
| outcome `ready`, changed `proposal.md` and `tasks/1.md`, at `2026-11-21T10:30:00.000Z`, hash `sha256:ab` |
| outcome `lint_red`, changed `proposal.md`, at `2026-11-21T10:30:00.000Z`, hash `sha256:ab`, detail `- proposal.md: missing ## Surface` |
| outcome `failed`, no changed paths, at `2026-11-21T10:30:00.000Z`, detail `pi exited 1\n` |

#### Scenario: Plan run records that do not read
- **WHEN** `read_plan_run_record` reads a scratch change folder whose `.run/plan-run.md` is the row's text
- **THEN** it returns `None`:

| Text |
|---|
| no file |
| `---\noutcome: done\nchanged: []\nat: 2026-11-21T10:00:00.000Z\n---\n` |
| `---\noutcome: ready\nchanged: proposal.md\nat: 2026-11-21T10:00:00.000Z\n---\n` |
| `---\noutcome: ready\nchanged: []\n---\n` |
| `---\noutcome: [\n---\n` |

#### Scenario: The planner run that counts
- **WHEN** `read_plan_run` reads a scratch change folder holding the row's files, with a scratch proc root that holds a folder named `4242` only
- **THEN** it returns the row's result:

| Files | Result |
|---|---|
| no `.run/plan-run.md` | `None` |
| a `running` record with pid 4242 | that record |
| a `running` record with pid 4243 | outcome `failed`, the record's changed paths and at, no pid, detail `interrupted: the planner process stopped` |
| a `running` record with no pid | outcome `failed`, detail `interrupted: the planner process stopped` |
| a `ready` record whose hash is the folder's seal text | that record |
| a `ready` record whose hash differs from the folder's seal text | `None` |
| `.run/approved` and a `running` record with pid 4242 | `None` |
