## ADDED Requirements

### Requirement: Autopilot marker record
`read_autopilot_marker(folder: &Path) -> Option<AutopilotMarker>` and
`write_autopilot_marker(folder: &Path, marker: &AutopilotMarker) -> io::Result<()>`
in `osq-kernel-storage` SHALL read and write a change folder's
`.run/autopilot.md`, the marker ADR 033 decision 5 names, as TypeScript's
`readAutopilotMarker` and `writeAutopilotMarker` in
`src/core/status/autopilot-marker.ts` do, so either osq reads the other's
marker (ADR 025). `AutopilotMarker` SHALL be public, exported from the
crate root with both functions, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `item: String`, `queue_approval: String`,
`created_at: String`, `planner_started_at: Option<String>` and
`approved_at: Option<String>`.

`write_autopilot_marker` SHALL create `.run/` when it is missing and write,
through `write_durable`, `---`, a newline, the frontmatter TypeScript's
`YAML.stringify` gives for the keys `item`, `queue_approval` and
`created_at`, then `planner_started_at` and `approved_at` when they are
`Some`, with its trailing newline removed, a newline, `---` and a newline.
`read_autopilot_marker` SHALL read the frontmatter with the crate's one
frontmatter reader and give `None` when the file is missing or cannot be
read, when its frontmatter does not parse, or when `item`,
`queue_approval` or `created_at` is not a string. `planner_started_at` and
`approved_at` are `None` when absent or not strings.

#### Scenario: Autopilot markers match TypeScript
- **WHEN** `write_autopilot_marker` writes each row's marker into a scratch change folder with no `.run/` folder, and `read_autopilot_marker` reads it back
- **THEN** the folder's `.run/autopilot.md` equals, byte for byte, the row's file in `crates/kernel/storage/tests/fixtures/autopilot/`, which TypeScript's `writeAutopilotMarker` printed for the same marker, and the marker read back equals the row's marker:

| File | Item | Queue approval | Created at | Planner started at | Approved at |
|---|---|---|---|---|---|
| `marker-created.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | none | none |
| `marker-started.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | `2026-11-29T10:00:05.000Z` | none |
| `marker-approved.md` | `rust-autopilot` | `sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc` | `2026-11-29T10:00:00.000Z` | `2026-11-29T10:00:05.000Z` | `2026-11-29T11:00:00.000Z` |
| `marker-numeric.md` | `123` | `sha256:1` | `2026-11-29T10:00:00.000Z` | none | none |
| `marker-null.md` | `null` | `sha256:1` | `2026-11-29T10:00:00.000Z` | none | none |

#### Scenario: Autopilot markers that do not read
- **WHEN** `read_autopilot_marker` reads a scratch change folder whose `.run/autopilot.md` is the row's text, written with `\n` escapes
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| no file | `None` |
| `---\nitem: a\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n` | `None` |
| `---\nitem: a\nqueue_approval: 7\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n` | `None` |
| `---\nitem: [\n---\n` | `None` |
| `---\nitem: a\nqueue_approval: sha256:1\ncreated_at: 2026-11-29T10:00:00.000Z\napproved_at: 5\n---\n` | item `a`, queue approval `sha256:1`, created at `2026-11-29T10:00:00.000Z`, no planner start, no approval time |

### Requirement: Autopilot stop writer
`write_autopilot_stop(project_root: &Path, stop: &AutopilotStop) -> io::Result<()>`
in `osq-kernel-storage`, exported from the crate root, SHALL write
`<project_root>/openspec/.run/autopilot-stop.md` as TypeScript's
`writeAutopilotStop` in `src/core/status/autopilot-stop.ts` does, creating
`openspec/.run/` when it is missing, through `write_durable`: `---`, a
newline, the frontmatter TypeScript's `YAML.stringify` gives for the keys
`reason`, `item`, `change` when it is `Some`, `command` and `at`, with its
trailing newline removed, a newline, `---`, a newline, and the detail, with
a newline added when it does not end in one, or nothing when it is `None`
or empty. rust-storage "Autopilot stop record" reads it back.

#### Scenario: Autopilot stops match TypeScript
- **WHEN** `write_autopilot_stop` writes each row's stop into a scratch project with no `openspec/.run/` folder, and `read_autopilot_stop` reads it back
- **THEN** the project's `openspec/.run/autopilot-stop.md` equals, byte for byte, the row's file in `crates/kernel/storage/tests/fixtures/autopilot/`, which TypeScript's `writeAutopilotStop` printed for the same stop, and the stop read back equals the row's stop, at `2026-11-29T10:00:00.000Z` in each row:

| File | Reason | Item | Change | Command | Detail |
|---|---|---|---|---|---|
| `stop-queue-unreadable.md` | `queue_unreadable` | empty | none | `osq queue approve` | `openspec/queue.md: malformed queue item heading "## [a]"` |
| `stop-halted.md` | `halted` | `stopped-item` | `040` | `osq retry 040 1` | `task 1 died:\n  verify_red` |
| `stop-no-detail.md` | `not_approved` | `a` | none | `osq queue approve` | none |
