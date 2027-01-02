# rust-plan Specification

## Purpose
The plan feature: a planner writes a change folder. It holds the feature's logic, its command, its route and its loop hooks, as ADR 022 says.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/plan/** -->
The rust-plan capability SHALL own the `osq-feature-plan` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Plan crate ownership
- **WHEN** file ownership is resolved for the plan feature
- **THEN** system maps `crates/features/plan/**` to rust-plan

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
invocation whose one argument is `approve` SHALL run "Queue approve", and
one whose one argument is `--autopilot` SHALL run "Autopilot planner
starts". `--autopilot` stays out of the command's usage, since only the
loop starts it. Any other `queue` invocation with `n` arguments, `n` at
least one, SHALL return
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

#### Scenario: Autopilot step argument errors
- **WHEN** a test runs `queue` with the row's args with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Args | Error |
|---|---|
| `--autopilot`, `x` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `x`, `--autopilot` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |

#### Scenario: Queue approve argument errors
- **WHEN** a test runs the invocation in the row with a root whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n`
- **THEN** it gives the row's error and writes no `openspec/.run/` folder:

| Invocation | Error |
|---|---|
| `queue` with args `approve`, `x` | `Usage` error displayed `usage of queue: expected no arguments, got 2` |
| `queue` with args `Approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |
| `queue` with args `--approve` | `Usage` error displayed `usage of queue: expected no arguments, got 1` |

### Requirement: Queue items
`queue` SHALL read `<root>/openspec/queue.md` and split it into items as
TypeScript's `parseQueue` in `src/core/status/queue-parser.ts` does:

- An item's raw text starts at each line that begins with `##`, then any
  spaces or tabs, then `[`, and runs to the start of the next such line or
  the end of the file. Text before the first item belongs to no item.
- The item's first line, without a trailing `\r`, is its heading:
  `##`, one or more spaces or tabs, `[`, the slug text holding no `]`, `\r`
  or `\n`, `]`, one or more spaces or tabs, and the title, which starts with
  a non-whitespace character and holds no `\r`, U+2028 or U+2029 before
  its trailing spaces, tabs and `\r`, which are not part of the title. The slug is the bracket text trimmed and matches
  `^[a-z0-9]+(?:-[a-z0-9]+)*$`; the title is trimmed and not empty.
- The first line after the heading that is not blank, without a trailing
  `\r`, is the dependency line, `Depends on:` followed by its value with
  surrounding spaces, tabs and `\r` dropped. The value `nothing` means no
  dependencies; any other value is a comma-separated list of slugs, each
  trimmed.
- The first line after the dependency line that is not blank is the fixes
  line when, without a trailing `\r`, it starts `Fixes:`; its value is
  read as the dependency value is, and has no `nothing` form.
- Every dependency and fix matches the slug pattern, appears once in its
  line, and names an earlier item, never the item itself.
- The brief body is the raw text after the fixes line, or after the
  dependency line when there is none, trimmed. It is not empty and holds no
  line that starts, after leading whitespace, with `Depends on:` or
  `Fixes:`.

The item's dependencies and fixes keep the order of their lines.

#### Scenario: Items of a queue
- **WHEN** `queue` runs on a root whose `openspec/queue.md` holds the row's text, written here with `\n` and `\r` escapes, and which has no `openspec/changes/` folder
- **THEN** it gives an `Output` whose text is the row's text:

| Queue | Output |
|---|---|
| `# Queue\n\nNothing yet.\n` | `Queue:\n  (no items)` |
| `# Queue\n\nPeople text.\n\n## [a] First item  \r\n\r\nDepends on: nothing\r\n\r\nA brief.\r\n\r\n### [x] Not an item\r\n\r\n##\t[b-2]\tSecond item\n\nDepends on: a\nFixes: a\n\nB brief.\n` | `Queue:\n  a: First item [unplanned] rejections: 0\n  b-2: Second item [unplanned] rejections: 0 unmet: a, a` |
| `## [a] First item\n\nDepends on: nothing\n\nA brief.\n` | `Queue:\n  a: First item [unplanned] rejections: 0` |

#### Scenario: This repository's queue
- **WHEN** a corpus test runs `queue` with this repository's root
- **THEN** it gives an `Output` whose text starts with `Queue:` and holds one line after it for each line of `openspec/queue.md` that starts with `## [`

### Requirement: Queue refusals
When `<root>/openspec/queue.md` does not exist, `queue` SHALL fail with the
message `Queue file not found: <path>`, and when `parseQueue` would refuse
its text, `queue` SHALL fail with `<path>: <detail>`, where `<path>` is the
root joined with `openspec/queue.md` and `<detail>` is the text `parseQueue`
gives. Text quoted in a detail is written as a JSON string literal: in
double quotes, with `"` and `\` escaped by a backslash, `\n`, `\r`, `\t`,
backspace and form feed as their two-character escapes, and every other
character below U+0020 as `\u` and four lowercase hexadecimal digits. The
first refusal in file order wins, and within an item the checks run in the
order of the table below.

#### Scenario: Refused queues
- **WHEN** `queue` runs on a root whose `openspec/queue.md` holds the row's text, written here with `\n` escapes, or on a root with no `openspec/queue.md` for the first row
- **THEN** it gives a `Failed` error for the command `queue` whose message is `<path>: ` and the row's detail, or, for the first row, `Queue file not found: <path>`, with `<path>` the root joined with `openspec/queue.md`:

| Queue | Detail |
|---|---|
| no file | (none) |
| `## [a]\n\nDepends on: nothing\n\nA.\n` | `malformed queue item heading "## [a]"` |
| `##[a] A\n\nDepends on: nothing\n\nA.\n` | `malformed queue item heading "##[a] A"` |
| `## [a b] A\n\nDepends on: nothing\n\nA.\n` | `invalid queue item slug "a b"` |
| `## [Bad_Slug] A\n\nDepends on: nothing\n\nA.\n` | `invalid queue item slug "Bad_Slug"` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [a] A\n\nDepends on: nothing\n\nA.\n` | `duplicate queue item slug "a"` |
| `## [a] A\n\n` | `queue item "a" is missing its Depends on: line` |
| `## [a] A\n\nNeeds: nothing\n\nA.\n` | `queue item "a" has a malformed dependency line` |
| `## [a] A\n\nDepends on:\n\nA.\n` | `queue item "a" has an empty dependency line` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: A\n\nB.\n` | `queue item "b" has an invalid dependency "A"` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a, a\n\nB.\n` | `queue item "b" repeats dependency "a"` |
| `## [a] A\n\nDepends on: b\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n` | `queue item "a" dependency "b" must reference an earlier item` |
| `## [a] A\n\nDepends on: a\n\nA.\n` | `queue item "a" dependency "a" must reference an earlier item` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\nFixes:\n\nB.\n` | `queue item "b" has an empty fixes line` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\nFixes: A\n\nB.\n` | `queue item "b" has an invalid fix "A"` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\nFixes: a, a\n\nB.\n` | `queue item "b" repeats fix "a"` |
| `## [a] A\n\nDepends on: nothing\nFixes: a\n\nA.\n` | `queue item "a" fix "a" must reference an earlier item` |
| `## [a] A\n\nDepends on: nothing\n\n` | `queue item "a" has an empty brief body` |
| `## [a] A\n\nDepends on: nothing\n\nA.\nDepends on: nothing\n` | `queue item "a" has more than one Depends on: line` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\nFixes: a\n\nB.\nFixes: a\n` | `queue item "b" has more than one Fixes: line` |
| `## [a\t"b] A\n\nDepends on: nothing\n\nA.\n` | `invalid queue item slug "a\t\"b"` |
| `## [a] A\rB\n\nDepends on: nothing\n\nA.\n` | `malformed queue item heading "## [a] A\rB"` |

### Requirement: Queue text
The text `queue` returns SHALL be the line `Queue:`, then one line per item
in queue order, or the one line `  (no items)` when there is none, joined by
newlines with no newline at the end. An item's line SHALL be two spaces,
`<slug>: <title> [<state>]`, then ` change: <id>` when the item has a
change, ` rejections: <count>`, then ` unmet: ` and its unmet slugs joined
by `, ` when it has any, then ` changed since planned` when the item is
flagged. An item's unmet slugs are its dependencies, then its fixes, in
their order and with repeats kept, leaving out each slug whose item is
`landed`.

#### Scenario: Lines of unplanned items
- **WHEN** `queue` runs on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\nFixes: a\n\nB.\n\n## [c] C\n\nDepends on: b, a\n\nC.\n`, written with `\n` escapes, and no `openspec/changes/` folder
- **THEN** the text is `Queue:`, `  a: A [unplanned] rejections: 0`, `  b: B [unplanned] rejections: 0 unmet: a, a` and `  c: C [unplanned] rejections: 0 unmet: b, a`, joined by newlines with no newline at the end

### Requirement: Queue item hash
Each item SHALL have the hash `sha256:` followed by the 64 lowercase
hexadecimal digits of the SHA-256 of its raw text's UTF-8 bytes, as
`parseQueue` computes it: from the start of its heading line up to the
start of the next item's heading line or the end of the file, blank lines
and `\r` included.

#### Scenario: Changed since planned
- **WHEN** `queue` runs on a root whose `openspec/queue.md` holds `## [a] First item\n\nDepends on: nothing\n\nA brief.\n`, written with `\n` escapes, and whose one change folder, the active `openspec/changes/001-a/`, holds no `.run/` folder, a `proposal.md` whose frontmatter is `title: P` and a `brief.md` whose frontmatter is `queue_item: a` and the row's `queue_hash` line
- **THEN** the text is `Queue:` and the row's line, joined by a newline:

| queue_hash line | Line |
|---|---|
| `queue_hash: sha256:c35d97849fbe6b40784be4564395126955b5465cb25c063c92e0a37cd2609dcb` | `  a: First item [planned] change: 001 rejections: 0` |
| `queue_hash: sha256:C35D97849FBE6B40784BE4564395126955B5465CB25C063C92E0A37CD2609DCB` | `  a: First item [planned] change: 001 rejections: 0 changed since planned` |
| `queue_hash: 7` | `  a: First item [planned] change: 001 rejections: 0 changed since planned` |
| none | `  a: First item [planned] change: 001 rejections: 0 changed since planned` |

### Requirement: Queue associations
A change folder SHALL belong to a queue item when its `brief.md`
frontmatter, read through rust-storage `frontmatter_string`, has a string
`queue_item` whose trimmed value is the item's slug. `queue` SHALL read the
root's config with rust-config `load_config` and take the change folders,
in their order, from rust-storage `list_changes(root)` when `vcs.enabled`
is false, and otherwise from rust-storage `list_tree_changes` of the trees
"Next change number" lists: `change_trees` of the root, the worktrees
`worktree_list` gives and the folders under `stacked_root`, each git command
running through a `GitVcs` that carries the config's `timeouts`, as
TypeScript's `listChanges` does with `vcs.enabled`. A config or git error
SHALL fail `queue` with its display. A folder without a `brief.md`, with one
that cannot be read, or whose `queue_item` is missing, not a string or names
no item of the queue belongs to no item. For each item, its folders are
grouped by location. When an item has more than one archived folder, `queue`
SHALL fail with
`Ambiguous queue association for "<slug>": multiple archived changes (<folders>)`,
and otherwise, when it has more than one active folder, with the same
message naming `active` changes, where `<folders>` are the folder names in
listing order joined by `, `.

#### Scenario: Ambiguous associations
- **WHEN** `queue` runs on a root whose `openspec/queue.md` holds `## [a] First item\n\nDepends on: nothing\n\nA brief.\n`, written with `\n` escapes, and the row's change folders, each with a `brief.md` whose frontmatter is `queue_item: a`
- **THEN** it gives a `Failed` error for the command `queue` with the row's message:

| Folders | Message |
|---|---|
| archived `001-a` and `002-a`, active `003-a` and `004-a` | `Ambiguous queue association for "a": multiple archived changes (001-a, 002-a)` |
| active `001-a` and `002-a` | `Ambiguous queue association for "a": multiple active changes (001-a, 002-a)` |

#### Scenario: Queue across worktrees
- **WHEN** `queue`, or `plan` with the args `--next`, runs on a scratch git repository on `main` whose `osq.toml` sets `vcs.enabled` as the row says and `vcs.worktreeRoot` to a scratch folder, whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: c\n\nD.\n`, written with `\n` escapes, and whose commit on `main` holds the archived change `001-a`; with a real worktree on the branch `osq/002-b` holding the active change `002-b` with `.run/approved`, `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P`, and a real worktree on the branch `osq/003-c` holding the archived change `003-c`, neither written to `main`; where each change's `brief.md` frontmatter is `queue_item: <its item>` with no `queue_hash`
- **THEN** it gives the row's result, written with `\n` escapes; for `queue` the text of an `Output`, and for `plan` a `Failed` error for the command `plan` with the message, or the new folder in the checkout's `openspec/changes/`:

| vcs.enabled | Command | Result |
|---|---|---|
| true | `queue` | `Queue:\n  a: A [landed] change: 001 rejections: 0 changed since planned\n  b: B [approved] change: 002 rejections: 0 changed since planned\n  c: C [archived] change: 003 rejections: 0 changed since planned\n  d: D [unplanned] rejections: 0 unmet: c` |
| true | `plan --next` | `No queue item is eligible to plan.\n  - a: landed\n  - b: approved\n  - c: archived\n  - d: unplanned (waiting on c)` |
| false | `queue` | `Queue:\n  a: A [landed] change: 001 rejections: 0 changed since planned\n  b: B [unplanned] rejections: 0\n  c: C [unplanned] rejections: 0\n  d: D [unplanned] rejections: 0 unmet: c` |
| false | `plan --next` | new folder `002-b` |

### Requirement: Queue states
Each item SHALL get a state, a change and a rejection count, as
TypeScript's `readQueueState` in `src/core/status/queue-state.ts` gives them
under the root's config:

- With one archived folder, the item's change is that folder, and the item
  is `landed`. When `vcs.enabled` is true, it is `landed` only when
  rust-vcs `path_exists` gives true for `openspec/changes/archive/<folder>`
  at the default branch, which `default_branch` gives with the config's
  `vcs.defaultBranch`, or `main` when it has none, as its fallback, and
  otherwise `archived`, as TypeScript's `readDependencyState` gives it. A
  git error SHALL fail `queue` with its display.
- Otherwise, with one active folder that holds a `proposal.md` or a
  `spec.md` file and that rust-storage `read_change` reads, the item's
  change is that folder, and its state follows the snapshot's
  `status`: `Regressed` and `Dead` give `dead`, `Running` gives `running`,
  `Unapproved` gives `planned`, and every other status gives `approved`.
- Otherwise, with any rejected folder, the item is `rejected`, and its
  change is the last rejected folder in listing order. An active folder
  with neither file, or one that `read_change` refuses, counts as no active
  folder, as one TypeScript's `deriveSpecState` cannot read does.
- Otherwise the item is `unplanned` and has no change.

A change's id is the leading digits of its folder name, or the whole folder
name when it has none. The rejection count is the number of the item's
rejected folders, whatever its state. The item is flagged changed since
planned when it has a change whose brief has no string `queue_hash` equal
to the item's hash.

#### Scenario: States of single items
- **WHEN** `queue` runs on a root built under `CARGO_TARGET_TMPDIR` whose `openspec/queue.md` holds `## [a] First item\n\nDepends on: nothing\n\nA brief.\n`, written with `\n` escapes, and the row's change folders, where each folder's `brief.md` frontmatter is `queue_item: a` and `queue_hash: sha256:c35d97849fbe6b40784be4564395126955b5465cb25c063c92e0a37cd2609dcb` unless the row says otherwise, and each active folder holds `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P` unless the row says otherwise
- **THEN** the text is `Queue:` and the row's line, joined by a newline:

| Folders | Line |
|---|---|
| active `001-a` with `.run/approved` holding `sha256:0001`, `.run/events/1.jsonl` holding one `started` event and `.run/running/1.pid` | `  a: First item [running] change: 001 rejections: 0` |
| active `001-a` with `.run/approved` and `.run/events/change.jsonl` holding a `regressed` event for the task `change` | `  a: First item [dead] change: 001 rejections: 0` |
| active `002-a` whose `.run/events/1.jsonl` holds the line `not json`, and rejected `001-a` | `  a: First item [rejected] change: 001 rejections: 1` |
| active `002-a` whose `.run/events/1.jsonl` holds the line `not json` | `  a: First item [unplanned] rejections: 0` |
| archived `001-a`, active `002-a` and rejected `003-a` whose brief has no `queue_hash` | `  a: First item [landed] change: 001 rejections: 1` |
| rejected `001-a` whose brief has no `queue_hash`, and rejected `002-a` | `  a: First item [rejected] change: 002 rejections: 2` |
| active `x-a`, unapproved | `  a: First item [planned] change: x-a rejections: 0` |
| active `001-a`, unapproved, whose brief's `queue_item` is `"  a  "` | `  a: First item [planned] change: 001 rejections: 0` |
| active `001-a` whose brief's `queue_item` is `7` | `  a: First item [unplanned] rejections: 0` |
| active `001-a` with no `brief.md` | `  a: First item [unplanned] rejections: 0` |
| active `001-a` with no `proposal.md` | `  a: First item [unplanned] rejections: 0` |

### Requirement: TypeScript queue parity
The text `queue` returns SHALL be the text TypeScript's
`formatQueue(await projectQueue(root, DEFAULT_CONFIG))` returns for the same
repository, byte for byte, whenever that repository holds no
`.run/running/` lock and no queue approval.

#### Scenario: Golden queue output
- **WHEN** `queue` runs on a fresh scratch copy of `tests/fixtures/golden`, whose queue holds the items `alpha` to `zeta` and whose change folders cover a landed, planned, approved, dead and rejected item, a brief whose hash is older than its item, a brief for an item no longer queued and a change with no brief
- **THEN** it gives an `Output` whose text followed by one newline equals `tests/fixtures/queue.txt`, which TypeScript printed for the same fixture, byte for byte

### Requirement: Plan arguments
A `plan` invocation SHALL read its arguments in order: `--replan`, `--run`,
`--worker`, and `--print` or its short form `-p`, take no value; `--next` takes the argument
right after it as its slug when that argument exists and does not start with
`-`, and otherwise no value; `--brief` and `--notes` take the argument after
them as their value, whatever it is, `-` included; every other argument that
starts with `-` is refused; and every other argument is the name. Each flag
may be given once, `-p` and `--print` counting as one flag, and there may be
at most one name. For an argument that is refused, a flag given twice, a
flag with no value after it or a second name, `PlanFeature::run` SHALL
return
`FeatureError::usage("plan", "expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]")`
before it reads any file.

Then, before it reads any file, `plan` SHALL refuse with
`FeatureError::usage` for the command `plan` and TypeScript's message
without its `Error: ` prefix, checking in this order, the name being
trimmed and an empty name counting as none:

1. `--notes` without `--run`: `` `--notes` is valid only with `--run` ``;
2. `--run` and `--print`: `` `--run` cannot be combined with `--print` ``;
3. `--run` and `--brief`: `` `--run` cannot be combined with `--brief` ``;
4. `--run` and `--next`: `` `--run` cannot be combined with `--next` ``;
5. `--worker` without `--run`: `` `--worker` is valid only with `--run` ``;
6. `--next` and a name: `` `plan --next` cannot be combined with a change name ``;
7. `--next` and `--brief`: `` `plan --next` cannot be combined with --brief ``;
8. `--replan` without `--next`: `` `--replan` is valid only with `plan --next` ``;
9. neither `--next` nor a name: `` Provide a change name or use `plan --next` ``.

`--next` plans the next queue item, or with a slug the item "Named next
item" names, a name with `--brief` plans from a brief as "Plan from a
brief" says, a name with `--run` starts a headless planner as "Plan run
start" says, or with `--run` and `--worker` runs it as "Plan run worker"
says, and any other name is the id "Steering lookup" names. The usage
message above and the command's usage line name neither `--run` nor
`--worker`, which autopilot and `osq plan --run` itself pass.
Every other failure of `plan` SHALL be `FeatureError::failed` with the
command `plan` and the message the other plan requirements name.

#### Scenario: Plan argument errors
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error displayed `usage of plan: expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]`:

| Args |
|---|
| `--next`, `--next` |
| `--next`, `--replan`, `--replan` |
| `a`, `b` |
| `--steer` |
| `--next`, `-p`, `--print` |
| `x`, `--brief` |
| `x`, `--notes` |
| `x`, `--brief`, `a.md`, `--brief`, `b.md` |
| `--next`, `a`, `--next`, `b` |

#### Scenario: TypeScript argument refusals
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error for the command `plan` with the row's message, which TypeScript's `osq plan` gives after `Error: ` for the same args:

| Args | Message |
|---|---|
| `x`, `--notes`, `hi` | `` `--notes` is valid only with `--run` `` |
| `x`, `-p`, `--brief`, `b.md`, `--notes`, `hi` | `` `--notes` is valid only with `--run` `` |
| `x`, `--next` | `` `plan --next` cannot be combined with a change name `` |
| `--next`, `--brief`, `b.md` | `` `plan --next` cannot be combined with --brief `` |
| `--replan` | `` `--replan` is valid only with `plan --next` `` |
| `x`, `--replan` | `` `--replan` is valid only with `plan --next` `` |
| none | `` Provide a change name or use `plan --next` `` |
| `  ` | `` Provide a change name or use `plan --next` `` |
| `--print` | `` Provide a change name or use `plan --next` `` |

#### Scenario: Run argument refusals
- **WHEN** a test runs `plan` with the row's args and a root that holds no `openspec/` folder
- **THEN** it gives a `Usage` error for the command `plan` with the row's message:

| Args | Message |
|---|---|
| `x`, `--run`, `--print` | `` `--run` cannot be combined with `--print` `` |
| `x`, `--run`, `--brief`, `b.md` | `` `--run` cannot be combined with `--brief` `` |
| `--next`, `--run` | `` `--run` cannot be combined with `--next` `` |
| `x`, `--worker` | `` `--worker` is valid only with `--run` `` |
| `x`, `--notes`, `hi`, `--worker` | `` `--notes` is valid only with `--run` `` |
| `--run` | `` Provide a change name or use `plan --next` `` |
| `x`, `--run`, `--run` | `expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]` |

### Requirement: Next queue item
`plan` SHALL choose the queue item as TypeScript's `prepareQueuePlan` in
`src/core/status/queue-planning.ts` does under `DEFAULT_CONFIG` without its
budget gate, except that an active failure refuses only the items that need
its change, in this order, writing nothing when it refuses:

1. Every active change folder that "Queue associations" lists, whose
   `brief.md` has a string `queue_item` that is not empty once trimmed,
   whatever item it names, and that holds a `proposal.md` or a `spec.md`
   file and that rust-storage `read_change` reads, gives its failures: the
   change target `change` with the reason `regressed` when the snapshot's
   `change_regressed` is present, then, per task, the reason `regressed`
   when the task's regressed marker is present, or else, when the task is
   not done and its dead marker is present, that marker's reason, or `dead`
   when the reason is empty. Failures are in order of their change id,
   comparing ids that are all digits by value before any other id by text,
   then of their target, task numbers by value before `change`. Each
   failure's slug is its brief's trimmed `queue_item`.
2. When "Red default branch" marks any failure, `plan` SHALL fail with
   `Queue planning is blocked by a red default branch:` and one line per
   marked failure, joined by newlines:
   `  - <id> <target> (<reason>): osq retry <id> <target>`.
3. The queue is read and its items given states and unmet slugs as `queue`
   does, with every refusal "Queue refusals" and "Queue associations" name,
   under the command `plan`.
4. With a slug, the chosen item is the one with that slug. `plan` SHALL
   fail with `Queue item "<slug>" is not in the queue.` when no item has
   it, and with `Queue item "<slug>" already has change <id> (<state>).`
   when its state is neither `unplanned` nor `rejected`, `<id>` being its
   change's id. When it has unmet slugs, `plan` SHALL fail with the failure
   refusal below when a failure blocks it, and otherwise with
   `Queue item "<slug>" is waiting on <unmet slugs joined by ", ">.`
5. Without a slug, the chosen item is the first whose state is `unplanned`
   or `rejected` and that has no unmet slug. With none, `plan` SHALL fail
   with the failure refusal below when a failure blocks an item whose state
   is `unplanned` or `rejected`, and otherwise with
   `No queue item is eligible to plan.` and a newline, followed by one line
   per item joined by newlines, `  - <slug>: <state>`, then
   ` (waiting on <unmet slugs joined by ", ">)` when it has unmet slugs.
6. A chosen item that is `rejected` without `--replan` SHALL fail with
   `Queue item "<slug>" has <rejections> rejected attempt(s) and no active plan. Re-run with --replan to create a new attempt.`

A failure blocks an item when the failure's slug is one the item needs:
one of its unmet slugs, or an unmet slug of an item it needs, followed
through the queue until no new slug is found. The failure refusal is
`Queue planning is blocked by active failures:` and, joined by newlines,
one line per failure that blocks the item, or in step 5 any such item, in
failure order and in step 2's form. A failure that blocks no item never
refuses; "Active failures section" lists it in the prompt.

#### Scenario: Refused next items
- **WHEN** `plan` runs with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n`, written with `\n` escapes, unless the row says otherwise, and the row's change folders, where each folder's `brief.md` frontmatter is `queue_item: a` unless the row says otherwise and each active folder holds `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P`
- **THEN** it gives a `Failed` error for the command `plan` with the row's message, written with `\n` escapes, where `<path>` is the root joined with `openspec/queue.md`, and the root holds no new change folder:

| Queue and folders | Message |
|---|---|
| no `openspec/queue.md`, no folders | `Queue file not found: <path>` |
| no `openspec/queue.md`, active `003-a` with `.run/dead/1.md` whose frontmatter is `reason: baseline_red` | `Queue planning is blocked by a red default branch:\n  - 003 1 (baseline_red): osq retry 003 1` |
| active `010-a` with `tasks/2.md`, `.run/dead/2.md` whose frontmatter is `reason: verify_red` and `.run/regressed/1.md`, and active `9-old` whose brief's `queue_item` is `old`, with `.run/dead/1.md` whose frontmatter has no `reason` | `Queue planning is blocked by active failures:\n  - 010 1 (regressed): osq retry 010 1\n  - 010 2 (verify_red): osq retry 010 2` |
| queue `## [a]\n` | `<path>: malformed queue item heading "## [a]"` |
| archived `001-a` and `002-a` | `Ambiguous queue association for "a": multiple archived changes (001-a, 002-a)` |
| active `001-a`, unapproved | `No queue item is eligible to plan.\n  - a: planned\n  - b: unplanned (waiting on a)` |
| queue `# Queue\n`, no folders | `No queue item is eligible to plan.\n` |
| rejected `001-a` | `Queue item "a" has 1 rejected attempt(s) and no active plan. Re-run with --replan to create a new attempt.` |

#### Scenario: Chosen next items
- **WHEN** `plan` runs with the row's args on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n`, written with `\n` escapes, and the row's change folders, each with a `brief.md` whose frontmatter is `queue_item: a`
- **THEN** it gives an `Output`, and the root's `openspec/changes/` holds the row's new folder, whose `brief.md` frontmatter has the row's `queue_item`:

| Args | Folders | New folder | queue_item |
|---|---|---|---|
| `--next` | none | `001-a` | `a` |
| `--next` | archived `001-a` | `002-b` | `b` |
| `--next`, `--replan` | rejected `001-a` | `002-a` | `a` |
| `--replan`, `--next` | rejected `003-a` | `004-a` | `a` |

#### Scenario: Failures that block only the items that need them
- **WHEN** `plan` runs with the row's args on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: b\n\nC.\n\n## [d] D\n\nDepends on: nothing\n\nD.\n`, written with `\n` escapes, and the active change `001-a` whose `brief.md` frontmatter is `queue_item: a`, with `tasks/1.md`, a `proposal.md` whose frontmatter is `title: P` and `.run/dead/1.md` whose frontmatter is `reason: verify_red`, and the row's other folders, each with `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P`
- **THEN** it gives the row's result: a new folder means an `Output`, and the root's `openspec/changes/` holds that folder; `blocked` means a `Failed` error for the command `plan` with the message `Queue planning is blocked by active failures:\n  - 001 1 (verify_red): osq retry 001 1` and no new folder:

| Args | Other folders | Result |
|---|---|---|
| `--next` | none | new folder `002-d` |
| `--next` | active `002-d` whose brief's `queue_item` is `d`, unapproved | blocked |
| `--next`, `b` | none | blocked |
| `--next`, `c` | none | blocked |
| `--next`, `d` | none | new folder `002-d` |

### Requirement: Next change number
The new change folder SHALL be named `<number>-<slug>`, with the chosen
item's slug, under `<root>/openspec/changes/`. Its number SHALL be one more
than the highest value of the leading digits of any entry name, file or
folder, directly in `openspec/changes/`, `openspec/changes/archive/` or
`openspec/changes/rejected/`, or 1 when there is none, written in decimal
and padded with leading zeros to three digits, as TypeScript's
`nextChangeNumber` gives it for the checkout's folders. The change id is
that number's text.

When `load_config(<root>)` gives `vcs.enabled` true, the highest value SHALL
also count, as TypeScript's `knownChangeFolders` does, the leading digits of
every folder `list_tree_changes` lists for `change_trees` of the root, the
worktrees `worktree_list` gives and the folders under `stacked_root` of
`vcs.root()`, or of the root when git gives none, with the `HOME` variable as
the home, and of every branch `list_branches("osq/")` gives, after `osq/`.
Each git command runs through a `GitVcs` on the root carrying the config's
`timeouts`. A config or git error SHALL fail `plan` with its display and
create no folder. With `vcs.enabled` false, `plan` reads no git.

#### Scenario: Next change numbers
- **WHEN** `plan` runs with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n`, written with `\n` escapes, and the row's entries, none of which holds a `brief.md`
- **THEN** the root's `openspec/changes/` holds the row's new folder:

| Entries | New folder |
|---|---|
| no `openspec/changes/` folder | `001-a` |
| active `007-x`, archived `012-y` and rejected `030-z` folders | `031-a` |
| active `x-y` folder | `001-a` |
| active `0999-x` folder | `1000-a` |
| file `openspec/changes/041-notes.md` | `042-a` |

#### Scenario: Next change number across worktrees
- **WHEN** `plan` runs with the args `--next` on a scratch git repository whose `osq.toml` sets `vcs.enabled = true` and `vcs.worktreeRoot` to a scratch folder, whose checkout holds active `007-x` and whose `openspec/queue.md` holds item `a`, with a real worktree on branch `osq/012-y` holding `openspec/changes/012-y/.run/approved`, and a branch `osq/020-z` with no worktree
- **THEN** the checkout's `openspec/changes/` holds the new folder `021-a`

#### Scenario: Next change number with vcs off
- **WHEN** the same repository's `osq.toml` sets `vcs.enabled = false`
- **THEN** the new folder is `008-a`

### Requirement: Change folder files
`plan` SHALL write these files into the new change folder, as TypeScript's
`createQueueChange` in `src/cli/plan-queue.ts` does under
`DEFAULT_CONFIG` with no planner model:

- `proposal.md`: the text of TypeScript's `FALLBACK_PROPOSAL_MD` in
  `src/core/foundation/new.ts`, which `templates/proposal.md` equals, with
  its line `title: Change title` replaced by `title: <item title>` and its
  line `depends_on: []` replaced by `depends_on: [<ids>]`, where `<ids>`
  are the change ids of the item's dependencies' archived folders, in the
  item's order, each in double quotes, joined by `, `. When the item has
  fixes, the line `fixes: [<ids>]`, built the same way from its fixes,
  follows the `depends_on` line.
- `tasks.md`: `# Tasks\n\n## 1. Section title\n\n- [ ] 1. When initial condition, expected outcome\n`.
- `tasks/1.md`: the text of TypeScript's `FALLBACK_TASK_1_MD` in
  `src/core/foundation/new.ts`.
- `brief.md`: `---`, `queue_item: <slug>`, `queue_hash: <item hash>`,
  `planner: null` and `date: <date>` lines, then `---`, an empty line, the
  item's brief body and one newline, where `<date>` is the current time's
  UTC date as `YYYY-MM-DD`.

It SHALL write no `.run/` folder.

#### Scenario: Seeded proposal lines
- **WHEN** `plan` runs with the args `--next` on a root whose `openspec/queue.md` holds the row's queue, written with `\n` escapes, and the row's archived folders, each with a `brief.md` whose frontmatter is `queue_item` and the row's slug
- **THEN** the new folder's `proposal.md` lines 2 to 5 are the row's lines, joined by newlines:

| Queue | Archived folders | Lines |
|---|---|---|
| `## [a] A\n\nDepends on: nothing\n\nA.\n` | none | `title: A`, `depends_on: []`, `verify: node -e "process.exit(0)"`, `features:` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n` | `001-a` for `a` | `title: B`, `depends_on: ["001"]`, `verify: node -e "process.exit(0)"`, `features:` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\nFixes: a\n\nB.\n` | `001-a` for `a` | `title: B`, `depends_on: []`, `fixes: ["001"]`, `verify: node -e "process.exit(0)"` |
| `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n\n## [c] C\n\nDepends on: a, b\nFixes: b\n\nC.\n` | `003-a` for `a`, `001-b` for `b` | `title: C`, `depends_on: ["003", "001"]`, `fixes: ["001"]`, `verify: node -e "process.exit(0)"` |

#### Scenario: Brief dates
- **WHEN** `PlanFeature::at` with the row's time runs `plan` with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n`, written with `\n` escapes
- **THEN** the new folder's `brief.md` is `---\nqueue_item: a\nqueue_hash: <hash>\nplanner: null\ndate: <date>\n---\n\nA.\n`, where `<hash>` is `sha256:9056fb796a9a448d47d3fcb403b7de7740061122ebec1824e7d739b4535dd8d5` and `<date>` is the row's date:

| Time | Date |
|---|---|
| `0` | `1970-01-01` |
| `946684799999` | `1999-12-31` |
| `951782400000` | `2000-02-29` |
| `951868799999` | `2000-02-29` |
| `1709251199999` | `2024-02-29` |
| `1792584000000` | `2026-10-21` |
| `4107542399999` | `2100-02-28` |
| `4107542400000` | `2100-03-01` |

#### Scenario: Brief date from the system clock
- **WHEN** a test reads the epoch milliseconds of the system clock before and after `PlanFeature::new()` runs `plan` with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n`, and builds the brief `PlanFeature::at` gives for each of the two times on roots of its own
- **THEN** the new folder's `brief.md` equals one of those two briefs

### Requirement: Plan handoff
After writing the change folder, `plan` SHALL return as its output the
handoff TypeScript's `formatPlanHandoff` in
`src/core/foundation/plan-handoff.ts` gives for a new queue change:
`<folder path>: ask your planning tool to plan change <folder> — next: unplanned — osq plan <id>`,
an empty line, `Paste this into a new agent session to plan it:`, an empty
line, `You are the planner for osq change <folder>.` and
`Read <folder path>/plan-prompt.md and follow it exactly; it is your complete prompt.`,
each line followed by a newline. When `<root>/.claude/commands/osq-plan.md`
is a file, an empty line and `In Claude Code, /osq-plan <id> does the same.`
and a newline follow. `<folder path>` is the root joined with
`openspec/changes/<folder>`, shown with `display()`, and
`<folder path>/plan-prompt.md` is that path joined with `plan-prompt.md`.

#### Scenario: Handoff text
- **WHEN** `plan` runs with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n`, written with `\n` escapes, and which holds the row's files
- **THEN** the output is the row's text, written with `\n` escapes, where `<p>` is the root joined with `openspec/changes/001-a` shown with `display()`:

| Files | Output |
|---|---|
| none | `<p>: ask your planning tool to plan change 001-a — next: unplanned — osq plan 001\n\nPaste this into a new agent session to plan it:\n\nYou are the planner for osq change 001-a.\nRead <p>/plan-prompt.md and follow it exactly; it is your complete prompt.\n` |
| `.claude/commands/osq-plan.md` | `<p>: ask your planning tool to plan change 001-a — next: unplanned — osq plan 001\n\nPaste this into a new agent session to plan it:\n\nYou are the planner for osq change 001-a.\nRead <p>/plan-prompt.md and follow it exactly; it is your complete prompt.\n\nIn Claude Code, /osq-plan 001 does the same.\n` |
| `.claude/commands/osq-plan.md/` as a folder | `<p>: ask your planning tool to plan change 001-a — next: unplanned — osq plan 001\n\nPaste this into a new agent session to plan it:\n\nYou are the planner for osq change 001-a.\nRead <p>/plan-prompt.md and follow it exactly; it is your complete prompt.\n` |

### Requirement: Plan prompt
`plan` SHALL write `plan-prompt.md` into the new change folder: the
sections TypeScript's `buildBaseOpeningPrompt` in `src/cli/plan-queue.ts`
gives under `DEFAULT_CONFIG`, each trimmed and joined by an empty line,
then the sections TypeScript's `buildOpeningPrompt` in `src/cli/plan.ts`
appends after them with no steering section, with no newline at the end:

1. The text of `<root>/PLANNER.md`, or `# Planning a change for osq` when it
   cannot be read.
2. The lines `# Change: <id> - <title>`, `Change ID: <id>` and
   `Change Folder: <folder>`, then, when the item has dependencies,
   `Landed dependencies:` and one line `- openspec/changes/archive/<folder>`
   per dependency's archived folder, in the item's order, joined by
   newlines. `<title>` is the new `proposal.md`'s `title` as rust-storage
   `frontmatter_string` reads it, or empty text when it gives none.
3. `## Capability Specs`, an empty line,
   ``All living specs. Read the requirements this change writes or whose code it uses, not whole specs: `osq spec <capability>` lists them and `osq spec <capability> <requirement>` prints one.``,
   an empty line, and one line `- openspec/specs/<name>/spec.md` per folder
   directly in `<root>/openspec/specs/`, sorted by name.
4. Only when rust-specs `read_decisions` with the folders `decisions` and
   `openspec` gives an ADR whose status is `accepted`:
   `## Architecture Decisions`, an empty line,
   `Read in full every ADR that applies to all, and every ADR that applies to a capability this change writes. Name each governing capability ADR in the proposal's ## Decisions section.`,
   an empty line, and one line per accepted ADR in the order
   `read_decisions` gives,
   `- ADR <number>: <title>. Applies to: <scope>. Rule: <rule> Path: <path>`,
   where `<scope>` is `all` for an ADR that applies to all, and otherwise
   its `applies_to` names as written, joined by `, `, or empty text when it
   has none.
5. `## Brief`, an empty line and the new `brief.md`.
6. Only when "Active failures section" gives a body: `## Active failures`,
   an empty line and that body.
7. `## This repository's record`, an empty line and the body "Repository
   record section" gives.
8. Only when "History hints section" gives a body: `## What history says`,
   an empty line and that body.
9. Only when "Disclosures section" gives a body:
   `## Recent executor disclosures`, an empty line and that body.
10. Only when "Manual edits section" gives a body: `## Manual edits`, an
    empty line and that body.

Sections 7 to 10 are written as their bodies give them, not trimmed. Their
bodies read `read_history` of the root, the archived snapshots among them,
`read_manual_edits` of the root and `task_outcomes` over those snapshots
with the ownership rust-specs `read_capability_ownership` reads from
`<root>/openspec/specs`. When `read_history` fails, `plan` SHALL fail with
`Cannot read the archive: <error>` and write no change folder. A prompt
written with no active failure equals the one TypeScript writes.

#### Scenario: Prompt sections
- **WHEN** `PlanFeature::at(1792584000000)` runs `plan` with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n`, written with `\n` escapes, and which holds the row's files
- **THEN** the new folder's `plan-prompt.md` is the row's text, written with `\n` escapes, where `<brief>` is the new `brief.md` trimmed, `<specs>` is the third section's heading, empty line and sentence with no line after them, and `<record>` is `## This repository's record\n\nThis repository's measured record is too small (fewer than 5 tasks).`:

| Files | Prompt |
|---|---|
| none | `# Planning a change for osq\n\n# Change: 001 - A\nChange ID: 001\nChange Folder: 001-a\n\n<specs>\n\n## Brief\n\n<brief>\n\n<record>` |
| `PLANNER.md` holding `\n  Plan well.\n\n`, and folders `openspec/specs/zeta/` and `openspec/specs/eta/` and the file `openspec/specs/readme.md` | `Plan well.\n\n# Change: 001 - A\nChange ID: 001\nChange Folder: 001-a\n\n<specs>\n\n- openspec/specs/eta/spec.md\n- openspec/specs/zeta/spec.md\n\n## Brief\n\n<brief>\n\n<record>` |
| `decisions/001-x.md` holding `---\nstatus: proposed\napplies_to: all\nrule: R.\n---\n# 1. X\n` | `# Planning a change for osq\n\n# Change: 001 - A\nChange ID: 001\nChange Folder: 001-a\n\n<specs>\n\n## Brief\n\n<brief>\n\n<record>` |
| `decisions/007-x.md` holding `---\nstatus: accepted\napplies_to: [beta]\nrule: R.\n---\n# 7. X\n` | `# Planning a change for osq\n\n# Change: 001 - A\nChange ID: 001\nChange Folder: 001-a\n\n<specs>\n\n## Architecture Decisions\n\nRead in full every ADR that applies to all, and every ADR that applies to a capability this change writes. Name each governing capability ADR in the proposal's ## Decisions section.\n\n- ADR 007: X. Applies to: beta. Rule: R. Path: decisions/007-x.md\n\n## Brief\n\n<brief>\n\n<record>` |

#### Scenario: Archive that cannot be read
- **WHEN** `plan --next` runs on a root whose queue holds one item and whose archived change `001-x` holds a task stream `.run/events/1.jsonl` with the line `not json`
- **THEN** it fails with a message that starts `Cannot read the archive: `, and `openspec/changes/` holds no new folder

### Requirement: TypeScript plan parity
The files `plan` writes into the new change folder and its output SHALL be
the ones TypeScript writes and prints for the same repository on the same
UTC date, byte for byte, where TypeScript's are the folder
`createQueueChange` writes under `DEFAULT_CONFIG` with no planner model,
without its `.run/` folder, its `plan-prompt.md` holding
`buildOpeningPrompt`'s prompt with no steering section, and the handoff
`formatPlanHandoff` gives with the next step `readNextStep` reads for the
new folder.

#### Scenario: Golden change folder
- **WHEN** `PlanFeature::at(1792584000000)` runs `plan` with the args `--next` on a fresh scratch copy of `tests/fixtures/plan-repo`, whose queue holds the items `alpha`, landed, `beta`, which depends on and fixes `alpha`, and `gamma`, which depends on `beta`, and which holds a rejected change `004-old-idea`, a `PLANNER.md`, two living specs and accepted, proposed and ignored decision files
- **THEN** the root's `openspec/changes/` holds the new folder `005-beta`, which holds exactly the files of `tests/fixtures/plan-created/005-beta`, which TypeScript wrote for the same fixture, each equal byte for byte, and the output equals `tests/fixtures/plan-created/handoff.txt` with each `<root>` replaced by the scratch copy's path shown with `display()`

### Requirement: Repository record section
The body of the prompt's `## This repository's record` section SHALL be
the one TypeScript's
`formatRepositoryRecordBody(getRepositoryRecord(root, config), config)` in
`src/core/report/report.ts` gives, with every size taken from the
`Config.planning.record` that `load_config(root)` returns:
`minimum_tasks`, `recent_changes` and `dead_outcomes`, by default 5, 20
and 10. The plan feature writes none of these numbers itself.

- The window is the `recent_changes` archived snapshots with the highest leading
  number, ties by folder name, folders with no leading number after the
  numbered ones by name.
- A measured task is a task of a window snapshot, in window order and
  then task order, whose outcome has `start_scope_files`. Its scope files
  are the number of `scope_hash_paths` when it has them, else
  `start_scope_files`; its acceptance lines are the task plan's
  `acceptance` count; its generation is legacy without
  `start_scope_resolver`, resolver 2 when it is 2, and neither otherwise.
- With fewer than `minimum_tasks` measured tasks the body is
  `This repository's measured record is too small (fewer than <minimum_tasks> tasks).`
- Otherwise it is these lines joined by `\n`:
  - `First-attempt passes: <passed>/<measured>`, counting the measured
    tasks whose `first_attempt_passed` is true.
  - `Largest first-attempt pass: <folder>/<task> "<title>" (scope files: <n>, acceptance lines: <n>)<label>`
    for the passing task with the most scope files, then the most
    acceptance lines, then the lower change leading number and the lower
    task number, among the resolver 2 measured tasks when there is one,
    else among the legacy ones; `<label>` is ` [resolver 2 scope]` or
    ` [legacy scope]` by the generation used. With no such task the line
    is `Largest first-attempt pass: unavailable`.
  - `Median task duration: <duration>`, the median of the measured tasks'
    `measured_ms` in seconds, the mean of the middle two for an even
    count, rounded to two decimals half up, then shown as TypeScript's
    `formatDuration` shows it: `0s` at zero, whole seconds rounded half
    up, `<s>s` under a minute, else `<m>m <s>s`, or `<m>m` when the
    seconds are 0. Without any `measured_ms` it is
    `Median task duration: unavailable`.
  - `Dead outcomes:`, then one line `- <folder>, <task title>, <reason>`
    per dead event of a window snapshot's task streams, in window order,
    task order and line order, the first `dead_outcomes`, `<reason>` trimmed or
    `unknown` when blank; or the one line `  (none)` without any.

#### Scenario: Repository record bodies
- **WHEN** `plan --next` runs on a root holding the row's archived changes, built under `CARGO_TARGET_TMPDIR`
- **THEN** the record section's body is the row's:

| Archive | Body |
|---|---|
| none | `This repository's measured record is too small (fewer than 5 tasks).` |
| 4 measured tasks, all passing | `This repository's measured record is too small (fewer than 5 tasks).` |
| 5 measured legacy tasks, none passing, none with an `end` measure, no dead event | `First-attempt passes: 0/5\nLargest first-attempt pass: unavailable\nMedian task duration: unavailable\nDead outcomes:\n  (none)` |
| 5 measured tasks of `001-a` titled `T<n>`, tasks 1 and 2 passing legacy tasks with 9 scope files, task 2 with more acceptance lines, task 3 a passing resolver 2 task with 1 scope file and 2 acceptance lines, measured 30, 90 and 600 seconds, and task 4 dead with reason `verify_red` | `First-attempt passes: 3/5\nLargest first-attempt pass: 001-a/3 "T3" (scope files: 1, acceptance lines: 2) [resolver 2 scope]\nMedian task duration: 1m 30s\nDead outcomes:\n- 001-a, T4, verify_red` |
| 5 measured passing legacy tasks of `001-a`, all with 2 scope files and one acceptance line, measured 1, 2, 3 and 4 seconds | `First-attempt passes: 5/5\nLargest first-attempt pass: 001-a/1 "T1" (scope files: 2, acceptance lines: 1) [legacy scope]\nMedian task duration: 3s\nDead outcomes:\n  (none)` |
| 21 archived changes `001-a` to `021-a`, each one measured task that died with `timeout`, plus 12 dead events in `021-a` | `First-attempt passes: 0/20` first, and exactly 10 dead lines, all of `021-a` |

#### Scenario: Configured record sizes
- **WHEN** `plan --next` runs on a root built under `CARGO_TARGET_TMPDIR` whose `osq.toml` holds the row's `[planning.record]` table, over the archive of the row
- **THEN** the record section's body is the row's:

| `[planning.record]` | Archive | Body |
|---|---|---|
| `minimumTasks = 6` | 5 measured legacy tasks, none passing | `This repository's measured record is too small (fewer than 6 tasks).` |
| `minimumTasks = 1` | 1 measured legacy task, not passing, no `end` measure, no dead event | `First-attempt passes: 0/1\nLargest first-attempt pass: unavailable\nMedian task duration: unavailable\nDead outcomes:\n  (none)` |
| `minimumTasks = 1`, `recentChanges = 2` | 3 archived changes `001-a` to `003-a`, each one measured task that died with `timeout` | `First-attempt passes: 0/2` first, and exactly two dead lines, of `003-a` then `002-a` |
| `deadOutcomes = 1` | the 21-change archive of "Repository record bodies" | exactly 1 dead line, of `021-a` |

### Requirement: History hints section
The body of the prompt's `## What history says` section SHALL be the one
TypeScript's `formatHistoryHints` in `src/core/report/history-hints.ts`
gives under the `Config.planning.history` that `load_config(root)` returns
(`minimum_tasks`, `recent_tasks` and `max_characters`, by default 30, 100
and 1500, TypeScript's `DEFAULT_PLANNING_HISTORY`), over the
`task_outcomes` rows whose `attempts` is at least 1.

- With fewer than `minimum_tasks` such rows there is no body and no section.
- The window is the `recent_tasks` newest rows: the higher change leading number
  first, numbered changes before the others, which go by change name from
  the last; then the higher task number, and tasks that are not numbers by
  task text.
- The lines are, in this order, each present only when one of its groups
  holds a row, the groups with rows written `<label> <passed>/<rows>` and
  joined by `, `, `<passed>` counting rows whose `first_attempt` is 1:
  `Counts from the last <window rows> archived tasks that ran, from the osq query table task_outcomes. They describe this project's history; nothing enforces them.`
  (always present), `First attempt by scope files: ` with `1-2`, `3-4`,
  `5-8` and `over 8` by `scope_files`, a row without one in none;
  `First attempt by verify kind: ` with `one`, `several`, `suite` and
  `other`; `First attempt by tests.modify: ` with `true` (1) and `false`;
  `First attempt by shared scope: ` with `shared` (1) and `not shared`;
  `First attempt by position: ` with `first task` (1) and `later task`;
  and `Most common last dead reasons: ` with at most three non-empty
  `dead_reason` values as `<reason> <rows>`, most rows first and then by
  name, or `none` without any (always present).
- Lines are kept in order while their length, counted in UTF-16 code
  units as JavaScript counts it, with one `\n` between kept lines, stays
  within `max_characters`; the body is the kept lines joined by `\n`, and none when
  even the first line does not fit.

#### Scenario: History hint bodies
- **WHEN** `plan --next` runs on a root whose archive gives the row's `task_outcomes` rows that ran, built under `CARGO_TARGET_TMPDIR`
- **THEN** the history section is the row's:

| Rows that ran | History section |
|---|---|
| 29 | none |
| 30, every row in change `001-a` with 3 scope files, verify `node --test a.test.ts`, no tests.modify, unshared scope, all passing and no dead reason | `Counts from the last 30 archived tasks that ran, from the osq query table task_outcomes. They describe this project's history; nothing enforces them.\nFirst attempt by scope files: 3-4 30/30\nFirst attempt by verify kind: one 30/30\nFirst attempt by tests.modify: false 30/30\nFirst attempt by shared scope: not shared 30/30\nFirst attempt by position: first task 1/1, later task 29/29\nMost common last dead reasons: none` |
| 101 tasks in changes `001-a` to `101-a`, one each, where `001-a`'s task alone has 9 scope files | the counts line names `the last 100`, and the scope line holds no `over 8` group |
| 30 tasks whose dead reasons are `timeout` 2, `blocked` 2, `verify_red` 2 and `crashed` 1 | the last line is `Most common last dead reasons: blocked 2, timeout 2, verify_red 2` |

#### Scenario: Configured history sizes
- **WHEN** `plan --next` runs on a root built under `CARGO_TARGET_TMPDIR` whose `osq.toml` holds the row's `[planning.history]` table, over an archive of 3 tasks that ran, every row in change `001-a` and passing
- **THEN** the history section is the row's:

| `[planning.history]` | History section |
|---|---|
| none | none |
| `minimumTasks = 3` | present, its counts line naming `the last 3` |
| `minimumTasks = 3`, `recentTasks = 2` | present, its counts line naming `the last 2` |
| `minimumTasks = 3`, `maxCharacters = 148` | only the counts line, which is 148 code units long |

### Requirement: Disclosures section
The body of the prompt's `## Recent executor disclosures` section SHALL be
the one TypeScript's `formatRecentDisclosures` in
`src/core/report/recent-disclosures.ts` gives under the
`Config.planning.disclosures` that `load_config(root)` returns
(`recent_changes` and `max_characters`, by default 3 and 4000,
TypeScript's `DEFAULT_PLANNING_DISCLOSURES`).

- The changes are the `recent_changes` archived snapshots the record's window puts
  first. Each disclosure of each, in their order, gives one entry per
  non-empty section, in the order `deviated`, `missing_context` and
  `outside_scope`, shown as `deviated`, `missing context` and
  `outside scope`:
  `<folder> task <task>, <shown name>:\n` and the section's lines, split
  on `\n` or `\r\n`, each prefixed `> ` and joined by `\n`.
- Without any entry there is no body and no section.
- Entries are kept while their total length, in UTF-16 code units and not
  counting separators, stays within `max_characters`. The first entry that does not
  fit is cut to the larger of what is left and 11, and nothing follows
  it: when it is longer than that limit, its first `limit - 11` code
  units with trailing `\n` removed, then `[truncated]`, or `[truncated]`
  alone when nothing is left before it.
- The body is
  `Executor claims from result files, not verified facts. Check them against the code before relying on them.`,
  an empty line, and the kept entries joined by an empty line.

#### Scenario: Disclosure bodies
- **WHEN** `plan --next` runs on a root holding the row's archived changes and result files, built under `CARGO_TARGET_TMPDIR`
- **THEN** the disclosures section is the row's, where `<claim>` is the claim sentence above:

| Archive | Disclosures section |
|---|---|
| `001-a` with `.run/results/1.md` holding only `## Changed` | none |
| `001-a` with `.run/results/2.md` holding `## Deviated\n\nUsed a map.\nSecond line.\n\n## Outside scope\n\nA bug.\n` | `<claim>\n\n001-a task 2, deviated:\n> Used a map.\n> Second line.\n\n001-a task 2, outside scope:\n> A bug.` |
| `001-a` to `004-a`, each with `.run/results/1.md` holding `## Missing context\n\nNo <folder>.\n` | `<claim>\n\n004-a task 1, missing context:\n> No 004-a.\n\n003-a task 1, missing context:\n> No 003-a.\n\n002-a task 1, missing context:\n> No 002-a.` |
| `001-a` with `.run/results/1.md` holding a `## Deviated` section of 5000 `x` | `<claim>\n\n001-a task 1, deviated:\n> ` then `x` up to 3989 code units in all, then `[truncated]` |

#### Scenario: Configured disclosure sizes
- **WHEN** `plan --next` runs on a root built under `CARGO_TARGET_TMPDIR` whose `osq.toml` holds the row's `[planning.disclosures]` table, over the archive of the row
- **THEN** the disclosures section is the row's, where `<claim>` is the claim sentence above:

| `[planning.disclosures]` | Archive | Disclosures section |
|---|---|---|
| `recentChanges = 1` | `001-a` to `004-a`, each with `.run/results/1.md` holding `## Missing context\n\nNo <folder>.\n` | `<claim>\n\n004-a task 1, missing context:\n> No 004-a.` |
| `maxCharacters = 20` | `001-a` with `.run/results/1.md` holding a `## Deviated` section of 5000 `x` | `<claim>\n\n001-a tas[truncated]` |

### Requirement: Manual edits section
The body of the prompt's `## Manual edits` section SHALL be the one
TypeScript's `formatManualEditsSection` in
`src/core/report/manual-edits-section.ts` gives.

- A record's open capabilities are those of its `capabilities` for which
  no archived snapshot has a delta of that capability and an archive time
  later than the record's `kept_at`: both compared as `timestamp_ms` reads
  them when both read, else as text, and a snapshot without an archive
  time is never later.
- Each record with an open capability, in `read_manual_edits` order,
  gives the line
  `- <kept_at> <open capabilities joined by ", ">: <first line of the comment> (<paths joined by ", ">)`.
- Without any line there is no body and no section. The body is
  `Edits a human kept with osq manual after the last change that wrote these capabilities. When this change writes one of them, bring its spec in line with the edit.`,
  `\n` and the lines joined by `\n`.

#### Scenario: Manual edit bodies
- **WHEN** `plan --next` runs on a root holding the archived change `001-a` with a delta for `alpha`, archived at `2026-10-02T00:00:00.000Z`, and the row's records in `openspec/manual/`
- **THEN** the manual edits section is the row's, where `<intro>` is the intro sentence above:

| Records | Manual edits section |
|---|---|
| none | none |
| kept `2026-10-01T00:00:00.000Z`, capabilities `alpha` | none |
| kept `2026-10-03T00:00:00.000Z`, capabilities `alpha` and `beta`, paths `src/a.rs` and `src/b.rs`, comment `Fixed it.\n\nMore.` | `<intro>\n- 2026-10-03T00:00:00.000Z alpha, beta: Fixed it. (src/a.rs, src/b.rs)` |
| kept `2026-10-01T00:00:00.000Z`, capabilities `alpha` and `beta`, paths `src/a.rs`, comment `Kept.` | `<intro>\n- 2026-10-01T00:00:00.000Z beta: Kept. (src/a.rs)` |
| kept `2026-10-03T00:00:00.000Z`, no capabilities | none |

### Requirement: TypeScript prompt sections parity
The sections `plan` writes after `## Brief` SHALL be the ones TypeScript's
`buildOpeningPrompt` appends after its base prompt for the same
repository under `DEFAULT_CONFIG`, byte for byte.

#### Scenario: Golden history sections
- **WHEN** `PlanFeature::at(1792584000000)` runs `plan` with the args `--next` on a fresh scratch copy of `tests/fixtures/sections/plan-history`, which holds seven archived changes with 37 tasks, their event streams and result files, and three manual edit records
- **THEN** the new folder's `plan-prompt.md`, from `\n\n## This repository's record` on and without that leading empty line, equals `tests/fixtures/sections/plan-history.md`, which TypeScript printed for the same fixture

#### Scenario: Golden archive sections
- **WHEN** the corpus test `tests/prompt_sections_corpus.rs`, ignored by default, builds a scratch root under `CARGO_TARGET_TMPDIR` that holds this repository's archived change folders numbered 001 to 251 and its `openspec/manual/` records kept before `2026-10-21T16:00:00.000Z`, each file hard-linked or else copied, and a queue with one item, and runs `plan --next` on it
- **THEN** the new folder's `plan-prompt.md`, from `\n\n## This repository's record` on and without that leading empty line, equals `tests/fixtures/sections/archive.md`, which TypeScript printed for this repository's archive on 2026-10-21

### Requirement: Steering lookup
`plan <id>` SHALL read the root's config with rust-config `load_config` and
list the changes it may steer. With `vcs.enabled` off, they are rust-storage
`list_changes` of the root. With it on, they are rust-storage
`list_tree_changes` of rust-storage `change_trees` of the root, with one
candidate per entry of rust-vcs `worktree_list` of a `GitVcs` at the root
with the config's `timeouts`, and no stacked folders. A change is matched
when rust-core `parse_change_id` reads the id with `slug` false into an id
that names its folder, as rust-core "Change ids" says, taking the matches
from rust-storage `changes_named` as rust-storage "Change id lookup" says,
and read with rust-storage `read_change`. An id `parse_change_id` refuses matches no
change; for `plan <name> --brief <file>` it is then a name for a new
change and is not refused.

`plan <id>` SHALL steer the first active change that matches; else, with
vcs on, the first archived change that matches, sits in a tree that names
it, and has a trigger. Its steering triggers are those TypeScript's
`deriveSteering` gives, in its order: none unless `.run/approved` exists;
then the change trigger of `.run/regressed/change.md`, `conflict` for
`sync_conflict`, `requirement_changed` for `requirement_changed` and
`regression` for `verify_red`, `verify_path_missing` or `sync_verify_red`;
then each task file's trigger in task order, `regression` for a regressed
marker unless its reason is `scope_regression` and `verification_passed`
is `true`, else, for a task with no done marker, `blocked` for a dead marker
whose reason is `blocked` or `entry_missing` and `stuck` for one whose
`stuck` is `true`.

When the active change that matches has no trigger, no `.run/approved` and a
`brief.md`, `plan` SHALL do what "Prepare again" says. When no change
matches, or the active change that matches sits in the root and has neither
a trigger nor a plan to prepare again, `plan` SHALL fail with
`No active change matching "<id>" needs a plan or steering.`
and write nothing, or, when `parse_change_id` refuses the id, with the
`ChangeIdError`'s display. When the active change that matches sits in a tree that
names it and has no trigger, `plan` SHALL fail with
`<folder> is approved and needs no steering; osq plan <id> reopens an approved change only when it needs steering`,
`<id>` being the folder's leading digits, and write nothing. When
`read_change` fails, `plan` SHALL fail with `Cannot read <folder>: <error>`,
and a config or git error SHALL fail `plan` with its display, each writing
nothing.

#### Scenario: Nothing to steer
- **WHEN** `plan` runs with the row's id on a copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** it gives a `Failed` error for the command `plan` with the row's message, and every file in the copy is unchanged:

| Id | Message |
|---|---|
| `8` | `No active change matching "8" needs a plan or steering.` |
| `99` | `No active change matching "99" needs a plan or steering.` |

#### Scenario: Steering refuses an id that is not a change id
- **WHEN** `plan` runs with the row's id on a copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** it gives a `Failed` error for the command `plan` with the row's message, and every file in the copy is unchanged:

| Id | Message |
|---|---|
| `8]` | `"8]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `009-unapproved-x` | `No active change matching "009-unapproved-x" needs a plan or steering.` |

### Requirement: Steering prompt
`plan <id>` on a change with triggers SHALL write `plan-prompt.md` into the
change's folder, in whichever tree it sits, as TypeScript's `planCommand`
writes it: the "Plan prompt" sections for the root and the change, with no
landed dependencies, the change's own `brief.md`, and the proposal's
`title`, or the id as given when the proposal has none; then an empty line
and the steering section TypeScript's `buildSteeringSection` gives, with no
newline at the end. The section's lines are:

- `## Steering`, an empty line, and
  `osq halted this change and asks you to revise its plan.`;
- per trigger, an empty line,
  `### <target> <trigger> (<reason>)`, `<target>` being `change` or
  `task <n>`, then `Evidence: <marker path>`, an empty line, and the
  marker's frontmatter body, trimmed, between two lines of three
  backticks. The marker is `.run/regressed/<target>.md` for a change or a
  regression and `.run/dead/<n>.md` otherwise, its path the change folder
  joined with it. With vcs on, a `requirement_changed` trigger's lines are
  followed by one block per changed requirement: an empty line,
  `#### <capability>: <requirement> on <branch>`, an empty line, then the
  requirement's `raw` text at `<branch>` between two lines of three
  backticks, or `Removed on <branch>.` when `<branch>` has no such
  requirement;
- an empty line, then
  `The change runs in <tree root>; read its code there. Edit only <change folder>.`;
- when a trigger is `conflict`, `requirement_changed`, or a `regression`
  with the reason `sync_verify_red`:
  `Approval merges <branch> into osq/<folder>, keeps each done task whose files did not conflict, and reopens the tasks that own a conflicted file and every task after them.`
  when one is `conflict`, else
  `Approval merges <branch> into osq/<folder> without running verify; add a task that makes the merged tree pass.`;
- `Approval stops the change for planning when a conflicted file lies in the change folder or no task's scope holds it, so give each conflicted file an owning task. Revise any task the conflict shows is wrong.`
  when a trigger is `conflict`, else
  `Done tasks stay done: <ids>. Add a task for new work instead of rewriting a done one.`,
  `<ids>` being the task ids with a done marker and no regressed marker,
  joined by `, `, or `none`;
- ``Run `osq lint <id>` and fix every finding. A human runs `osq approve <id>`, and the run continues from the first task that is not done.``,
  `<id>` being the folder's leading digits.

`<tree root>` is the root of the tree the change sits in. `<branch>` is
`main` with vcs off; with vcs on it is rust-vcs `default_branch` of a
`GitVcs` at the tree root with the config's `timeouts`, falling back to the
config's `vcs.defaultBranch`, else `main`. The changed requirements are
those TypeScript's `changedRequirements` gives: for each folder under the
change's `specs/`, sorted by name, whose `spec.md` reads, the names of its
rust-specs `parse_delta` `modified` blocks, then `removed`, then `renamed`
sources, each kept when the requirement's `raw` text in rust-specs
`parse_living_spec` of `openspec/specs/<capability>/spec.md` differs
between the base and `<branch>`, both read with rust-vcs `show`, a missing
file or requirement counting as no text. The base is the trimmed text of
`.run/requirements-base`, else of `.run/base`, when one is not blank; with
neither, the base side has no text. With vcs off no requirement block
follows a `requirement_changed` trigger.

#### Scenario: Steering equals TypeScript's
- **WHEN** `plan` runs with the row's id on a new copy of `crates/features/plan/tests/fixtures/steer-project/`, a copy of `openspec/changes/278-rust-plan-steer/fixture/steer-project/`
- **THEN** the output equals `<golden>.out.txt` and the change folder's `plan-prompt.md` equals `<golden>.prompt.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, a copy of `openspec/changes/278-rust-plan-steer/golden/`, with the copy's root written `<root>`, and no other file in the copy changes:

| Id | Golden |
|---|---|
| `1` | `blocked-001` |
| `002` | `stuck-002` |
| `003-regression` | `regression-003` |
| `4` | `conflict-004` |
| `5` | `requirement-005` |
| `6` | `sync-red-006` |
| `7` | `many-007` |
| `10` | `untitled-010` |

### Requirement: Steering handoff
After writing `plan-prompt.md`, `plan <id>` SHALL return the "Plan
handoff" text for the change with the next step
`dead (needs steering) — osq plan <id>`, `<id>` being the folder's leading
digits, and `<folder path>` being the path of the change's folder in the
tree it sits in. The `/osq-plan` line follows when
`<root>/.claude/commands/osq-plan.md` is a file in the root `plan` runs on.

#### Scenario: Steering handoff with the slash command
- **WHEN** `plan` runs with the id `1` on a new copy of `crates/features/plan/tests/fixtures/steer-project/` that also holds the file `.claude/commands/osq-plan.md`
- **THEN** the output is `blocked-001.out.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, with the copy's root written `<root>`, followed by an empty line, `In Claude Code, /osq-plan 001 does the same.` and a newline

### Requirement: Steering in worktrees
With vcs on, `plan <id>` SHALL steer a change that sits in an osq worktree,
active or archived, and an active change in the root, as TypeScript's
`osq plan <id>` does with git on, by the "Steering lookup", "Steering
prompt" and "Steering handoff" requirements.

#### Scenario: Steering in worktrees equals TypeScript's
- **WHEN** a test builds the scratch repository `openspec/changes/291-rust-plan-steer-worktrees/golden/print-steer-worktree-goldens.mjs.txt` describes, from `crates/features/plan/tests/fixtures/steer-worktrees/`, a copy of `openspec/changes/291-rust-plan-steer-worktrees/fixture/steer-worktrees/`, and runs `plan` with the row's id on `<scratch>/repo`
- **THEN** the output equals the row's `<golden>.out.txt` and the row's change folder's `plan-prompt.md` equals `<golden>.prompt.txt` in `crates/features/plan/tests/fixtures/steer-worktrees-golden/`, a copy of `openspec/changes/291-rust-plan-steer-worktrees/golden/`, with the scratch folder written `<scratch>`:

| Id | Change folder | Golden |
|---|---|---|
| `1` | `<scratch>/trees/001-blocked/openspec/changes/001-blocked` | `blocked-001` |
| `002` | `<scratch>/trees/002-requirement/openspec/changes/002-requirement` | `requirement-002` |
| `3` | `<scratch>/trees/003-land-stop/openspec/changes/archive/003-land-stop` | `land-stop-003` |
| `5` | `<scratch>/repo/openspec/changes/005-conflict` | `conflict-005` |

#### Scenario: Healthy worktree change
- **WHEN** a test builds the same scratch repository and runs `plan` with the id `4` on `<scratch>/repo`
- **THEN** it gives a `Failed` error for the command `plan` with the message `004-healthy is approved and needs no steering; osq plan 004 reopens an approved change only when it needs steering`, and `<scratch>/trees/004-healthy/openspec/changes/004-healthy/plan-prompt.md` does not exist

### Requirement: Plan print
With `--print`, `plan` SHALL do what it does without it, except that it
writes no `plan-prompt.md` and returns as its output the prompt it would
have written there, followed by one newline, in place of the handoff "Plan
handoff", "Steering handoff" or "Plan from a brief" names. It still writes
every other file of a new change folder.

#### Scenario: Printed next prompt
- **WHEN** `PlanFeature::at(1792584000000)` runs `plan` with the row's args on a fresh scratch copy of `tests/fixtures/plan-repo`
- **THEN** the output is the bytes of `tests/fixtures/plan-created/005-beta/plan-prompt.md` followed by `\n`, and the new folder `005-beta` holds exactly the files of `tests/fixtures/plan-created/005-beta` other than `plan-prompt.md`, each equal byte for byte:

| Args |
|---|
| `--next`, `--print` |
| `-p`, `--next` |

#### Scenario: Printed steering prompt
- **WHEN** `plan` runs with the args `001`, `--print` on a new copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** the output is `blocked-001.prompt.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, with each `<root>` written as the copy's root shown with `display()`, followed by `\n`, and every file in the copy is unchanged

### Requirement: Plan from a brief
`plan <name> --brief <file>` SHALL plan a new change from a brief as
TypeScript's `osq plan <name> --brief <file>` in `src/cli/plan.ts` does
under `DEFAULT_CONFIG` with no planner model, in this order:

1. When an active change of the "Steering lookup" candidates matches the
   name, `plan` SHALL do what `plan <name>` without `--brief` does, and
   read no brief.
2. When an archived change of those candidates matches the name, `plan`
   SHALL fail with TypeScript's `refuseFinishedChange` message,
   `<folder> has <state>, so osq plan <name> has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.`,
   `<state>` being `landed` when `vcs.enabled` is on and the default branch
   rust-vcs `GitVcs::default_branch` gives holds
   `openspec/changes/archive/<folder>` by `GitVcs::path_exists`, and
   `archived` otherwise.
3. When the name is all ASCII digits and no change of `list_changes`,
   active, archived or rejected, matches it, `plan` SHALL fail with
   TypeScript's `refuseNumberName` message,
   `osq plan <name> names no change, and a number is not a name for a new change. Plan the next queue item with osq plan --next, or start a change with osq plan <name> --brief <file> and a descriptive name.`
4. The brief is read: all of the process's standard input for `-`, else
   the file at the root joined with `<file>`. When it cannot be read,
   `plan` SHALL fail with `Cannot read brief <file>: <error>`, `<file>` as
   given and `<error>` the IO error's display.
5. The slug is the name as TypeScript's `slugify` makes it: lowercased,
   each run of characters other than `a` to `z` and `0` to `9` replaced by
   one `-`, and leading and trailing `-` removed. An empty slug fails
   `plan` with `Spec name cannot be empty`.
6. The change number is the one "Next change number" gives, and the folder
   is `<number>-<slug>` in `<root>/openspec/changes`.

`plan` SHALL write into that folder the `proposal.md`, `tasks.md` and
`tasks/1.md` "Change folder files" names, with the proposal's title line
`title: <name>`, or `title: ` and the name as a JSON text when rust-storage
`frontmatter_string` does not read the plain line back as the name, and its
`depends_on: []` line unchanged; the `brief.md`
"Brief file text" names; and, as "Plan prompt" says, `plan-prompt.md` with
no landed dependencies, its `<title>` being the proposal's `title` as
rust-storage `frontmatter_string` reads it, or the name when it gives
none, as TypeScript falls back to the name. It writes no `.run/` folder.
It SHALL return the "Plan handoff" text for the new folder, with the next
step `unplanned` and the change number as its id. The name in each of these
steps is trimmed.

#### Scenario: Golden brief change
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the row's args on a fresh scratch copy of `tests/fixtures/plan-repo` that also holds `brief-in.md`, a copy of `tests/fixtures/brief-created/brief-in.md`
- **THEN** the root's `openspec/changes/` holds the new folder `005-add-dark-mode`, which holds exactly the row's files of `tests/fixtures/brief-created/005-add-dark-mode`, which TypeScript wrote for the same fixture, each equal byte for byte, and the output equals the row's golden in `tests/fixtures/brief-created/` with each `<root>` replaced by the scratch copy's path shown with `display()`:

| Args | Files | Golden |
|---|---|---|
| `Add dark mode!`, `--brief`, `brief-in.md` | every file | `handoff.txt` |
| `Add dark mode!`, `--brief`, `brief-in.md`, `--print` | every file but `plan-prompt.md` | `print.txt` |

#### Scenario: Brief from standard input
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the args `Add dark mode!`, `--brief`, `-` in a process whose standard input holds the bytes of `tests/fixtures/brief-created/brief-in.md`, on a fresh scratch copy of `tests/fixtures/plan-repo`
- **THEN** the new folder `005-add-dark-mode` holds exactly the files of `tests/fixtures/brief-created/005-add-dark-mode`, each equal byte for byte, and the output equals `tests/fixtures/brief-created/handoff.txt` with each `<root>` replaced by the scratch copy's path

#### Scenario: Brief refusals
- **WHEN** `plan` runs with the row's args on a new scratch root that holds the row's files and `b.md` holding `Do it.\n`
- **THEN** it gives a `Failed` error for the command `plan` whose message is the row's, or starts with it when the row says so, and `openspec/changes/` holds no new folder:

| Args | Files | Message |
|---|---|---|
| `001`, `--brief`, `b.md` | `openspec/changes/archive/001-a/proposal.md` holding `---\ntitle: A\n---\n` | `001-a has archived, so osq plan 001 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |
| `001`, `--brief`, `b.md` | the same, and `osq.toml` holding `[vcs]\nenabled = true\nauthor = "osq <osq@example.com>"\n`, all committed on `main` of a new git repository at the root | `001-a has landed, so osq plan 001 has nothing to reopen. Start new work with an item in openspec/queue.md and osq plan --next, or with osq plan <name> --brief <file>.` |
| `7`, `--brief`, `b.md` | none | `osq plan 7 names no change, and a number is not a name for a new change. Plan the next queue item with osq plan --next, or start a change with osq plan <name> --brief <file> and a descriptive name.` |
| `!!!`, `--brief`, `b.md` | none | `Spec name cannot be empty` |
| `x`, `--brief`, `nope.md` | none | starts with `Cannot read brief nope.md: ` |

#### Scenario: Brief name of an active change
- **WHEN** `plan` runs with the args `001`, `--brief`, `nope.md` on a new copy of `crates/features/plan/tests/fixtures/steer-project/`
- **THEN** the output is `blocked-001.out.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, with the copy's root written `<root>`, as `plan` with the args `001` gives

#### Scenario: Brief change names
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the row's name, `--brief` and `b.md` on a new scratch root that holds only `b.md` holding `Do it.\n`
- **THEN** it creates the row's folder in `openspec/changes/`, whose `proposal.md` line 2 is the row's title line and whose `plan-prompt.md` holds the row's change line:

| Name | Folder | Title line | Change line |
|---|---|---|---|
| `  Fix the Login page ` | `001-fix-the-login-page` | `title: Fix the Login page` | `# Change: 001 - Fix the Login page` |
| `Fix: login` | `001-fix-login` | `title: "Fix: login"` | `# Change: 001 - Fix: login` |

### Requirement: Brief file text
The `brief.md` of a change planned from a brief SHALL be the text
TypeScript's `formatBriefContent` in `src/cli/plan-queue.ts` gives with no
planner model, no metadata and the current time's UTC date: the brief is
trimmed, and its frontmatter read with rust-specs `parse_frontmatter`, an
unreadable frontmatter counting as none, so that the whole trimmed brief
is the body. Then `brief.md` is `---`, one line `<key>: <value>` per
frontmatter key in its order, with `planner` given the value `null` and
`date` the date where the frontmatter has them, then `planner: null` and
`date: <date>` for those it lacks, in that order, then `---`, an empty
line, the body trimmed and one newline. A value is written as
TypeScript's `String` writes the value YAML gives: a string as it is, a
whole number in decimal, a decimal number in its shortest form, `true`,
`false` and `null`.

#### Scenario: Brief texts
- **WHEN** `PlanFeature::at(1792843200000)` runs `plan` with the args `x`, `--brief`, `b.md` on a new scratch root whose `b.md` holds the row's brief, written with `\n` escapes
- **THEN** the new folder's `brief.md` is the row's text, written with `\n` escapes, which TypeScript wrote for the same brief:

| Brief | brief.md |
|---|---|
| `Do the thing.\n` | `---\nplanner: null\ndate: 2026-10-24\n---\n\nDo the thing.\n` |
| `---\nn: 007\nok: yes\nt: true\nz: ~\nf: 1.50\n---\nB\n` | `---\nn: 7\nok: yes\nt: true\nz: null\nf: 1.5\nplanner: null\ndate: 2026-10-24\n---\n\nB\n` |
| `---\nplanner: me\ndate: 2020-01-01\nowner: x\n---\n\n  Body.  \n\n` | `---\nplanner: null\ndate: 2026-10-24\nowner: x\n---\n\nBody.\n` |
| `---\n: bad: [\n---\nB\n` | `---\nplanner: null\ndate: 2026-10-24\n---\n\n---\n: bad: [\n---\nB\n` |

### Requirement: Red default branch
`plan --next` SHALL mark an active failure, as "Next queue item" step 1
gives it, as showing a red default branch when the failing change's own
files record one of these:

- its target is a task whose dead marker's reason is `baseline_red`;
- its target is a task whose dead marker's reason is `change_verify_red`,
  and rust-storage `read_dead_output` of the change folder and the task
  gives an output whose paths are not empty and are all outside the
  change's scope;
- its target is a task whose dead marker's reason is `blocked`, and
  rust-storage `read_retry_context` of the change folder and the task gives
  the reason `change_verify_red` and an output whose paths are not empty and
  are all outside the change's scope.

Every other failure, a regressed target included, shows no red default
branch.

An output's paths are its tokens, split at whitespace and at each of
`` ` ``, `'`, `"`, `(`, `)`, `,` and `:`, that hold a `/`. Each token is
normalized: a leading `./` is dropped, every empty and every `.` segment is
dropped, and each `..` segment is dropped together with the segment before
it. A token that is then empty, starts with `/`, or still holds a `..`
segment is dropped. The rest are kept, once each, when `<root>/<path>` is a
file, `<root>` being the project root `plan` runs on. A path is outside the
change's scope when rust-core `scope_covers_path` gives false for it and
the patterns of every task file's `scope` in the change, in task order.

The check reads only paths and scope patterns, never a test runner's own
output format, so it is the same for every language.

#### Scenario: Failures that show a red default branch
- **WHEN** `plan` runs with the args `--next` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n`, written with `\n` escapes, that holds the files `src/in.rs` and `tests/out.rs`, and that holds the active change `001-a` whose `brief.md` frontmatter is `queue_item: a`, whose `proposal.md` frontmatter is `title: P`, whose `tasks/1.md` frontmatter is `title: T` and `scope: ["src/**"]`, and which holds the row's markers, where `<cvr>` is a marker whose frontmatter is `reason: change_verify_red` and whose body is the given text
- **THEN** it gives the row's result, where `red` is a `Failed` error for the command `plan` with the message `Queue planning is blocked by a red default branch:\n  - 001 1 (<reason>): osq retry 001 1`, `<reason>` being the reason of `.run/dead/1.md`, and the root holds no new change folder, and `plans` is an `Output` with the new folder `002-b`:

| Markers | Result |
|---|---|
| `.run/dead/1.md` whose frontmatter is `reason: baseline_red` | red |
| `.run/dead/1.md` holding `<cvr>` with `panicked at tests/out.rs:3:9\n` | red |
| `.run/dead/1.md` holding `<cvr>` with ``at `./src/../tests/out.rs:3` and (tests/out.rs)\n`` | red |
| `.run/dead/1.md` holding `<cvr>` with `error in src/in.rs:1 and tests/out.rs:2\n` | plans |
| `.run/dead/1.md` holding `<cvr>` with `see gone/x.rs and ../tests/out.rs\n` | plans |
| `.run/dead/1.md` holding `<cvr>` with `/tmp/tests/out.rs failed\n` | plans |
| `.run/dead/1.md` holding `<cvr>` with no body | plans |
| `.run/dead/1.md` whose frontmatter is `reason: blocked`, `.run/events/1.jsonl` holding a `retry` event with the data `{"target":"1","reason":"change_verify_red","attempt":2}`, and `.run/dead/1.1.md` holding `<cvr>` with `panicked at tests/out.rs:3:9\n` | red |
| `.run/dead/1.md` whose frontmatter is `reason: blocked`, and no event file | plans |
| `.run/dead/1.md` whose frontmatter is `reason: verify_red` and whose body is `panicked at tests/out.rs:3:9\n` | plans |
| `.run/regressed/1.md` whose frontmatter is `reason: change_verify_red` and whose body is `panicked at tests/out.rs:3:9\n` | plans |

#### Scenario: Only failures that show a red default branch are named
- **WHEN** the same root also holds the active change `003-old` whose `brief.md` frontmatter is `queue_item: old`, with `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P`, and `.run/dead/1.md` whose frontmatter is `reason: crashed`, and `001-a`'s `.run/dead/1.md` frontmatter is `reason: baseline_red`
- **THEN** `plan --next` gives a `Failed` error for the command `plan` with the message `Queue planning is blocked by a red default branch:\n  - 001 1 (baseline_red): osq retry 001 1`

### Requirement: Active failures section
When "Next queue item" step 1 gives any failure and `plan --next` does not
refuse, `plan` SHALL write `## Active failures`, an empty line and this
body into the prompt, after `## Brief` and its brief and before
`## This repository's record`: the line
`These changes failed and wait for a retry; the item planned here does not need them.`,
then one line per failure, in failure order,
`- <id> <target> (<reason>): osq retry <id> <target>`, joined by newlines.
Without a failure the prompt holds no such section.

#### Scenario: Active failures in the prompt
- **WHEN** `PlanFeature::at(1792584000000)` runs `plan` with the args `--next`, `--print` on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n`, written with `\n` escapes, and the row's active changes, each with a `proposal.md` whose frontmatter is `title: P` and `tasks/1.md` and `tasks/2.md`
- **THEN** the output holds `\n\n## Brief\n\n`, the new brief trimmed, then the row's text, written with `\n` escapes, and then `## This repository's record`:

| Changes | Text |
|---|---|
| none | `\n\n` |
| `001-a` with brief `queue_item: a` and `.run/dead/2.md` whose frontmatter is `reason: crashed`, and `007-old` with brief `queue_item: old` and `.run/regressed/1.md` | `\n\n## Active failures\n\nThese changes failed and wait for a retry; the item planned here does not need them.\n- 001 2 (crashed): osq retry 001 2\n- 007 1 (regressed): osq retry 007 1\n\n` |

### Requirement: Named next item
`plan --next <slug>` SHALL plan the queue item with that slug instead of the
first eligible one, as TypeScript's `pickQueueRow` in
`src/core/status/queue-pick.ts` does, with the same new folder, files,
prompt, `--replan` rule and handoff that "Next queue item" gives the first
eligible item. The slug is taken as given, and an empty slug names no item.

#### Scenario: Named next items
- **WHEN** `plan` runs with the row's args on a root whose `openspec/queue.md` holds `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n`, written with `\n` escapes, and the row's change folders, each with a `brief.md` whose frontmatter names the row's item, and each active one with `tasks/1.md` and a `proposal.md` whose frontmatter is `title: P`
- **THEN** it gives the row's result: a new folder means an `Output`, and the root's `openspec/changes/` holds that folder, whose `brief.md` frontmatter has the row's item as `queue_item`; a message means a `Failed` error for the command `plan` with that message, written with `\n` escapes, and no new folder:

| Args | Folders | Result |
|---|---|---|
| `--next`, `c` | none | new folder `001-c` |
| `--next`, `c`, `--print` | none | new folder `001-c` |
| `--next`, `missing` | none | `Queue item "missing" is not in the queue.` |
| `--next`, `a` | active `001-a`, unapproved | `Queue item "a" already has change 001 (planned).` |
| `--next`, `b` | none | `Queue item "b" is waiting on a.` |
| `--next`, `a` | rejected `001-a` | `Queue item "a" has 1 rejected attempt(s) and no active plan. Re-run with --replan to create a new attempt.` |
| `--next`, `a`, `--replan` | rejected `001-a` | new folder `002-a` |

### Requirement: Plan run checks
`plan <id> --run`, with or without `--worker`, SHALL first load the root's
rust-config and then refuse with `FeatureError::failed` for the command
`plan`, checking in this order:

1. `vcs.enabled` is `false`: `` `osq plan --run` needs vcs.enabled ``;
2. rust-config `planner_named` is `false`:
   `` `osq plan --run` needs a [planner] table with harness and model in osq.toml ``,
   as ADR 033 decision 2 says;
3. rust-config "Startable harnesses" says osq cannot start the planner's harness:
   `` `osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names <harness> ``;
4. no active change folder in the checkout, `<root>/openspec/changes/`,
   matches the id as rust-core `parse_change_id` reads it:
   `` No change matching "<id>" in the checkout for osq plan --run ``;
5. the folder holds `.run/approved`:
   `` <folder> is approved; osq plan --run plans an unapproved change only ``;
6. the folder holds no `plan-prompt.md`:
   `` <folder> has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first ``.

A change folder that needs steering is approved, so the fifth check refuses
it, and steering it stays the handoff of "Steering lookup".

#### Scenario: Plan run refusals
- **WHEN** a test runs `plan` with `001`, `--run` and, in a second run, `--worker` as well, on a scratch git repository whose `osq.toml` and active change `001-a` are the row's
- **THEN** both runs give `Failed` for `plan` with the row's message, and neither writes `.run/plan-run.md` or starts a process:

| `osq.toml` | `001-a` | Message |
|---|---|---|
| `[planner]` pi with a model, no `[vcs]` | unapproved, with `plan-prompt.md` | `` `osq plan --run` needs vcs.enabled `` |
| `[vcs]` enabled, `[executor]` pi | unapproved, with `plan-prompt.md` | `` `osq plan --run` needs a [planner] table with harness and model in osq.toml `` |
| `[vcs]` enabled, `[planner]` codex with a model | unapproved, with `plan-prompt.md` | `` `osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names codex `` |
| `[vcs]` enabled, `[planner]` pi with a model | no such folder | `` No change matching "001" in the checkout for osq plan --run `` |
| `[vcs]` enabled, `[planner]` pi with a model | approved | `` 001-a is approved; osq plan --run plans an unapproved change only `` |
| `[vcs]` enabled, `[planner]` pi with a model | unapproved, no `plan-prompt.md` | `` 001-a has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first `` |

### Requirement: Plan run worker
`plan <id> --run --worker [--notes <text>]` SHALL run one headless planner
for the change "Plan run checks" accepts, in this process, as ADR 019
decisions 4 to 7 say for a change in the checkout. It SHALL:

1. write `.run/plan-run.md` through rust-storage `write_plan_run` with the
   outcome `running`, no changed paths, `at` now and this process's pid, and
   append the `plan_asked` event of "Planner talk";
2. make the scratch tree `.planning/<folder>` in the folder that holds
   rust-vcs `stacked_root`'s folder: remove any folder there and prune
   git's worktree records, add a worktree of the checkout's `HEAD` there
   with `worktree_add(<path>, "HEAD")`, run `vcs.prepare` in it when set,
   as approve does, with the harnesses kernel's `run_verify`, and replace
   `openspec/changes/<folder>/` in it with the change folder's files
   outside `.run/`;
3. start the planner with the runners kernel's `run_task`, role `Planner`,
   task `planner`, the change's `plan-prompt.md` text followed, when
   `--notes` is given, by what "Planner talk" adds, the scratch tree's root as the working directory, the harness rust-harnesses
   `named_harness` builds for the planner, which for opencode runs the planner's `agent`, the planner's harness and model, the task
   timeout and stall of `timeouts`, and each event the harness gives
   appended, when it comes and with the time it came, as one line to the change folder's
   planner's event stream through rust-storage `ChangeState::append_event`;
4. copy back every file under the scratch change folder outside `.run/`
   whose bytes differ from the change folder's, and remove every file of
   the change folder outside `.run/` the scratch folder no longer has.
   `changed` is their change-folder-relative paths, sorted, written with
   `/`;
5. remove the scratch tree's folder and prune git's worktree records,
   whatever happened after it was made;
6. decide the outcome: `failed` when a step above failed or the planner
   could not start, was paused or exited non-zero, `timed_out` when it hit
   its timeout, `unchanged` when `changed` is empty, and `planned`
   otherwise, with the failure's message or the harness's error as
   `output`;
7. append a `plan_ran` event to the change folder's
   own event stream through `append_event`, with that outcome,
   the planner's harness and model, the run's whole seconds as
   `duration`, the exit code when the planner exited, `changed` and any
   `output`;
8. for `planned`, leave the `running` record for rust-lint "Plan run lint
   reaction", which `run_command` delivers the event to when this command
   ends; for any other outcome, write the record with that outcome,
   `changed`, `at` now, no pid, the text of rust-storage
   `change_folder_seal` as `hash`, and `output` as the detail.

A file is outside `.run/` when rust-storage `is_state_path` says that its path
from the change folder is not osq's state, so a deeper folder named `.run` is
copied like any other.

It SHALL return an `Output` of the one line
`Planner for <folder>: <outcome>` whatever the outcome, and an error only
for a check of "Plan run checks". The changed files stay whatever the
outcome. It never approves, commits or runs a task.

#### Scenario: Worker outcomes
- **WHEN** a test runs `plan` with `001`, `--run` and `--worker` on a scratch git repository whose `osq.toml` names `[planner]` pi with model `m`, `[vcs]` enabled with `worktreeRoot` a scratch folder, and `[pi]` `bin` a fake pi that acts out the row's mode in its working directory, with an unapproved change `001-a` holding `plan-prompt.md`
- **THEN** the output line, the change folder, its `plan_ran` line and its record are the row's, the scratch tree's folder no longer exists, and `git worktree list` names the checkout only:

| Fake pi mode | Output | Change folder after | `plan_ran` | Record |
|---|---|---|---|---|
| writes `tasks/2.md` and changes `proposal.md` | `Planner for 001-a: planned` | holds the new `tasks/2.md` and `proposal.md` | `planned`, changed `proposal.md`, `tasks/2.md`, exit code 0 | `running` with this process's pid |
| changes nothing and exits 0 | `Planner for 001-a: unchanged` | unchanged | `unchanged`, no changed paths | `unchanged`, hash the folder's seal text |
| changes `proposal.md` and exits 1 | `Planner for 001-a: failed` | holds the changed `proposal.md` | `failed`, changed `proposal.md`, exit code 1 | `failed`, changed `proposal.md` |
| removes `tasks/1.md` | `Planner for 001-a: planned` | has no `tasks/1.md` | `planned`, changed `tasks/1.md` | `running` with this process's pid |

#### Scenario: Notes reach the planner
- **WHEN** the worker runs as in "Worker outcomes" with `--notes` `keep it small` and a fake pi that writes the prompt it was given to a file outside the repository
- **THEN** that prompt is the change's `plan-prompt.md` text followed by `\n\n## Notes from the human\n\nkeep it small\n\n` and the closing line of "Planner talk"

#### Scenario: A planner on another harness
- **WHEN** the worker runs as in "Worker outcomes" with a `[planner]` of `opencode` and then of `claude`, with the model `m` and a fake program that writes its arguments to `asked.txt` in the change folder
- **THEN** both give `Planner for 001-a: planned`, a `plan_ran` line with that harness, the model `m` and the changed path `asked.txt`, and no scratch tree, and only opencode's arguments hold `--agent` and `osq-planner`

### Requirement: Plan run start
`plan <id> --run [--notes <text>]` without `--worker` SHALL start the
worker detached and return, as ADR 019 decision 3 says. After "Plan run
checks", it SHALL refuse with `FeatureError::failed` for `plan` and
`` a planner is already running for <folder> since <at> `` when rust-storage
`read_plan_run`, with the proc root `/proc`, gives a `running` record, with
`<at>` written `YYYY-MM-DD HH:MM UTC`. Otherwise it SHALL start the plan
feature's program with the arguments `plan`, `<folder>`, `--run`,
`--worker` and, when given, `--notes` and its text, in the root, in a new
process group, with no stdin and with stdout and stderr appended to the
change folder's `.run/logs/plan-run.log`, and not wait for it. It SHALL
then write `.run/plan-run.md` with the outcome `running`, no changed paths,
`at` now and the started process's pid, and return the line
`Planner started for <folder> (pid <pid>). Its outcome goes to openspec/changes/<folder>/.run/plan-run.md.`

The plan feature's program is the running executable, as
`std::env::current_exe` gives it, unless the feature was built with
`PlanFeature::with_program(path)`, which tests use.

#### Scenario: Start a planner
- **WHEN** a test runs `plan` with `001` and `--run`, and in a second case also `--notes` `keep it small`, on the repository of "Worker outcomes", with a feature built with a program that writes its arguments to a file and exits
- **THEN** the output is `Planner started for 001-a (pid <pid>). Its outcome goes to openspec/changes/001-a/.run/plan-run.md.` for the started pid, the record is `running` with that pid, and the program's arguments are `plan`, `001-a`, `--run`, `--worker`, followed in the second case by `--notes` and `keep it small`

#### Scenario: One planner at a time
- **WHEN** a test runs `plan` with `001` and `--run` on that repository while `001-a`'s `.run/plan-run.md` is `running` with the pid of the test process and at `2026-11-21T10:05:00.000Z`
- **THEN** it gives `Failed` for `plan` with `a planner is already running for 001-a since 2026-11-21 10:05 UTC`, starts no program and leaves the record unchanged

### Requirement: Queue approve
`queue approve` SHALL do what TypeScript's `osq queue approve` does. It
SHALL read `openspec/queue.md` as `queue` does, failing with the same
`FeatureError::failed` message `queue` gives when the file is missing or an
item does not parse, and then write nothing. Otherwise it SHALL write the
queue approval record with rust-storage `write_queue_approval`, giving every
item's slug and its "Queue item hash" in queue order, the approver, and the
current time written as JavaScript's `toISOString()` writes it, then remove
the autopilot stop with rust-storage `remove_autopilot_stop`, which is no error
when there is none. The approver is `<name>
<<email>>`, read from the git config keys `user.name` and `user.email` of
the project's git root, each empty when unset, when the config has
`vcs.enabled`, and empty otherwise. Its text SHALL be `Approved <n> queue
items (<hash>)`, where `<n>` is the number of items and `<hash>` the
written record's hash, followed, when the config's `autopilot.enabled` is
false, by a newline and
`Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue`,
as TypeScript prints its autopilot line, with no newline at the end. A
config or git error SHALL fail with its display.

#### Scenario: Queue approved
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on a scratch project with no `osq.toml` whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n`, written with `\n` escapes
- **THEN** its output text is `Approved 2 queue items (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)\nAutopilot is off; set enabled under [autopilot] in osq.toml to run the queue`, and `openspec/.run/queue-approval.md` is `---\napproved_at: 2026-10-24T12:00:00.000Z\napprover: ""\nitems:\n  a: sha256:385b8f156be919cc75a6262828b52ed52ef80c2b3e96394d93e63e97008c4f9a\n  b: sha256:884fa3bd023c88ffc6894adb16ead4141e7aefe357eb3b53cbd9fd0d097d0519\n---\n`

#### Scenario: Queue approved with autopilot on
- **WHEN** `PlanFeature::at(1792843200000)` runs `queue` with the arg `approve` on the project of "Queue approved" with an `osq.toml` of `[autopilot]\nenabled = true`
- **THEN** its output text is `Approved 2 queue items (sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc)`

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

### Requirement: Autopilot planner starts
`queue --autopilot` SHALL run one autopilot planner step at the root, the
scheduled start ADR 033 decision 4 names, which rust-loop "Autopilot
starts" runs on every pass that may start it. It SHALL return an `Output`
whose text is the step's lines, each followed by a newline, or empty text
when it gives none, and SHALL, in this order:

1. read the root's `osq.toml` with rust-config `load_config`, failing with
   `FeatureError::failed` for `queue` and the `ConfigError`'s display;
2. when `autopilot.enabled` is false, give the line
   `Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue`
   and stop;
3. when rust-config `autopilot_blocker` gives a reason, give the line
   `Autopilot starts nothing: <reason>` and stop;
4. when rust-storage `read_autopilot_stop` gives a stop, give the line
   `Autopilot is stopped: <reason> — <command>` and stop;
5. when the root holds no `openspec/queue.md`, stop; when reading the queue
   and its states as `queue` does fails otherwise, write
   `openspec/.run/autopilot-stop.md` with rust-storage
   `write_autopilot_stop`, with the reason `queue_unreadable`, an empty
   item, no change, the command `osq queue approve`, `at` now and the
   message `queue` fails with as its detail, give the line
   `Autopilot stopped: queue_unreadable — osq queue approve` and stop;
6. when rust-storage `read_queue_approval` gives no approval, stop;
7. count the free slots: `autopilot.maxPlanners` minus the active change
   folders of the checkout, `<root>/openspec/changes/`, whose
   `read_autopilot_marker` gives a marker and whose `read_plan_run`, with
   the proc root `/proc`, gives a `running` record, and none when that is
   below one;
8. while a slot is free, start the planner of each active change folder of
   the checkout, in name order, whose marker reads and has no
   `planner_started_at` and which holds no `.run/approved`, so a step that
   stopped between making a change and starting its planner finishes;
9. while a slot is free, for each queue item in queue order whose state is
   `unplanned`, which has no unmet slug, and for which `item_approval`
   with its slug and "Queue item hash" gives `Approved`: make its change
   folder as `plan --next <slug>` does, with the same files, `plan-prompt.md`
   included, and the same refusals, passing over the item with no line
   and no file written when it refuses; then write the new folder's marker
   with `write_autopilot_marker`, with the item's slug, the queue
   approval's hash, `created_at` now and no other time, and start its
   planner.

Starting a planner SHALL do what `plan <folder> --run` does with no notes,
as "Plan run checks" and "Plan run start" say, failing the step with their
error, then rewrite the folder's marker with `planner_started_at` now, take
one slot and give the line `Autopilot started a planner for <folder>`.
Times are written as JavaScript's `toISOString()` writes them, from the
feature's clock. The step writes no file but those this requirement names,
so a step that starts nothing changes nothing.

#### Scenario: Autopilot steps that start nothing
- **WHEN** `PlanFeature::at(1795946400000)` runs `queue` with the arg `--autopilot` on a scratch git repository whose `osq.toml` and other files are the row's, where `<on>` is `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` and the queue is `## [a] A\n\nDepends on: nothing\n\nA.\n`
- **THEN** its output text is the row's, written with `\n` escapes, and the repository holds no new change folder and no new file under `openspec/.run/`:

| `osq.toml` | Other files | Output |
|---|---|---|
| none | the queue, approved | `Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue\n` |
| `[autopilot]\nenabled = true\n[vcs]\nenabled = true` | the queue, approved | `Autopilot starts nothing: osq.toml names no planner; add a [planner] table with harness and model\n` |
| `<on>` | the queue, approved, and `openspec/.run/autopilot-stop.md` with `reason: not_approved`, `item: a`, `command: osq queue approve` and `at: 2026-11-29T10:00:00.000Z` | `Autopilot is stopped: not_approved — osq queue approve\n` |
| `<on>` | no queue | empty |
| `<on>` | the queue, not approved | empty |

#### Scenario: Autopilot plans approved items
- **WHEN** `PlanFeature::at(1795946400000)`, built with a program that writes its arguments to a file and exits, runs `queue` with the arg `--autopilot` on a scratch git repository whose `osq.toml` is `[autopilot]\nenabled = true\nmaxPlanners = <n>\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true` with `worktreeRoot` a scratch folder and the row's `<n>`, and whose `openspec/queue.md` is `## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: nothing\n\nD.\n`, after `queue approve` ran there and `d`'s body was then changed to `D changed.`
- **THEN** its output is one line `Autopilot started a planner for <folder>` per folder of the row, in order; each such folder holds the files `plan --next <slug>` makes, `plan-prompt.md` included, a `running` plan-run record with the started pid, and a marker with its item, the queue approval's hash, `created_at` and `planner_started_at` both `2026-11-29T10:00:00.000Z`; and the program's arguments were `plan`, `<folder>`, `--run` and `--worker` for each:

| `<n>` | Folders |
|---|---|
| 1 | `001-a` |
| 2 | `001-a`, `002-c` |
| 3 | `001-a`, `002-c` |

#### Scenario: Live planners take slots
- **WHEN** the step runs as in "Autopilot plans approved items" with the row's `<n>` on that repository after one step with `<n>` 1 made `001-a`, whose plan-run record the test then rewrites as `running` with the test process's pid
- **THEN** its output and new folders are the row's:

| `<n>` | Output | New folders |
|---|---|---|
| 1 | empty | none |
| 2 | `Autopilot started a planner for 002-c\n` | `002-c` |

#### Scenario: A change without a planner start is finished
- **WHEN** the step runs as in "Autopilot plans approved items" with `<n>` 1 on that repository whose only change is an unapproved `001-a` for the item `a` holding `plan-prompt.md` and the row's marker
- **THEN** its output and the program's calls are the row's:

| Marker | Output | Program calls |
|---|---|---|
| `planner_started_at` absent | `Autopilot started a planner for 001-a\n` | one, with `plan`, `001-a`, `--run`, `--worker` |
| `planner_started_at` set, and `.run/plan-run.md` `failed` with the folder's seal text as hash | empty, and `002-c` is not made | none |

#### Scenario: Unreadable queue stops autopilot
- **WHEN** the step runs as in "Autopilot plans approved items" with `<n>` 1 on that repository after its `openspec/queue.md` was rewritten to `## [a]\n`, and then runs a second time
- **THEN** the first output is `Autopilot stopped: queue_unreadable — osq queue approve\n`, `openspec/.run/autopilot-stop.md` is `---\nreason: queue_unreadable\nitem: ""\ncommand: osq queue approve\nat: 2026-11-29T10:00:00.000Z\n---\n<message>\n`, where `<message>` is the message `queue` fails with for that queue, and the second output is `Autopilot is stopped: queue_unreadable — osq queue approve\n`

### Requirement: Prepare again
For an unapproved change in the root that holds a `brief.md`, `plan <id>`
SHALL build the prompt "Plan prompt" describes again, from the change's
`brief.md` as it is now and from today's `PLANNER.md`, specs, decisions and
history, and write only that change's `plan-prompt.md`. The title is the
proposal's, or the folder's name without one. The dependencies are the
proposal's `depends_on` ids that name an archived change in the root, in
their order. The section `## Active failures` is left out. The output SHALL
be the text of "Plan handoff" with the next step `unapproved`, and with
`--print` "Plan print" applies.

#### Scenario: A plan prepared again
- **WHEN** `plan --next` makes `005-beta` in a copy of `tests/fixtures/plan-repo`, its `plan-prompt.md` is overwritten with `old`, and `plan` runs with `5`, then after the same overwrite with `005-beta --print`, then with `5` once `.claude/commands/osq-plan.md` exists
- **THEN** the first and third run write the prompt `plan --next` wrote, byte for byte, and no other file; their output is that of `plan --next` with `next: unapproved`, the third one with the Claude Code line; and the second one prints the prompt and leaves `old`

#### Scenario: A plan without a readable proposal
- **WHEN** `plan 9` runs on a change `009-bare` with only a `brief.md`, and again when its `proposal.md` has no title and the `depends_on` `["77", 3, "x]"]`
- **THEN** the prompt holds `# Change: 009 - 009-bare`, `Change ID: 009`, `Change Folder: 009-bare`, no dependencies, and the brief

### Requirement: Plan file operations
The plan feature SHALL offer five operations on one file or on the list of files
of a change that waits for approval, each marked as a tool and without a path,
before those of "Plan file set operations". Each takes a
`change`, the change's id or full folder name, and answers with a text:

| Operation | Access | Further inputs | Answer |
|---|---|---|---|
| `list_files` | `Read` | none | one path per line, sorted |
| `read_file` | `Read` | `path` | the file's text |
| `write_file` | `Plan` | `path`, `text` | `wrote <path> (<bytes> bytes)` |
| `edit_file` | `Plan` | `path`, `old_text`, `new_text` | `edited <path>` |
| `delete_file` | `Plan` | `path` | `deleted <path>` |

They SHALL reach files only through rust-storage "Plan files".
`edit_file` SHALL replace `old_text` only when it occurs exactly once, and
otherwise change nothing. The change SHALL be an active one in the root that
rust-storage `find_change` finds and `awaits_approval`. Each refusal below
changes no file:

| Case | Error |
|---|---|
| an input is missing or not a text | `usage`, `<name> must be a string` |
| `old_text` is empty | `usage`, `old_text is empty` |
| the change is approved or archived, in the root, a worktree or a stacked folder | `conflict`, `change <folder> is approved; only an unapproved change's files move` |
| no change matches, or only a rejected one | `not_found`, rust-storage `ChangeLookupError`'s text |
| storage finds no file | `not_found`, its text |
| storage refuses in another way | `conflict`, its text |
| `old_text` does not occur | `conflict`, `old_text not found in <path>` |
| `old_text` occurs more than once | `conflict`, `old_text occurs <n> times in <path>` |

#### Scenario: Plan file operation data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** the first five are those of the first table, in that order, each a tool with the access and inputs of its row and no path

#### Scenario: Plan files of a change that waits
- **WHEN** `write_file` writes `hå` to `tasks/1.md` of `001-demo`, and `list_files`, `read_file`, `delete_file` and `read_file` again run for it by the ids `001` and `1`
- **THEN** they answer `wrote tasks/1.md (3 bytes)`, `proposal.md` and `tasks/1.md`, `hå`, `deleted tasks/1.md`, and the error `file not found: tasks/1.md`

#### Scenario: Plan file edits
- **WHEN** `proposal.md` holds `a b b` and `edit_file` runs with the row's `old_text` and the `new_text` `c`
- **THEN** it gives the row's result:

| `old_text` | Result | `proposal.md` after |
|---|---|---|
| `a` | `edited proposal.md` | `c b b` |
| `z` | `old_text not found in proposal.md` | `a b b` |
| `b` | `old_text occurs 2 times in proposal.md` | `a b b` |
| empty | `old_text is empty` | `a b b` |

#### Scenario: Plan file refusals
- **WHEN** `write_file` runs for the approved `002-sealed`, the archived `003-old`, the rejected `004-no` and the id `x]`, with the path `../x.md`, and with the path `7`, a number, and the operation `move_file` is called
- **THEN** each gives the error of its case, `move_file` gives `unknown_operation`, and no file changes

#### Scenario: Plan files of a change in a worktree
- **WHEN** `read_file` runs in a git project for a change that sits approved in a worktree only
- **THEN** it gives `change 005-away is approved; only an unapproved change's files move`

### Requirement: Plan file set operations
The plan feature SHALL offer two more operations, before those of "Start change operation" and "Planner
talk", which move every file of a
change that waits for approval at once. They have no path and are no tools:

| Operation | Access | Inputs | Answer |
|---|---|---|---|
| `read_files` | `Read` | `change` | `{"folder": <name>, "files": {<path>: <text>}}` |
| `replace_files` | `Plan` | `change`, `files` | `{"folder": <name>, "files": <count>}` |

They SHALL reach files only through rust-storage "Plan file sets", and find the
change and refuse as "Plan file operations" does. A `files` that is not an
object of texts SHALL give a `usage` error, `files must be an object of path to
text`.

#### Scenario: Plan file set data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** both are there with the access and inputs of their row, no path and no tool

#### Scenario: A plan read and replaced
- **WHEN** a test reads the files of `001-a` by the id `1`, replaces them by its folder name with one other file, and reads them again
- **THEN** it gets the two files, then `{"folder":"001-a","files":1}`, then that one file, and the change's `.run/manifest.json` is still there

#### Scenario: Refused plan file sets
- **WHEN** a test makes the row's call in a project where `002-b` is approved
- **THEN** it gives the row's error, and no file changes:

| Call | Error ends with |
|---|---|
| `read_files` with no change | `change must be a string` |
| `read_files` or `replace_files` for `2` | `change 002-b is approved; only an unapproved change's files move` |
| `replace_files` with no `files`, a list, or a number as a text | `files must be an object of path to text` |
| `replace_files` with the path `../x` | `path outside the change folder: ../x` |

### Requirement: Planner talk
A person SHALL be able to talk with the planner of a change that waits for
approval, one planner run at a time. A run is still a new planner that knows
only its prompt, so osq tells it what was said before.

When a run starts, it SHALL append a `plan_asked` event to the change folder's
`.run/events/planner.jsonl`, with the run's time and the text of `--notes`, or
null without it. When `--notes` is given, the planner's prompt is the
`plan-prompt.md` text followed by these parts, each after an empty line:

1. when rust-storage `read_planner_talk` gave messages before this run, the
   line `## The conversation so far`, and for each message `The person:` or
   `You:`, an empty line and its text;
2. the line `## Notes from the human`, an empty line and the notes;
3. the closing line `When you are done, end with a short message to the person in plain words: what you changed, or the one question you need answered.`

Without `--notes` the prompt is the `plan-prompt.md` text alone.

The last operation of the plan feature SHALL be `talk`, with the summary `Read
what a person and the planner said about a plan`, `Access::Read`, the path
`changes/{change}/talk` and the input `change`. It is no tool. It answers
`{"messages": [{"from": "person" or "planner", "text": <text>, "at": <time>}]}`
from `read_planner_talk`, writes nothing, and finds the change and refuses as
"Plan file operations" does.

#### Scenario: A planner that remembers
- **WHEN** the worker runs three times on a change whose `plan-prompt.md` is `# Prompt`, with `--notes` `Make it small`, with `--notes` `Smaller` and without, where the planner first writes `Thinking.` and then `Answer <n>.` for its run
- **THEN** the first prompt has the notes and the closing line and no conversation; the second has `## The conversation so far` with the person's `Make it small` and `You:` with `Answer 1.`, then the new notes and the closing line; and the third is `# Prompt` alone

#### Scenario: Reading the conversation
- **WHEN** `talk` is called for a change before any run, after a run with the notes `Make it small` and one without, and for a change that does not exist, and the feature's operations are read
- **THEN** the first answers no message; the second the person's `Make it small`, the planner's `Answer 1.` and the planner's `Answer 2.`, the first with the time of its run; the third gives the error `list_files` gives for it; and `talk` is the last operation, with the access, path and input above

### Requirement: Start change operation
The plan feature SHALL offer the operation `start_change`, before `talk`, with
the summary `Start a new change from a title and a brief`, `Access::Plan`, the
path `new-change`, the inputs `title` and `brief`, and the mark of a tool. It is
for a caller without a terminal or a brief file: the dashboard and AI clients.

It SHALL write the folder that `plan <title> --brief <file>` writes for a file
with the brief's text, as "Plan from a brief" says, `plan-prompt.md` among it,
with each run of whitespace in the title as one space. It starts no planner, and
answers `{"folder": <name>}`. Each refusal below writes nothing:

| Case | Error |
|---|---|
| an input is missing or not a text | `usage`, `<name> must be a string` |
| the title's slug has no letter | `usage`, `title needs a letter from a to z` |
| the brief is only whitespace | `usage`, `brief is empty` |
| an active change of the "Steering lookup" candidates has the slug | `conflict`, `change <folder> has this title already` |

The last one keeps a form that is sent twice from starting two changes.

#### Scenario: Start change data
- **WHEN** a test reads the operations of `PlanFeature::new()`
- **THEN** `start_change` has the summary, access, path, inputs and mark above

#### Scenario: A change from the browser
- **WHEN** `start_change` runs on an empty root with the title `  Gateway:\n first  route ` and the brief `Do it.\n`, and `plan` with the name `Gateway: first route` and a brief file with that text on another, both with the same clock; and then `start_change` with the title `Second` on the first root
- **THEN** it answers `{"folder":"001-gateway-first-route"}`, both folders hold the same `proposal.md`, `tasks.md`, `tasks/1.md`, `brief.md` and, apart from the root's path, `plan-prompt.md`, whose change line is `# Change: 001 - Gateway: first route`, and the second answers `{"folder":"002-second"}`

#### Scenario: Changes that do not start
- **WHEN** `start_change` runs with no title, with no brief, with the titles ` 42 ` and `!!`, with a brief of whitespace, and with the title `Dark mode!`, in a project with the active change `003-dark-mode` and the archived `002-old-look`; and then with the title `Old look`
- **THEN** each of the first gives the error of its case and writes nothing, and the last answers `{"folder":"004-old-look"}`
