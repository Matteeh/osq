## MODIFIED Requirements

### Requirement: Plan feature
`osq-feature-plan` SHALL expose one public item, the struct `PlanFeature`,
which implements rust-core's `Feature`, holds no storage connection, as ADR
028 says, and derives `Clone`, `Copy`, `Debug`, `Default`, `PartialEq` and
`Eq`. `PlanFeature::new()`, which equals `PlanFeature::default()`, reads the
system clock at each run, and `PlanFeature::at(now_ms)` uses `now_ms`, in
epoch milliseconds, as the current time of every run. Its `name` SHALL be
`plan`, and its `commands` SHALL be exactly two, in this order: `queue`, with
the summary `print the read-only brief queue projection` and the usage
`[approve]`, and `plan`, with the summary
`prepare a change and hand off its opening prompt to your planning tool` and
the usage `--next [<slug>] [--replan] [--print] | <id> [--print] | <name> --brief <file> [--print]`.

#### Scenario: Plan feature commands
- **WHEN** a test reads the name and commands of `PlanFeature::new()`
- **THEN** the name is `plan`, and the commands are, in order:

| Name | Summary | Usage |
|---|---|---|
| `queue` | `print the read-only brief queue projection` | `[approve]` |
| `plan` | `prepare a change and hand off its opening prompt to your planning tool` | `--next [<slug>] [--replan] [--print] \| <id> [--print] \| <name> --brief <file> [--print]` |

### Requirement: Queue arguments
`PlanFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `queue` and `plan`. A `queue`
invocation whose one argument is `approve` SHALL run "Queue approve". Any
other `queue` invocation with `n` arguments, `n` at least one, SHALL return
`FeatureError::usage("queue", "expected no arguments, got <n>")`. Every
other failure of `queue` SHALL be `FeatureError::failed` with the command
`queue` and the message the other queue requirements name.

#### Scenario: Queue argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `queue` with args `x` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |
| `queue` with args `x`, `y` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `planx` with no args | `UnknownCommand` error displayed `unknown command: planx` |

#### Scenario: Queue approve argument errors
- **WHEN** a test runs the invocation in the row with a root whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n`
- **THEN** it gives the row's error and writes no `openspec/.run/` folder:

| Invocation | Error |
|---|---|
| `queue` with args `approve`, `x` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `queue` with args `Approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |
| `queue` with args `--approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |

## ADDED Requirements

### Requirement: Queue approve
`queue approve` SHALL do what TypeScript's `osq queue approve` does with
autopilot off, apart from the autopilot line. It SHALL read
`openspec/queue.md` as `queue` does, failing with the same
`FeatureError::failed` message `queue` gives when the file is missing or an
item does not parse, and then write nothing. Otherwise it SHALL write the
queue approval record with rust-storage `write_queue_approval`, giving every
item's slug and its "Queue item hash" in queue order, the approver, and the
current time written as JavaScript's `toISOString()` writes it, then remove
`openspec/.run/autopilot-stop.md` when it exists. The approver is `<name>
<<email>>`, read from the git config keys `user.name` and `user.email` of
the project's git root, each empty when unset, when the config has
`vcs.enabled`, and empty otherwise. Its text SHALL be `Approved <n> queue
items (<hash>)` with no newline at the end, where `<n>` is the number of
items and `<hash>` the written record's hash. A config or git error SHALL
fail with its display. It SHALL print no autopilot line, since Rust has no
autopilot setting yet.

#### Scenario: Queue approved
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on a scratch project with no `osq.toml` whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n`, written with `\n` escapes
- **THEN** its output text is `Approved 2 queue items (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)`, and `openspec/.run/queue-approval.md` is `---\napproved_at: 2026-10-24T12:00:00.000Z\napprover: ""\nitems:\n  a: sha256:385b8f156be919cc75a6262828b52ed52ef80c2b3e96394d93e63e97008c4f9a\n  b: sha256:884fa3bd023c88ffc6894adb16ead4141e7aefe357eb3b53cbd9fd0d097d0519\n---\n`

#### Scenario: Queue approver from git
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on the queue of "Queue approved" in a scratch git repository whose `osq.toml` has `[vcs]` with `enabled = true`, and whose local git config sets the row's keys
- **THEN** the record's `approver` line is the row's line:

| Git config | Approver line |
|---|---|
| `user.name` `Ann Example`, `user.email` `ann@example.com` | `approver: Ann Example <ann@example.com>` |
| `user.name` `Ann: "Q"`, `user.email` `a@b` | `approver: 'Ann: "Q" <a@b>'` |

#### Scenario: Queue approve clears a stop
- **WHEN** `queue approve` runs on the project of "Queue approved" whose `openspec/.run/autopilot-stop.md` is `---\nreason: not_approved\nitem: a\ncommand: osq queue approve\nat: 2026-10-22T10:00:00.000Z\n---\n`
- **THEN** it succeeds, the stop file is gone, and the approval record is written

#### Scenario: Unreadable queue is not approved
- **WHEN** `queue approve` runs on a scratch project whose `openspec/.run/autopilot-stop.md` is the file of "Queue approve clears a stop", with the row's queue
- **THEN** it fails with `FeatureError::failed`, the command `queue` and the message `queue` gives for that queue, no `openspec/.run/queue-approval.md` exists, and the stop file is unchanged:

| Queue |
|---|
| no `openspec/queue.md` |
| `## [a] A\n\nA.\n` |
| `## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n` |

### Requirement: Queue approval text
Without a queue approval, as rust-storage `read_queue_approval` reads it,
`queue` SHALL return the text "Queue text" gives. With one, it SHALL put the
line `Approved by <approver> at <approved_at> (<hash>)` right after
`Queue:`, and end each item's line with ` approved`, ` changed since
approval` or ` not approved`, for what rust-storage `item_approval` gives
for the item's slug and "Queue item hash", as TypeScript's `osq queue`
does.

#### Scenario: Queue view with an approval
- **WHEN** `queue` runs on the project of "Queue approved" after `queue approve` ran there, and then its `openspec/queue.md` was rewritten to `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB changed.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n`
- **THEN** its text is these lines joined by newlines, with no newline at the end:

| Line |
|---|
| `Queue:` |
| `Approved by  at 2026-10-24T12:00:00.000Z (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)` |
| `  a: A [unplanned] rejections: 0 approved` |
| `  b: B [unplanned] rejections: 0 unmet: a changed since approval` |
| `  c: C [unplanned] rejections: 0 not approved` |

#### Scenario: Unparsable approval is no approval
- **WHEN** `queue` runs on the project of "Queue approved" whose `openspec/.run/queue-approval.md` is `---\napproved_at: [\n---\n`
- **THEN** its text is `Queue:`, `  a: A [unplanned] rejections: 0` and `  b: B [unplanned] rejections: 0 unmet: a`, joined by newlines
