## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Plan feature
`osq-feature-plan` SHALL expose one public item, the struct `PlanFeature`,
which implements rust-core's `Feature`, holds no storage connection, as ADR
028 says, and derives `Clone`, `Copy`, `Debug`, `Default`, `PartialEq` and
`Eq`. `PlanFeature::new()`, which equals `PlanFeature::default()`, reads the
system clock at each run, and `PlanFeature::at(now_ms)` uses `now_ms`, in
epoch milliseconds, as the current time of every run. Its `name` SHALL be
`plan`, and its `commands` SHALL be exactly two, in this order: `queue`, with
the summary `print the read-only brief queue projection` and an empty usage,
and `plan`, with the summary
`prepare a change and hand off its opening prompt to your planning tool` and
the usage `--next [<slug>] [--replan] [--print] | <id> [--print] | <name> --brief <file> [--print]`.

#### Scenario: Plan feature commands
- **WHEN** a test reads the name and commands of `PlanFeature::new()`
- **THEN** the name is `plan`, and the commands are, in order:

| Name | Summary | Usage |
|---|---|---|
| `queue` | `print the read-only brief queue projection` | `` (empty text) |
| `plan` | `prepare a change and hand off its opening prompt to your planning tool` | `--next [<slug>] [--replan] [--print] \| <id> [--print] \| <name> --brief <file> [--print]` |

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

### Requirement: Plan arguments
A `plan` invocation SHALL read its arguments in order: `--replan`, and
`--print` or its short form `-p`, take no value; `--next` takes the argument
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

1. `--notes` given: `` `--notes` is valid only with `--run` ``, since Rust
   `plan` takes no `--run`;
2. `--next` and a name: `` `plan --next` cannot be combined with a change name ``;
3. `--next` and `--brief`: `` `plan --next` cannot be combined with --brief ``;
4. `--replan` without `--next`: `` `--replan` is valid only with `plan --next` ``;
5. neither `--next` nor a name: `` Provide a change name or use `plan --next` ``.

`--next` plans the next queue item, or with a slug the item "Named next
item" names, a name with `--brief` plans from a brief as "Plan from a
brief" says, and a name without `--brief` is the id "Steering lookup" names.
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
