# rust-loop Specification

## Purpose
The loop kernel schedules work: it reads a repository's active changes and asks core's scheduler which may start, as ADR 027 says. It is the watcher of the TypeScript version.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/loop/** -->
The rust-loop capability SHALL own the `osq-kernel-loop` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Loop crate ownership
- **WHEN** file ownership is resolved for the loop kernel
- **THEN** system maps `crates/kernel/loop/**` to rust-loop

### Requirement: Active schedule
`active_schedule(root)` in `osq-kernel-loop` SHALL give every active
change of the project at `root` its state, as ADR 027 says, by building
core's scheduler input from the change folders and calling core's
`schedule`. It reads the changes the storage kernel's `list_changes`
lists, each active one with `read_change`, and for each active change:

- its id is the snapshot's `id`;
- it is running when it is approved and at least one of its tasks is
  `done` or has a `started` count above 0;
- its dependencies are its proposal's `depends_on` ids, read with the
  specs kernel's `read_proposal`, in their order, none when it has no
  `proposal.md`; a dependency is done when an archived change has that
  id or that folder name;
- its files are `scope_files` over the scope entries of all its tasks, in
  task order, when it is approved, and none when it is not.

The running changes, in listing order, are core's `RunningChange`s, and
every other active change, in listing order, is a `QueuedChange`. The
result SHALL be an `ActiveSchedule` holding `changes`, one `ActiveChange`
per active change in listing order with its `id`, its `folder` and its
`state`, and `start`, the ids core's `schedule` starts. A state is an
`ActiveState`: `Running` for a running change, else `Queued` holding the
`ScheduleState` core gave it. `Running` SHALL display as `running`, and
`Queued` as its `ScheduleState`.

An error reading a change SHALL be a `LoopError`: `LoopError::Storage`
holding the storage kernel's error, or `LoopError::Specs` holding the
specs kernel's error for a `proposal.md` that exists but does not read.
Each displays as the error it holds.

#### Scenario: States of the fixture repository
- **WHEN** `active_schedule` reads `crates/kernel/loop/tests/fixtures/repo/`, whose only archived change is `001-landed` and whose active changes are below, each with a `proposal.md` and one `tasks/<n>.md` per task scope listed, and `.run/approved` when approved
- **THEN** each active change has the row's state, displayed as given, in this order, and `start` is `006`, `009`:

| Folder | Approved | Dependencies | Task scopes | Markers | State |
|---|---|---|---|---|---|
| `002-unapproved` | no | none | 1: `src/x.ts` | none | `needs approval` |
| `003-waiting` | yes | `001`, `004` | 1: `src/y.ts` | none | `waiting on 004` |
| `004-running` | yes | none | 1: `src/a.ts`; 2: `src/b.ts` | `.run/done/1` | `running` |
| `005-blocked` | yes | none | 1: `src/a.ts`, `src/b.ts` | none | `blocked by 004: src/a.ts, src/b.ts` |
| `006-glob` | yes | `001` | 1: `crates/kernel/demo/src/*.rs` | none | `ready` |
| `007-crate` | yes | none | 1: `crates/kernel/demo/tests/new.rs` | none | `blocked by 006: crates/kernel/demo` |
| `008-started` | yes | none | 1: `src/c.ts` | a `started` line in `.run/events/1.jsonl` | `running` |
| `009-nothing` | yes | none | 1: `docs/*.md` | none | `ready` |

#### Scenario: Project without changes
- **WHEN** `active_schedule` reads `crates/kernel/loop/tests/fixtures/missing/`, which does not exist
- **THEN** it returns no change and starts none

#### Scenario: Unreadable task file
- **WHEN** `active_schedule` reads `crates/kernel/loop/tests/fixtures/broken/`, whose active change `001-broken` holds a `tasks/1.md` whose frontmatter does not parse
- **THEN** it returns a `LoopError::Storage` whose display names that task file

#### Scenario: Active schedule of this repository
- **WHEN** `active_schedule` reads this repository's root
- **THEN** it succeeds, its changes are the active change folders `list_changes` lists, in that order, and every started id is a change whose state is `ready`

### Requirement: Command entry point
`run_command(features: &[Box<dyn Feature>], invocation: &Invocation) ->
CommandRun` in `osq-kernel-loop` SHALL be the one way an app runs a
command, as ADR 030 says. It calls `run` on the first feature whose
`commands()` lists the invocation's command, or gives
`FeatureError::unknown_command` with the command and calls no `run`. Then,
whatever the result, it delivers events for the invocation's `root` as
rust-loop "Event delivery" says. `CommandRun` SHALL be public, derive
`Debug`, `Clone`, `PartialEq` and `Eq`, and hold
`result: Result<Output, FeatureError>`,
`failures: Vec<ReactionFailure>`, the delivery failures in the order they
happened, and `warnings: Vec<String>`, the delivery warnings in the order
they happened.

#### Scenario: Commands through the entry point
- **WHEN** `run_command` runs the row's invocation with the test features `make`, which lists `make` and `fail`, and `other`, which also lists `make`, on a scratch root with no `openspec/` folder
- **THEN** it gives the row's result, no failures, no warnings, and calls only the row's `run`:

| Command | Result | Called |
|---|---|---|
| `make` | `make`'s `Output` | `make`'s `run` |
| `fail` | `make`'s `Failed` error | `make`'s `run` |
| `nope` | `UnknownCommand` error displayed `unknown command: nope` | none |

### Requirement: Delivered changes
Delivery SHALL read nothing when every feature's `reacts_to` is empty.
Otherwise it delivers to
each active change of the root, in listing order: with the root's rust-config
`load_config` refusing the file, to none; with `vcs.enabled` and a rust-vcs
`project_git_root`, to the active entries of rust-storage
`list_tree_changes` over `change_trees` built from the `worktree_list` of a
`GitVcs` at the root with the config's `timeouts` and no stacked folders;
otherwise to the active entries of `list_changes`. A failing worktree
listing SHALL give one `ReactionFailure` for the feature `delivery` and the
change `*`, with the `VcsError`'s display, and deliver nothing.

#### Scenario: Changes delivered to
- **WHEN** a test runs `run_command` with a feature listing `noop`, which writes nothing, and a feature `seen` reacting to `rejected` and recording each change it is called for, on a root holding active `001-a` and `002-b` and archived `000-z`, each holding `.run/events/change.jsonl` with one `rejected` line
- **THEN** `seen` is called for `001-a` then `002-b`, and never for `000-z`, and with no `seen` feature no `.run/delivered/` folder is made

### Requirement: Event delivery
For each delivered change, delivery SHALL take the change's lock, as
rust-loop "Delivery lock" says, then for each feature with a non-empty
`reacts_to`, in the order given, and each file of the change's
`.run/events/` whose name ends in `.jsonl`, in byte order of the names:

1. take the file's offset from the feature's cursor, or 0;
2. pass over the file when its size equals the offset, and give a failure
   `event file <name> is shorter than its cursor` when it is smaller, or
   `cursor of <name> is not at a line start` when the offset is above 0
   and the byte before it is not `\n`, delivering nothing more from that
   file;
3. read the bytes from the offset and take only up to the last `\n`; a
   last line with no `\n` is left for a later delivery;
4. for each complete line in order: pass over a line that rust-core
   `parse_event_line` refuses, adding the warning
   `<feature> passed over byte <offset> of <name> in <change>: <error>`,
   where `<offset>` is the line's first byte and `<error>` the
   `EventError`'s display; pass over a line whose event's kind the feature
   does not list, with no warning; otherwise call `react` with a
   `Reaction` of the root, the change
   folder and the envelope. On `Ok`, move the offset past the line and
   write the cursor. On `Err`, give a failure and stop delivering to this
   feature for this change, leaving the offset before the line;
5. at the end of the file, write the cursor when its offset moved.

Delivery makes one pass: an event a reaction appends is delivered by a
later call. A failure for one feature or change does not stop delivery to
the others.

A reaction may move its change folder away, as archive's does. After each
`react` returns, `Ok` or `Err`, when the change folder is no longer a
directory, delivery to that change SHALL end for every feature: it writes
no cursor, calls no further `react` for that change, and gives no failure
beyond the one a failing `react` gave. It SHALL never create the change
folder again.

#### Scenario: Delivery cases
- **WHEN** a test runs delivery for a feature `seen`, reacting to `rejected` and recording each event it is called with, on a scratch active change `001-a` whose `.run/events/` holds the row's files, where `R<n>` is a complete `rejected` line whose reason is `<n>` followed by `\n`
- **THEN** `seen` is called with the row's reasons in order, and the row's outcome holds:

| Files and cursor | Reasons | Outcome |
|---|---|---|
| `change.jsonl` holding `R1`, `R2`; no cursor | `1`, `2` | the cursor holds the file's size for `change.jsonl` |
| the same, then delivery runs again | `1`, `2` once in all | the second run calls nothing |
| `change.jsonl` holding `R1` and `R2` without its `\n` | `1` | the cursor holds the length of `R1`; after `\n` is appended, a second run gives `2` |
| `change.jsonl` holding `not json\n`, a `dead` line, `R3` | `3` | no failure, and the one warning `seen passed over byte 0 of change.jsonl in 001-a: line is not one JSON object` |
| `change.jsonl` holding `R1`, `R2`; the cursor set back to 0 after a first run | `1`, `2`, `1`, `2` | at least once: the rewound cursor delivers again |
| `1.jsonl` holding `R4`, `change.jsonl` holding `R5` | `4`, `5` | files in byte order of their names |
| `change.jsonl` holding `R1`; the cursor holds 999 for it | none | one failure whose message is `event file change.jsonl is shorter than its cursor` |
| `change.jsonl` holding `R1`, `R2`; the cursor holds 3 for it | none | one failure whose message is `cursor of change.jsonl is not at a line start`, and the cursor still holds 3 |

#### Scenario: One pass
- **WHEN** a feature reacting to `rejected` appends a `rejected` line to the change's `change.jsonl` each time it is called, and delivery runs once on a change holding one `rejected` line
- **THEN** the feature is called once, and a second delivery calls it once more

#### Scenario: Reaction moves the change
- **WHEN** delivery runs with a feature `mover` and then a feature `seen`, both reacting to `rejected`, on a scratch root whose active `001-a` holds `change.jsonl` with two `rejected` lines and whose active `002-b` holds one, where `mover` renames the folder `001-a` to `openspec/changes/archive/001-a` when it is called for `001-a`, returns the row's result, and does nothing for `002-b`
- **THEN** `mover` is called once for `001-a`, `seen` is never called for `001-a`, both are called once for `002-b`, `openspec/changes/001-a` does not exist, `openspec/changes/archive/001-a` holds no `.run/delivered` folder, and the failures are the row's, with no warning:

| `mover` returns | Failures |
|---|---|
| `Ok` | none |
| `Err` of `FeatureError::failed("mover", "no")` | one, for the feature `mover`, the event `rejected` and the change `001-a`, with the error's display |

### Requirement: Delivery cursor
A feature's cursor for a change SHALL be read and written through
rust-storage "Delivery cursors", which keeps it in the file
`.run/delivered/<feature name>` in the change folder: one JSON object
mapping each event file's name to its byte offset. A missing cursor file is
an empty object. A cursor file that is not such an object SHALL give a failure
`cursor <path relative to the change folder> is not valid` and deliver
nothing to that feature for that change.

#### Scenario: Cursor files
- **WHEN** delivery of the feature `seen` to `001-a` finds the row's cursor file
- **THEN** the row's outcome holds:

| Cursor file | Outcome |
|---|---|
| none, after delivering 12 bytes of `change.jsonl` | `.run/delivered/seen` holds `{"change.jsonl":12}\n` |
| `{"change.jsonl":12,"1.jsonl":0}\n` | it is read, and rewritten with sorted keys when an offset moves |
| `[1]\n` | one failure `cursor .run/delivered/seen is not valid`, and `seen` is not called |

### Requirement: Delivery lock
Delivery to a change SHALL first take the change lock of rust-loop "Change
lock" on the change folder with `WhenBusy::Skip` and the holder
`LockHolder::now(HolderKind::Command)`. It SHALL hold the lock until
delivery to that change ends, and take it once per change. A lock held by
another open handle, `LockOutcome::Skipped`, SHALL deliver nothing to that
change and give no failure and no warning, since the holder delivers. The same
holds when the lock cannot be taken because the change folder is gone: the
change was moved after delivery listed it, for example by its archive. Any other
`ChangeLockError::Io` SHALL give one failure for the feature `delivery`
whose message is `delivery lock of <change folder> could not be taken:
<error>`, with the error's message, and deliver nothing to that change.

#### Scenario: Held lock
- **WHEN** a test holds an exclusive lock on `001-a`'s `.run/delivery.lock` through its own handle and runs delivery with a feature reacting to `rejected`
- **THEN** it gives no failure and no warning, calls no `react`, and writes no cursor; after the test drops its handle, a second delivery calls `react`

#### Scenario: Lock error
- **WHEN** `001-a`'s `.run/delivery.lock` is a folder and delivery runs with a feature reacting to `rejected`
- **THEN** it gives one failure for the feature `delivery` and the change `001-a` whose message starts with `delivery lock of 001-a could not be taken: `, and calls no `react`

#### Scenario: A change moved before its turn
- **WHEN** `001-a` and `002-b` each hold a `rejected` event, and delivery runs with a feature whose reaction to `001-a` moves `002-b` into the archive
- **THEN** the feature is called only for `001-a`, delivery gives no failure and no warning, and `openspec/changes/002-b/` does not exist

### Requirement: Reaction failures
`ReactionFailure` SHALL be public, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `feature`, `event`, `change` and `message`, all `String`:
the feature's name, the event's type or empty for a failure that no event
caused, the change folder's name, and the message, which for a `react`
error is the `FeatureError`'s display. It SHALL display as
`<feature> could not handle <event> for <change>: <message>`, or
`<feature> could not deliver to <change>: <message>` when `event` is empty.

#### Scenario: Failure texts
- **WHEN** the failure in the row is displayed
- **THEN** it reads the row's text:

| Feature | Event | Change | Message | Text |
|---|---|---|---|---|
| `retry` | `rejected` | `001-a` | `retry failed: no` | `retry could not handle rejected for 001-a: retry failed: no` |
| `delivery` | empty | `001-a` | `delivery lock of 001-a could not be taken: no` | `delivery could not deliver to 001-a: delivery lock of 001-a could not be taken: no` |

### Requirement: Change lock
`take_change_lock(change: &Path, name: &str, holder: &LockHolder, when_busy: WhenBusy) -> Result<LockOutcome, ChangeLockError>`
in `osq-kernel-loop` SHALL be the one lock every writer of a change takes,
as ADR 031 section 3 decides. It opens `<change>/.run/delivery.lock`,
creating `.run/` and the file when missing but never the change folder, never truncating it on open and
never deleting it, and takes an exclusive lock on it with std
`File::try_lock`. `name` is the change folder's name, used in texts.

- When the lock is free, it SHALL replace the file's text with the
  holder record of `holder` and return `LockOutcome::Held(ChangeLock)`.
  The lock is held until the `ChangeLock` is dropped. A record left in the
  file by a process that no longer holds the lock never blocks: the lock
  is the truth, and the record is read only while another handle holds the
  lock.
- With `WhenBusy::Skip`, a lock another handle holds SHALL return
  `LockOutcome::Skipped` at once, whatever the record says. The loop and
  reaction delivery use it.
- With `WhenBusy::Wait { wait, retry }`, a lock another handle holds SHALL
  be decided by its record. A `task` or `verify` holder SHALL return
  `ChangeLockError::Busy` at once. A `command` holder, or a record that is
  empty or cannot be read, SHALL be tried again every `retry` until the lock
  is free or `wait` has passed since the first try; a free lock is taken as
  above, and a lock still held after `wait` SHALL return
  `ChangeLockError::Busy` with the record read on the last try.
  `WhenBusy::Wait` never returns `Skipped`.
- `WhenBusy::for_command(timeouts: &Timeouts)` SHALL give
  `WhenBusy::Wait` with `wait` rust-config's `timeouts.change_lock_wait` and
  `retry` its `timeouts.change_lock_retry`.
- Any IO error opening, locking, reading or writing the file SHALL return
  `ChangeLockError::Io { change, message }` with `name` and the error's
  display text.

`LockHolder`, `HolderKind`, `WhenBusy`, `LockOutcome`, `ChangeLock`,
`ChangeLockError` and `take_change_lock` SHALL be exported from the crate
root.

#### Scenario: Free lock
- **WHEN** `take_change_lock` runs on a change folder with no `.run/` folder, with `WhenBusy::Skip` and then, after the first lock is dropped, with `WhenBusy::Wait`, each with the holder `task`, pid 4242, since 1000
- **THEN** each returns `Held`, and while each is held `.run/delivery.lock` holds `{"kind":"task","pid":4242,"since":1000}` followed by a newline

#### Scenario: Holder kinds
- **WHEN** a test holds the lock of change `001-a` through its own handle, with the file holding the record of the row's holder, and `take_change_lock` runs with the holder `command`, pid 7, since 1200 and the row's mode, where `Wait` has `wait` 2 s and `retry` 50 ms
- **THEN** it returns the row's result within the row's time

| Holder record | Mode | Result | Time |
|---|---|---|---|
| `task`, pid 4242, since 475 | `Skip` | `Skipped` | under 1 s |
| `task`, pid 4242, since 475 | `Wait` | `Busy` with that holder and the age 725 s | under 1 s |
| `verify`, pid 4243, since 1170 | `Wait` | `Busy` with that holder and the age 30 s | under 1 s |
| `command`, pid 4244, since 1195 | `Wait` | `Busy` with that holder and the age 5 s | 2 s or more |
| an empty file | `Wait` | `Busy` with no holder and no age | 2 s or more |

#### Scenario: Wait ends when the lock is freed
- **WHEN** a test holds the lock of `001-a` with the record `command`, pid 4244, since 1195, drops its handle after 200 ms from another thread, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 5 s and `retry` 50 ms
- **THEN** it returns `Held` in under 5 s, and the file then holds the new holder's record

#### Scenario: Stale record without a lock
- **WHEN** `.run/delivery.lock` holds the record `task`, pid 4242, since 475 and no handle holds the lock, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 5 s and the holder `command`, pid 7, since 1200
- **THEN** it returns `Held` in under 1 s, and the file holds `{"kind":"command","pid":7,"since":1200}` followed by a newline

#### Scenario: Change lock IO error
- **WHEN** `.run/delivery.lock` of `001-a` is a folder and `take_change_lock` runs with either mode
- **THEN** it returns `ChangeLockError::Io` with `change` `001-a` and a message that is not empty

#### Scenario: Wait from config
- **WHEN** `WhenBusy::for_command` gets `Timeouts::default()`
- **THEN** it returns `WhenBusy::Wait` with `wait` 30 s and `retry` 100 ms

### Requirement: Change lock holder record
A `LockHolder` SHALL hold `kind: HolderKind`, `pid: u32` and `since: u64`,
the Unix time in whole seconds when the hold began, with public fields and
`LockHolder::new(kind, pid, since)`. `LockHolder::now(kind)` SHALL give the
current process's id and the current Unix time. `HolderKind` is `Task`,
`Verify` or `Command`, written `task`, `verify` and `command`. The record in
the lock file SHALL be one line of JSON with the keys `kind`, `pid` and
`since` in that order, followed by a newline. A record whose JSON is not
valid, whose `kind` is another word, or whose `pid` or `since` is missing or
not a non-negative integer SHALL be read as no holder.

#### Scenario: Holder records
- **WHEN** the lock file holds each text below while another handle holds the lock, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 100 ms and `retry` 50 ms
- **THEN** the `Busy` error carries the holder in the table

| File text | Holder |
|---|---|
| `{"kind":"verify","pid":12,"since":1100}\n` | `verify`, pid 12, since 1100 |
| `{"kind":"command","pid":13,"since":1150}` | `command`, pid 13, since 1150 |
| `{"kind":"agent","pid":12,"since":1100}\n` | none |
| `{"kind":"task","pid":-1,"since":1100}\n` | none |
| `{"kind":"task","since":1100}\n` | none |
| `not json` | none |

### Requirement: Change lock refusal
`ChangeLockError::Busy` SHALL carry the change name, the holder as an
`Option<LockHolder>`, and the age as an `Option<Duration>`: the asking
holder's `since` minus the holder's `since` in whole seconds, 0 when the
holder's is later, and none when there is no holder. `ChangeLockError`
SHALL implement `std::error::Error`, and its display SHALL be the refusal
text below, with the age written as `<s>s` under a minute,
`<m>m <s>s` under an hour, and `<h>h <m>m` from an hour on:

| Holder | Text |
|---|---|
| `task` | `<change> is busy: a task (pid <pid>) has held its lock for <age>; wait for it to end, or run osq show <change> to follow it` |
| `verify` | `<change> is busy: a verify (pid <pid>) has held its lock for <age>; wait for it to end, or run osq show <change> to follow it` |
| `command` | `<change> is busy: a command (pid <pid>) has held its lock for <age>; try again when it ends` |
| none | `<change> is busy: another process holds its lock; try again in a moment` |

`ChangeLockError::Io` SHALL display as
`change lock of <change> could not be taken: <message>`.

#### Scenario: Refusal texts
- **WHEN** a `ChangeLockError` in the table is displayed
- **THEN** it reads the row's text

| Error | Text |
|---|---|
| `Busy` of `001-a`, `task` pid 4242, age 725 s | `001-a is busy: a task (pid 4242) has held its lock for 12m 5s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `verify` pid 4243, age 30 s | `001-a is busy: a verify (pid 4243) has held its lock for 30s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `command` pid 4244, age 5 s | `001-a is busy: a command (pid 4244) has held its lock for 5s; try again when it ends` |
| `Busy` of `001-a`, `task` pid 1, age 3725 s | `001-a is busy: a task (pid 1) has held its lock for 1h 2m; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `task` pid 1, age 0 s | `001-a is busy: a task (pid 1) has held its lock for 0s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, no holder | `001-a is busy: another process holds its lock; try again in a moment` |
| `Io` of `001-a`, message `Is a directory (os error 21)` | `change lock of 001-a could not be taken: Is a directory (os error 21)` |

### Requirement: Pass changes
`pass_changes(root: &Path, config: &Config) -> Result<PassChanges, PassError>`
in `osq-kernel-loop` SHALL read the changes a pass works on from every tree
that holds them: the entries rust-loop "Delivered changes" lists for a root
and a config it reads, the root's own `list_changes` with git off, and the
worktrees' `list_tree_changes` with git on. It SHALL give each active
change its state and the changes to start by the rules of rust-loop "Active
schedule", over those entries instead of `list_changes` alone, so a change
approved into its worktree is seen. `active_schedule` keeps its
behaviour.

`PassChanges` SHALL hold `changes: Vec<PassChange>`, one per active change
in listing order, and `start: Vec<String>`, the ids core's `schedule`
starts. A `PassChange` SHALL hold the change's `id`, its `folder`, the
`path` of its change folder in the tree that holds it, its `ActiveState`,
and `next_task: Option<String>` as rust-loop "Next task" gives it.

A failing worktree listing SHALL give `PassError::Vcs` holding the
`VcsError`, and an error reading a change `PassError::Read` holding the
`LoopError`. `PassError` SHALL also have `Config`, holding the
`ConfigError` of a refused `osq.toml`, and `Io { file, message }` for a
file the pass could not write. Each displays as the error or message it
holds.

#### Scenario: Changes across trees
- **WHEN** a test builds a git repository whose checkout holds active `001-a`, unapproved, and an osq worktree on `osq/002-b` holding approved `002-b` with `.run/done/1` and two tasks, and runs `pass_changes` with the default config
- **THEN** the changes are `001-a` with state `needs approval` and no next task, then `002-b` with state `running`, next task `2`, and a `path` inside the worktree, and `start` is empty

#### Scenario: Changes with git off
- **WHEN** a test runs `pass_changes` on a copy of `crates/kernel/loop/tests/fixtures/repo/` that is no git repository
- **THEN** the ids, folders and states equal those `active_schedule` gives for that copy, and `start` is `006`, `009`

### Requirement: Next task
A change's next task SHALL be the id of its first task, in `TaskId` order,
that is not `done`, and none when every task is done. It SHALL be none
also when the change is not approved, when the snapshot's status is
`Regressed` or `Dead`, or when any task has a dead marker, a regressed
marker or a running lock, since those wait for a human, a retry or the
supervisor.

#### Scenario: Next task by markers
- **WHEN** a test reads the next task of an approved change with tasks `1`, `2` and `3` and the row's markers
- **THEN** it is the row's:

| Markers | Next task |
|---|---|
| none | `1` |
| `.run/done/1` | `2` |
| `.run/done/1`, `.run/done/2`, `.run/done/3` | none |
| `.run/done/1`, `.run/dead/2.md` | none |
| `.run/regressed/change.md` | none |
| `.run/done/1`, `.run/running/2.pid` | none |

### Requirement: Pass holds
`read_holds(root: &Path, changes: &[PassChange], now_ms: i64) -> Holds`
in `osq-kernel-loop` SHALL read the conditions that hold starts into one
value, as ADR 031 section 2 says. `Holds` SHALL hold `pause:
Option<HeldPause>`, the first change in listing order whose rust-storage
`read_usage_pause` gives a record whose `until`, read with
`timestamp_ms`, is after `now_ms`, with that change's `folder`, the
record's `task` and its `until`; and `autopilot_stop:
Option<AutopilotStop>`, what rust-storage `read_autopilot_stop` gives.
`Holds::starts_held(&self) -> bool` SHALL be true exactly when `pause` is
some. The autopilot stop holds only autopilot's own start, rust-loop
"Autopilot starts", and its approval, rust-approve "Autopilot approval",
as ADR 033 decision 9 says, so it never holds a task, land or cut start.

#### Scenario: Holds by records
- **WHEN** a test writes the row's records into a root with active `001-a` and `002-b`, and reads the holds at `2026-11-04T10:00:00.000Z`
- **THEN** `pause`, `autopilot_stop` and `starts_held` are the row's:

| Records | Pause | Autopilot stop | Starts held |
|---|---|---|---|
| none | none | none | no |
| `002-b/.run/paused.md` with task `1`, until `2026-11-04T11:00:00.000Z`, source `harness` | `002-b`, task `1`, until `2026-11-04T11:00:00.000Z` | none | yes |
| `001-a/.run/paused.md` with task `1`, until `2026-11-04T09:00:00.000Z`, source `harness` | none | none | no |
| `openspec/.run/autopilot-stop.md` with reason `halted`, item `x` | none | some, reason `halted` | no |

### Requirement: Pass conflicts
`find_conflicts(root: &Path, config: &Config, changes: &[PassChange], now_ms:
i64) -> Result<Vec<Conflict>, PassError>` in `osq-kernel-loop` SHALL trial-merge
each running change, as ADR 031 section 4 says, writing no branch, index or
worktree; the one object it can write is the unreferenced bridge commit
rust-sync "Trial merge with landed bases" describes. With git off it
SHALL give none. With git on, for each running
change in listing order, which is land order, whose branch `osq/<folder>`
names a commit by rust-vcs `commit_of`, it SHALL call rust-sync
`TrialMerge::conflicts`, on one `TrialMerge` for the root with the config's
`timeouts`, with the change's folder, that branch as `ours` and, as
`theirs`, first the
default branch, as rust-run "Run sync" names it, then the branch of each
running change before it in listing order that names a commit. Each
non-empty result SHALL be a `Conflict` holding the later change's
`folder`, `against`, the other branch's name, and `paths`, the conflicted
paths, since the later change yields.

For each `Conflict`, it SHALL append one line, an `Event::ConflictFound`
with `against` and `paths`, timestamped `now_ms` in the fixed form
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, to the change's
`.run/events/change.jsonl`, unless the last `conflict_found` line of that
file has the same `against` and `paths`, so a conflict that stays is
recorded once. A git error SHALL give `PassError::Vcs`, and a failing
append `PassError::Io` with the file and the error's text.

#### Scenario: Conflicts found by trial merge
- **WHEN** a test builds a git repository whose `main` holds `src/a.txt`, with osq worktrees for running `001-a` and `002-b`, each committing the row's change, and runs `find_conflicts` twice
- **THEN** the conflicts are the row's, each `change.jsonl` gains the row's `conflict_found` lines only on the first run, and HEAD, the index, `git status` and every branch tip are as before:

| `main` after branching | `001-a` commits | `002-b` commits | Conflicts |
|---|---|---|---|
| nothing | `src/b.txt` | `src/c.txt` | none |
| `src/a.txt` holding `main` | `src/a.txt` holding `one` | `src/c.txt` | `001-a` against `main`: `src/a.txt` |
| nothing | `src/a.txt` holding `one` | `src/a.txt` holding `two` | `002-b` against `osq/001-a`: `src/a.txt` |

#### Scenario: Conflicts with git off
- **WHEN** a test runs `find_conflicts` on a root that is no git repository, with one running change
- **THEN** it gives no conflict and writes nothing

#### Scenario: Landed base is no conflict
- **WHEN** a test builds a git repository whose `main` holds `src/a.txt` with `base\n`, with the branch `osq/001-a` committing `src/a.txt` with `one\n`, and an osq worktree for running `002-b` cut from `osq/001-a`'s tip that commits `src/a.txt` with `two\n`, then commits on `main` `src/a.txt` with `one\n` under a message ending `Osq-Head: <osq/001-a's tip>`, then makes the row's addition, and runs `find_conflicts`
- **THEN** the conflicts are the row's, the changes with no conflict have no `change.jsonl`, and HEAD, the index, `git status` and every branch tip are as before:

| Addition | Conflicts |
|---|---|
| nothing | none |
| `main` commits `src/a.txt` with `main\n` | `002-b` against `main`: `src/a.txt` |
| an osq worktree for running `003-c`, cut from `main`, that commits `src/c.txt` | none |

### Requirement: Lanes
A lane SHALL be one OS thread per running change, named
`osq-lane-<folder>`, as ADR 032 section 1 says. It builds its own features
by calling the loop's `Registry`, a `fn() -> Vec<Box<dyn Feature>>`, on its
thread, and runs the change's commands through `run_command`, one at a
time. Each command is the invocation of `run` with the change's id and its
next task, at the loop's root; the first command's task is the one the
schedule gave the lane when it started it for an adoptable task (rust-loop
"Loop pass"), since a change's next task is none while a running lock
exists. `LaneMode::OneTask` SHALL run one command.
`LaneMode::UntilStopped` SHALL run again while, read again after each
command, the change's next task is some and differs from the task just
run, and `read_holds` with the current time does not hold starts.

A lane SHALL send exactly one `LaneReport` over the loop's channel, holding
the change's `folder`, its `errors` and an outcome. `errors` is one
`LaneError` for each of its `run` commands that gave an error, in order, with
the command's `task` and the error's display as `message`; the land, cut and
autopilot lanes give none. The outcome is `LaneOutcome::Finished` when its
commands returned, whatever their results, since what happened is in the
change's files, or `LaneOutcome::Failed` holding the panic's message, or
`lane panicked` when it holds no text, when its body panicked. A panic SHALL
fail only that lane.

#### Scenario: Lanes by mode
- **WHEN** a test runs a lane for an approved change with three tasks, with a registered `run` feature that writes `.run/done/<task>` and records each task it runs, in the row's mode
- **THEN** the tasks run are the row's, and the lane reports `Finished` for the change:

| Mode | Tasks run |
|---|---|
| `OneTask` | `1` |
| `UntilStopped` | `1`, `2`, `3` |

#### Scenario: Lane stops when a task does not finish
- **WHEN** a test runs a lane in `UntilStopped` for a change with three tasks, with a `run` feature that writes `.run/done/1` for task 1 and `.run/dead/2.md` for task 2
- **THEN** it runs tasks `1` and `2` only, and reports `Finished`

#### Scenario: Panicking lane
- **WHEN** a test runs two lanes, one for `001-a` whose `run` feature panics with `boom`, one for `002-b` whose `run` feature writes `.run/done/1`
- **THEN** `001-a`'s lane reports `Failed` with a message holding `boom`, `002-b`'s reports `Finished` with `.run/done/1` written, and the test's thread does not panic

#### Scenario: Failed adoption waits one poll
- **WHEN** a test runs passes at `N`, `N` plus 1, 20.999, 21 and 22 seconds, waiting for the lanes after each, on a root with `pollSeconds = 20` under `[watch]` and an approved `001-a` with one task whose lock is adoptable, with a `run` feature that fails with `git is slow` until the test removes `.run/slow` after the third pass, and marks the task done from then on
- **THEN** the first pass starts `001-a`; the second gives its lane as `Finished` with one error, task `1` and `run failed: git is slow`, starts nothing and names `001-a` in `busy`; the third starts nothing; the fourth starts `001-a`; the fifth gives its lane with no error; and `run` was called twice

### Requirement: Loop pass
`Loop::new(setup: LoopSetup) -> Loop` in `osq-kernel-loop` SHALL build the
loop from a `LoopSetup` holding the project `root`, the `registry` and the
`lane_mode`, and `Loop::pass(&mut self, now_ms: i64) -> Result<PassReport,
PassError>` SHALL run one pass, in ADR 031 section 2's order and nothing
else:

1. Housekeeping: take every `LaneReport` sent since the last pass, end
   those lanes, and append an `Event::LaneFailed` with the message, timestamped
   `now_ms` as rust-loop "Pass conflicts" writes it, to the
   `.run/events/change.jsonl` of each change whose lane failed; read the
   config with rust-config `load_config`; rebuild missing worktrees with
   `rebuild_worktrees`, as rust-loop "Worktree rebuild" says, with the
   process's `HOME`, empty when unset, before any change is read; read the
   changes with `pass_changes`; reap each change in listing order with `reap_change`,
   checking `/proc` with this process's pid, whether the loop has a live
   lane for the change, the config's `timeouts.stale_lock` as `stale` and
   `timeouts.harness_kill_grace` as `grace`, at `now_ms`; and read the
   conflicts with `find_conflicts` at `now_ms`.
2. Holds: `read_holds` at `now_ms`.
3. Schedule: unless the holds hold starts, for each change in listing order
   whose id is in `start` or whose state is `Running`, which has a next
   task and no live lane, leave the change in `busy` when its
   `.run/running/<next task>.pid` exists, so a task another process runs or
   a reaped lock is never started again, unless this pass's `reap_change`
   listed that task in the change's `adoptable` and one `watch.poll` has
   passed since the pass that took the change's last lane report, when that
   report held an error, so a task whose end keeps failing is tried once a
   poll and not in a hot loop; otherwise try its change
   lock with rust-loop "Change lock" `WhenBusy::Skip` and a `command` holder
   of this process. A `Skipped` lock leaves the change for the next pass and
   never waits; a held lock is dropped at once and a lane starts for the
   change, so the lane's commands take the lock themselves. A change whose
   only waiting task holds a running lock counts that task as its next
   task, and a lane started for an adoptable task is given that task as
   its first (rust-loop "Lanes"), so the run feature adopts it.
4. Deliver: deliver new events for the root as rust-loop "Event delivery"
   says, with the registry's features.

The fifth step, waiting, belongs to the caller. `PassReport` SHALL hold
`steps`, the `PassStep`s run in order, `Housekeeping`, `Holds`, `Schedule`
and `Deliver`; the `holds`; the `conflicts`; `started`, the folders whose
lanes started; `busy`, the folders left for a running lock or a held
change lock; `lanes`, the reports taken in housekeeping; `reaped` and
`stopped`, every change's `ChangeReap` lists joined in listing order;
`worktrees`, the `WorktreeRebuild`s of this pass that are `Rebuilt`, or
whose display differs from the one this `Loop` last reported for the same
folder, so a branch that stays without a worktree is reported once and a
pass with nothing missing reports none; and the delivery `failures` and
`warnings`. `Loop::wait_lanes(&mut self,
timeout: Duration) -> bool` SHALL wait until every live lane has sent its
report, keeping the reports for the next pass, and give whether all did
before `timeout`.

#### Scenario: Pass steps
- **WHEN** a test runs a pass of a `Loop` with registered features on each row's root, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `steps` are `Housekeeping`, `Holds`, `Schedule`, `Deliver`, and its `started`, `busy` and the second pass's `lanes` are the row's:

| Root | Started | Busy | Lanes on the second pass |
|---|---|---|---|
| approved `001-a` with one task, ready | `001-a` | none | `001-a` finished |
| approved `001-a`, and `002-b/.run/paused.md` until an hour after `now_ms` | none | none | none |
| approved `001-a` whose `.run/delivery.lock` the test holds | none | `001-a` | none |
| approved `001-a` with `.run/dead/1.md` | none | none | none |

#### Scenario: Pass records a failed lane
- **WHEN** a test runs a pass on a root with approved `001-a`, whose registered `run` feature panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `001-a` failed, and `001-a/.run/events/change.jsonl` ends with one `lane_failed` line whose `message` holds `boom`

#### Scenario: Pass delivers while held
- **WHEN** a test runs a pass with a feature reacting to `rejected` on a root whose approved `001-a` holds a `rejected` line and whose `002-b/.run/paused.md` holds starts
- **THEN** no lane starts, and the reacting feature is called once for `001-a`

#### Scenario: Pass reaps a crashed lock
- **WHEN** a test runs a pass, with a registered feature reacting to `lock_reaped`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`
- **THEN** the pass's `reaped` holds `001-a` task `1` as `crashed`, `started` is empty, `busy` holds `001-a`, `001-a/.run/events/1.jsonl` holds one `lock_reaped` line, and the reacting feature is called once for `001-a` in the same pass

#### Scenario: Pass keeps a live lock
- **WHEN** a test runs a pass on a root with `osq.toml` holding `[timeouts]\nstaleLockSeconds = 60`, whose approved `001-a` with one task holds `.run/running/1.pid` with the pid of a program the test runs and `startedAt` `now_ms`
- **THEN** the pass's `reaped` and `stopped` are empty, `started` is empty, `busy` holds `001-a`, and `deadline_ms` is `now_ms` plus 60000

#### Scenario: Pass starts a lane for an adoptable lock
- **WHEN** a test runs a pass, with a registered `run` feature that records its arguments and writes `.run/done/<task>`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`, with the row's `.run/output/1.jsonl`, then `wait_lanes` with 10 seconds
- **THEN** the pass's `reaped`, `started` and `busy` and the `run` calls are the row's:

| `.run/output/1.jsonl` | Reaped | Started | Busy | `run` calls |
|---|---|---|---|---|
| an empty file | none | `001-a` | none | one, with the change's id and task `1` |
| missing | `001-a` task `1` as `crashed` | none | `001-a` | none |

#### Scenario: Pass rebuilds a missing worktree
- **WHEN** a test builds the repository of "Missing worktrees are rebuilt" with only the worktree on `osq/001-a`, whose approved change has one ready task, and a branch `osq/009-x` at `main` with no worktree, removes the folder of `001-a`'s worktree, and runs a pass with a registered `run` feature that writes `.run/done/<task>`, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `worktrees` hold, in this order, `001-a` as `Rebuilt` at the path the worktree had and `009-x` as `NoSeal`, its `started` holds `001-a`, the worktree's folder exists again and holds `openspec/changes/001-a/.run/done/1`, and the second pass's `worktrees` are empty

### Requirement: Loop dependencies
The loop kernel SHALL depend on no feature crate, as ADR 031 section 1
says: no `[dependencies]` or `[dev-dependencies]` entry of
`crates/kernel/loop/Cargo.toml` names a package whose name starts with
`osq-feature-`.

#### Scenario: Loop crate depends on no feature
- **WHEN** a test reads `crates/kernel/loop/Cargo.toml`
- **THEN** it has a `[dependencies]` table, and no entry of it or of `[dev-dependencies]` starts with `osq-feature-`

### Requirement: Pass wake inputs
`PassReport` SHALL also hold what the caller needs to wait, read during the
pass: `poll`, the rust-config `watch.poll` of the config the pass read;
`deadline_ms: Option<i64>`, the earliest deadline the pass knows in epoch
milliseconds, the earlier of the `until` of the holds' `pause` read with
rust-storage `timestamp_ms` and every change's `ChangeReap` `deadline_ms`,
and none when neither has one; and `runs: Vec<PathBuf>`, the `.run` folder
of each change whose state is `Running` or whose lane started in this
pass, in listing order.

#### Scenario: Wake inputs of a pass
- **WHEN** a test runs a pass at `2026-11-04T10:00:00.000Z` on each row's root, with `osq.toml` holding `[watch]\npollSeconds = 7`
- **THEN** the report's `poll` is 7 seconds and its `deadline_ms` and `runs` are the row's:

| Root | Deadline | Runs |
|---|---|---|
| approved `001-a` with one task, ready | none | `001-a/.run` |
| approved `001-a`, and `002-b/.run/paused.md` until `2026-11-04T11:00:00.000Z` | `2026-11-04T11:00:00.000Z` in epoch milliseconds | none |
| approved `001-a` with `.run/done/1` of two tasks | none | `001-a/.run` |

### Requirement: Wake timing
`wake_after(now_ms: i64, poll: Duration, deadline_ms: Option<i64>) ->
Duration` in `osq-kernel-loop` SHALL be pure and give how long the loop
sleeps before its next pass, as ADR 032 section 4 decides: the shorter of
`poll` and the time from `now_ms` to `deadline_ms`, and zero for a deadline
at or before `now_ms`.

#### Scenario: Sleep length
- **WHEN** `wake_after` runs with each row's values, with `poll` 30 seconds
- **THEN** it gives the row's duration:

| Now | Deadline | Duration |
|---|---|---|
| 1000 | none | 30 s |
| 1000 | 6000 | 5 s |
| 1000 | 1000 | 0 |
| 1000 | 500 | 0 |
| 1000 | 1000 + 60000 | 30 s |

### Requirement: Wake source
`Wake` in `osq-kernel-loop` SHALL be the only way the loop learns that
something changed between passes, and a wake signal SHALL carry no data.
`Wake::new() -> Wake` SHALL watch no file, and `Wake::watching(root:
&Path) -> Result<Wake, WakeError>` SHALL also watch `<root>/openspec/`
recursively through the `notify` crate's recommended watcher.
`Wake::sender(&self) -> WakeSender` SHALL give a cloneable handle whose
`wake(&self)` sends one signal, which is how tests fake an event source.

`Wake::watch_runs(&mut self, runs: &[PathBuf]) -> Result<(), WakeError>`
SHALL make the watched `.run` folders exactly the given ones that exist and
lie outside `<root>/openspec/`, which the root watch already covers: it
watches each new one recursively and stops watching each one no longer
given, so the watched set follows changes as they start and finish. A
folder that does not exist yet is left out until a later call finds it.
`Wake::watched(&self) -> Vec<PathBuf>` SHALL give `<root>/openspec` when
watched, then the watched `.run` folders, sorted. On a `Wake::new`, which
has no watcher, `watch_runs` records nothing and `watched` is empty.

A file event SHALL send a signal only when its kind is a create, a modify or
a remove, and not every path it names is the loop's own bookkeeping: a file
named `delivery.lock`, or a path under a `.run/delivered/` folder, since
each pass writes those itself, or a path under a `.run/output/` folder,
since a running task's harness writes there with every line (rust-run "Task
output files") and a pass has nothing to do until the run appends its
events. A watch that cannot be added SHALL be a
`WakeError` with the folder's `path` and the `notify` error's text as
`message`.

`Wake::wait(&mut self, timeout: Duration) -> Woke` SHALL block until a
signal arrives or `timeout` passes, giving `Woke::Signal` or
`Woke::Timeout`, and then drop every other signal already waiting, so the
signals sent during a pass give exactly one more pass. A zero `timeout`
SHALL give `Signal` when one waits and `Timeout` otherwise, without
blocking.

#### Scenario: Faked signals coalesce
- **WHEN** a test sends the row's number of signals through a `Wake::new()`'s sender, then calls `wait` with 50 milliseconds twice
- **THEN** the two waits give the row's results:

| Signals | First wait | Second wait |
|---|---|---|
| 0 | `Timeout` | `Timeout` |
| 1 | `Signal` | `Timeout` |
| 3 | `Signal` | `Timeout` |

#### Scenario: A file write wakes the loop
- **WHEN** a test builds `Wake::watching` on a root with an `openspec/changes/001-a/` folder, writes the row's file, then calls `wait` with 10 seconds
- **THEN** the wait gives the row's result, and a `Signal` comes in under 5 seconds:

| File | Result |
|---|---|
| `openspec/changes/001-a/tasks/1.md` | `Signal` |
| `openspec/changes/001-a/.run/delivery.lock` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |
| `openspec/changes/001-a/.run/delivered/run` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |

#### Scenario: Watched run folders follow the changes
- **WHEN** a test builds `Wake::watching` on a root, makes `.run` folders `a/.run` and `b/.run` in a second scratch folder outside the root, then calls `watch_runs` with the row's folders
- **THEN** `watched` gives `<root>/openspec` and then the row's folders, and a file written into a watched folder gives `Signal` on a `wait` of 10 seconds:

| Calls | Watched after the last call |
|---|---|
| `[a/.run, b/.run]` | `a/.run`, `b/.run` |
| `[a/.run, b/.run]`, then `[b/.run]` | `b/.run` |
| `[a/.run, c/.run]`, where `c/.run` does not exist | `a/.run` |
| `[<root>/openspec/changes/001-a/.run]` | none |

#### Scenario: Task output does not wake the loop
- **WHEN** a test builds `Wake::watching` on a root with an `openspec/changes/001-a/.run/output/` folder, appends a line to the row's file, then calls `wait` with the row's timeout
- **THEN** the wait gives the row's result:

| File | Timeout | Result |
|---|---|---|
| `openspec/changes/001-a/.run/output/1.jsonl` | 300 milliseconds | `Timeout` |
| `openspec/changes/001-a/.run/output/1.exit` | 300 milliseconds | `Timeout` |
| `openspec/changes/001-a/.run/events/1.jsonl` | 10 seconds | `Signal` in under 5 seconds |

### Requirement: Loop run
`Loop::run(&mut self, wake: &mut Wake, clock: &dyn Clock, until: &mut dyn
FnMut(&PassReport) -> bool) -> Result<(), PassError>` in `osq-kernel-loop`
SHALL repeat ADR 031 section 2's five steps: run a pass at the clock's
`now_ms`, hand the report's `runs` to `wake.watch_runs`, return when
`until` gives true for the report, and otherwise `wake.wait` for
`wake_after` of the clock's `now_ms`, the report's `poll` and its
`deadline_ms`, then run the next pass. A pass error SHALL be returned as
it is, and a `WakeError` as `PassError::Io` with its `path` and `message`.
`Clock` SHALL be a trait with `now_ms(&self) -> i64`, and `SystemClock`
its implementation reading the system time, so tests drive the wait with a
fake clock.

#### Scenario: Run until
- **WHEN** a test runs `Loop::run` with a `Wake::new()`, a fake clock fixed at `2026-11-04T10:00:00.000Z` and an `until` that does the row's action and stops on the row's call, on a root with no change and `osq.toml` holding `[watch]\npollSeconds = 30`
- **THEN** `until` is called the row's number of times, and `run` returns `Ok` well before the poll:

| Until | Calls |
|---|---|
| stops on its first call | 1 |
| sends three signals through the wake's sender on its first call and stops on its second | 2 |
| sends one signal on each of its first two calls and stops on its third | 3 |

#### Scenario: Run sleeps to the deadline
- **WHEN** a test runs `Loop::run` with a `Wake::new()`, a fake clock fixed at `2026-11-04T10:00:00.000Z` and an `until` that stops on its second call, on a root whose approved `002-b` has a `.run/paused.md` until `2026-11-04T10:00:00.200Z` and whose `osq.toml` holds `[watch]\npollSeconds = 30`
- **THEN** `run` returns `Ok` after about 200 milliseconds, under 5 seconds

### Requirement: Notify in the loop only
The workspace's `notify` dependency SHALL be declared once in the root
`Cargo.toml`'s `[workspace.dependencies]`, and `osq-kernel-loop` SHALL be
the only crate that depends on it, as ADR 032 section 4 decides.

#### Scenario: Only the loop depends on notify
- **WHEN** the rust-linter corpus test lists the workspace members that depend directly on `notify`
- **THEN** it gives `osq-kernel-loop` alone

### Requirement: Lock reaping
`reap_change(change: &Path, check: &ReapCheck<'_>) -> Result<ChangeReap,
PassError>` in `osq-kernel-loop` SHALL reap a change folder's stale running
locks, as ADR 032 section 5 says. `ReapCheck` SHALL hold `proc_root:
&Path`, `own_pid: u32`, `lane_live: bool`, whether this loop has a live
lane for the change, `stale: Duration`, `grace: Duration` and `now_ms:
i64`.

It SHALL read each `.run/running/<task>.pid` of the change, in name order,
as the JSON object `{"pid":<pid>,"startedAt":<epoch ms>}` that rust-run
"Run lock" writes, and reap it:

- never when it reads, `pid` is `own_pid` and `lane_live` is true, whatever its
  age: the lane ends its task itself, by a clock that stands still while the
  machine sleeps;
- otherwise as `timeout` when `startedAt` is more than `stale` before `now_ms`;
- otherwise as `crashed` when `<proc_root>/<pid>` does not exist, or when
  `pid` is `own_pid` and `lane_live` is false.

A lock that would be reaped as `crashed` SHALL instead be left for adoption
when the change's `.run/output/<task>.jsonl` exists, the file rust-run "Task
output files" keeps while a started task has not ended: it is not reaped,
no event is appended, it counts as a kept lock, and its task is listed in
`adoptable`. The run feature then finishes the task from its files (rust-run
"Task adoption"). A lock of no live lane that is past `stale` is reaped as
`timeout` whether or not that file exists.

A lock whose text is not such an object counts as pid 0 started at its
file's modified time, and is reaped only as `timeout`, so a lock being
written is never reaped as crashed.

For each reaped lock it SHALL append `Event::LockReaped` with the task,
reason, pid and `startedAt`, timestamped `now_ms` as rust-loop "Pass
conflicts" formats it, to `.run/events/<task>.jsonl` through rust-storage
`append_line`, creating the folder, unless that file already holds a
`lock_reaped` line with the same `pid` and `startedAt`. It SHALL never
change or remove a lock; the run feature's reaction does (rust-run "Reaped
lock").

`ChangeReap` SHALL hold `reaped: Vec<ReapedLock>`, each reaped lock in
name order whether or not its event was new, `stopped: Vec<StoppedGroup>`
as "Stray groups" says, `adoptable: Vec<String>`, the tasks whose locks
were left for adoption, in name order, and `deadline_ms: Option<i64>`, the
earliest `startedAt` plus `stale` of the locks it keeps, or none. A lock that a
live lane holds gives no deadline, because nothing is due then. `ReapedLock` SHALL
hold `folder`, the change folder's name, `task`, `reason: DeadReason`,
`pid: u32` and `started_at: i64`. A missing `.run/running/` gives no locks.

#### Scenario: Locks by holder
- **WHEN** a test calls `reap_change` on a change whose `.run/running/1.pid` holds the row's lock, with a fake proc root holding the folder `4242`, `own_pid` 4300, the row's `lane_live`, `stale` 2700 seconds and `now_ms` `N`, 1793872800000
- **THEN** `reaped` and `deadline_ms` are the row's:

| Lock | Lane live | Reaped | Deadline |
|---|---|---|---|
| `{"pid":4242,"startedAt":N-60000}` | false | none | `N-60000+2700000` |
| `{"pid":4243,"startedAt":N-60000}` | false | task `1`, `crashed`, pid 4243, started `N-60000` | none |
| `{"pid":4242,"startedAt":N-2701000}` | false | task `1`, `timeout`, pid 4242, started `N-2701000` | none |
| `{"pid":4300,"startedAt":N-60000}` | true | none | none |
| `{"pid":4300,"startedAt":N-2701000}` | true | none | none |
| `{"pid":4300,"startedAt":N-2701000}` | false | task `1`, `timeout`, pid 4300, started `N-2701000` | none |
| `{"pid":4242,"startedAt":N-2701000}` | true | task `1`, `timeout`, pid 4242, started `N-2701000` | none |
| `{"pid":4300,"startedAt":N-60000}` | false | task `1`, `crashed`, pid 4300, started `N-60000` | none |
| `not json`, modified at `N` | false | none | the modified time plus 2700000 |
| `not json`, modified 2701 seconds before `N` | false | task `1`, `timeout`, pid 0, started at the modified time | none |

#### Scenario: A lock is reaped once
- **WHEN** a test calls `reap_change` twice on a change whose `.run/running/1.pid` holds `{"pid":4243,"startedAt":1793872740000}`, with the "Locks by holder" check
- **THEN** both calls give task `1` reaped as `crashed`, `.run/events/1.jsonl` holds exactly one line, `{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","reason":"crashed","pid":4243,"startedAt":1793872740000}}`, and the lock file's bytes are unchanged

#### Scenario: No running locks
- **WHEN** a test calls `reap_change` on a change with no `.run/running/` folder, and on one whose `.run/running/` holds only `1.process.json` with `not json`
- **THEN** both give no reaped locks, no stopped groups and no deadline, and write no event file

#### Scenario: Locks left for adoption
- **WHEN** a test calls `reap_change` with the "Locks by holder" check and `lane_live` false on a change whose `.run/running/1.pid` holds the row's lock and whose `.run/output/1.jsonl` is the row's
- **THEN** `reaped`, `adoptable` and `deadline_ms` are the row's, and a row that reaps nothing writes no event file and leaves the lock's bytes unchanged:

| Lock | `.run/output/1.jsonl` | Reaped | Adoptable | Deadline |
|---|---|---|---|---|
| `{"pid":4243,"startedAt":N-60000}` | an empty file | none | `1` | `N-60000+2700000` |
| `{"pid":4300,"startedAt":N-60000}` | an empty file | none | `1` | `N-60000+2700000` |
| `{"pid":4243,"startedAt":N-60000}` | missing | task `1`, `crashed`, pid 4243, started `N-60000` | none | none |
| `{"pid":4243,"startedAt":N-2701000}` | an empty file | task `1`, `timeout`, pid 4243, started `N-2701000` | none | none |
| `{"pid":4242,"startedAt":N-60000}` | an empty file | none | none | `N-60000+2700000` |

### Requirement: Stray groups
After the locks, `reap_change` SHALL read each process record in the
change's `.run/running/` with rust-harnesses `read_process_record`, in name
order, and act on each record that reads. A file named
`<task>.verify.process.json` is the record of a verify the change's run is
running for that task (rust-run "Recorded verifies"), and a file named
`<task>.format.process.json` that of a format command (rust-run "Format
step"); both are command records. Any other `<task>.process.json` is the
record of that task's harness.

- When `process_record_alive(check.proc_root, record)` is false, it
  removes the record file and appends nothing.
- When a harness record is alive and its task has no lock this call keeps,
  because its `.pid` is missing or was reaped in this call, the group is a
  stray: it SHALL stop it with rust-harnesses `stop_process_group` and
  `check.grace`, append `Event::StrayStopped` with the task, pid and pgid
  to `.run/events/<task>.jsonl` as "Lock reaping" appends, remove the
  record file, and list it in `stopped` as `StoppedGroup` holding
  `folder`, `task`, `pid: u32` and `pgid: u32`.
- When a harness record's task has a kept lock, the record is left alone,
  so a harness whose lock was left for adoption keeps running.
- A command record is left alone while the change keeps any lock that was
  not left for adoption, whatever task that lock names, since that lock's
  run is running the command and it may verify another task. When a command
  record is alive and the change keeps no such lock, because it has no
  lock or each was reaped or left for adoption in this call, the group is
  a stray: the run that started it is gone, and an adopting run starts
  the command again. It is stopped, recorded and listed as a harness stray is,
  with the task its file names.

Removing a record file SHALL never fail `reap_change`: the run that wrote it
removes it too, as soon as its command ends, so it may be gone first. A file
that cannot be removed stays, and the next pass tries again.

A done or dead task's lock is gone, so its recorded group is a stray. A
record file that does not read is left alone, and no process without a
record is ever signalled; doctor's stray report still lists it.

#### Scenario: Stray groups by lock
- **WHEN** a test starts `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` in its own process group, writes its record to the change's `.run/running/1.process.json` with its start ticks from `/proc/<pid>/stat`, writes the row's lock, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's:

| Lock `1.pid` | Lane live | Result |
|---|---|---|
| none | false | `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with that task, pid and pgid |
| the test's pid, started now | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| a pid that has exited, started now | false | task `1` reaped as `crashed` and stopped, the program has exited within one second, and `.run/events/1.jsonl` holds a `lock_reaped` line and then a `stray_stopped` line |

#### Scenario: A gone record is removed
- **WHEN** a test starts `/bin/sh -c 'exit 0'`, waits for it, writes a record of its pid with no start ticks to `.run/running/1.process.json`, and calls `reap_change` with `/proc` and no lock
- **THEN** nothing is stopped, the record file is gone, and no event file is written

#### Scenario: An unrecorded stray survives
- **WHEN** a test starts the "Stray groups by lock" program in its own process group without writing a record, writes `.run/running/1.pid` holding a pid that has exited, and calls `reap_change` with `/proc`
- **THEN** task `1` is reaped as `crashed`, nothing is stopped, the program is still running after the call, and `.run/events/1.jsonl` holds no `stray_stopped` line

#### Scenario: Records of an adoptable lock
- **WHEN** a test starts the "Stray groups by lock" program in its own process group, writes its record with its start ticks to the row's file in the change's `.run/running/`, writes `.run/running/1.pid` holding the row's pid started now and an empty `.run/output/1.jsonl`, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's, and the test stops any program still running:

| Record file | Lock pid | Lane live | Result |
|---|---|---|---|
| `1.process.json` | a pid that has exited | false | nothing reaped or stopped, `adoptable` holds `1`, the program is still running, and the record file is unchanged |
| `1.verify.process.json` | a pid that has exited | false | nothing reaped, `adoptable` holds `1`, `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with task `1` |
| `1.verify.process.json` | the test's pid | true | nothing reaped or stopped, `adoptable` is empty, the program is still running, and the record file is unchanged |
| `2.verify.process.json` | the test's pid | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| `2.verify.process.json` | none, and no `.run/output/1.jsonl` | false | `stopped` holds task `2`, the program has exited within one second, the record file is gone, and `.run/events/2.jsonl` holds one `stray_stopped` line with task `2` |

#### Scenario: Format records
- **WHEN** a test starts the "Stray groups by lock" program in its own process group, writes its record with its start ticks to `.run/running/1.format.process.json`, writes the row's `.run/running/1.pid`, and calls `reap_change` with `/proc`, `own_pid` the test's pid, the row's `lane_live`, `stale` 2700 seconds, `grace` 2 seconds and the current time
- **THEN** the result is the row's, and the test stops any program still running:

| Lock `1.pid` | Lane live | Result |
|---|---|---|
| the test's pid, started now | true | nothing reaped or stopped, the program is still running, and the record file is unchanged |
| none | false | `stopped` holds task `1` with the program's pid as pid and pgid, the program has exited within one second, the record file is gone, and `.run/events/1.jsonl` holds one `stray_stopped` line with task `1` |

#### Scenario: A record its own program removes
- **WHEN** a test starts `/bin/sh` in its own process group with a program that waits in a counted loop and, on `SIGTERM`, removes `.run/running/1.process.json` and exits, waits until the program is ready, writes its record with its start ticks to that file, and calls `reap_change` with `/proc` and no lock
- **THEN** it succeeds, `stopped` holds task `1`, and the record file is gone

### Requirement: Land candidates
`land_candidates(root: &Path, config: &Config) -> Result<Vec<ArchivedChange>, PassError>`
in `osq-kernel-loop` SHALL list the archived changes that have not landed,
as rust-land "Land lookup" finds them, for the schedule step of a pass
(ADR 031, section 5). With `vcs.enabled` false, or a root that is no git
top level, it gives none and runs no git command. Otherwise, with a
`GitVcs` at the root with the config's `timeouts`, it takes each entry of
`worktree_list` whose branch is `osq/<folder>`, whose path is not the
root's, and whose path holds the directory
`openspec/changes/archive/<folder>`, and keeps it when the default branch,
rust-vcs `default_branch` with `vcs.defaultBranch` or `main` as its
fallback, does not hold that path, as `path_exists` reads it. A failing git
read SHALL give `PassError::Vcs`.

`ArchivedChange` SHALL be public, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `folder: String`, `candidate: LandCandidate` (rust-core
"Land schedule"), and `default_tip` and `branch_tip`, each
`Option<String>`: `commit_of` the default branch and of `osq/<folder>`.
The result is sorted by the folder's leading number, then by its name. The
candidate is read from the archived folder in the worktree:

- `id` is the folder's leading digits, or the folder name without any;
- `mode` is `Manual` when the config's `land.manual_for` is not empty and
  the branch changed a path one of its patterns covers, as rust-vcs
  `changed_paths` from the default branch and rust-core `scope_covers_path`
  say, or when git cannot compare the two; otherwise it is the mode
  rust-specs `read_proposal_land` gives for `proposal.md`, or the config's
  `land.default` when the key is absent or invalid or the file does not read;
- `stopped` is whether `.run/regressed/change.md` exists;
- `waiting_on` holds each id of the proposal's `depends_on`, read with
  rust-specs `read_proposal`, and then each folder of rust-storage
  `read_land_facts`' `stacked_on`, for which the root's `list_changes`
  holds no archived entry with that id or that folder name, as rust-loop
  "Active schedule" counts a dependency done; a proposal that does not read
  has no dependencies;
- `tried` is false.

#### Scenario: Candidates by worktree
- **WHEN** a test builds a git repository with `osq.toml` turning git on, whose `main` holds the archived change `001-landed`, adds one osq worktree per row holding the row's folder under `openspec/changes/archive/`, or under `openspec/changes/` for the row that says active, committed on its branch, and runs `land_candidates` on the repository
- **THEN** it gives one `ArchivedChange` per row with a candidate, in the table's order, whose `default_tip` is `main`'s commit and whose `branch_tip` is the row's branch's commit:

| Worktree change | Candidate |
|---|---|
| `002-auto`, proposal with `land: auto` | id `002`, `Auto`, not stopped, waiting on nothing |
| `003-manual`, proposal with `land: manual` | id `003`, `Manual`, not stopped, waiting on nothing |
| `004-plain`, proposal with no `land` key | id `004`, `Auto`, not stopped, waiting on nothing |
| `005-stopped`, with `.run/regressed/change.md` | id `005`, `Auto`, stopped, waiting on nothing |
| `006-waits`, proposal with `depends_on: ["001", "002", "009"]` | id `006`, `Auto`, not stopped, waiting on `002`, `009` |
| `007-stacked`, with `.run/stacked-on` holding `001-landed sha256:0` and `002-auto sha256:0`, each followed by a newline | id `007`, `Auto`, not stopped, waiting on `002-auto` |
| `008-active`, active and not approved | none |
| `010-merged`, whose archived folder `main` also holds | none |

#### Scenario: Candidates by config
- **WHEN** a test runs `land_candidates` on the repository of "Candidates by worktree" with the row's `osq.toml`
- **THEN** the result is the row's:

| `osq.toml` | Result |
|---|---|
| `[vcs]\nenabled = true\n[land]\ndefault = "manual"` | `004-plain`'s mode is `Manual`, `002-auto`'s is `Auto` and `003-manual`'s is `Manual` |
| `[vcs]\nenabled = false` | no candidate |

#### Scenario: Changes a person lands
- **GIVEN** an archived change whose proposal has `land: auto`, and whose branch adds `packages/ui/src/app.tsx` and renames `old.txt` to `new.txt`, while `main` alone changes `docs/index.html`
- **WHEN** `land_candidates` runs with the row's `land.manualFor`
- **THEN** the change's mode is the row's:

| `manualFor` | Mode |
|---|---|
| `[]` | `Auto` |
| `["packages/**"]` | `Manual` |
| `["docs/**"]` | `Auto` |
| `["docs/**", "packages/ui/"]` | `Manual` |
| `["packages/*"]` | `Auto` |
| `["old.txt"]` | `Manual` |

With `["docs/**"]` and a `main` that shares no commit with the branch, it is `Manual`.

### Requirement: Land starts
In the schedule step, after the starts rust-loop "Loop pass" describes and
whether or not the holds hold starts, a pass SHALL start at most one land,
as ADR 031 section 5 says since its 2026-11-11 amendment. While a land lane
is live it starts none and reads no candidates. Otherwise it reads
`land_candidates`, sets `tried` on each one whose folder the loop remembers
with the same `default_tip` and `branch_tip`, and gives the candidates, in
order, to rust-core `land_next`. For the id it gives, the loop remembers
that candidate's folder and tips, replacing what it remembered for the
folder, starts a land lane for it, and lists the folder in the report's
`started`, after the folders of the task lanes. So a change is tried again
only after the default branch or its own branch moved, and a loop that
restarts tries once more.

A land lane SHALL be one OS thread named `osq-land-<folder>` that builds
its own features with the loop's `Registry`, runs the invocation of `land`
with the change's id at the loop's root through `run_command`, once, and
sends exactly one `LaneReport` holding the folder: `LaneOutcome::Finished`
when the command gave an `Output`, and `LaneOutcome::Failed` holding the
`FeatureError`'s display when it gave an error, or the panic's message when
its body panicked. The lane is live until housekeeping takes its report,
and `wait_lanes` waits for it as for a task lane. Housekeeping appends no
`lane_failed` event for it, since its change is no active change.

#### Scenario: Pass lands one auto change at a time
- **WHEN** a test runs passes of a `Loop` whose registered `land` feature records its arguments and gives the row's result, on the repository of "Candidates by worktree", calling `wait_lanes` with 10 seconds after each pass
- **THEN** each pass's `started`, the `land` calls so far and the lanes the next pass takes are the row's:

| Pass | `land` gives | Started | Calls so far | Lanes the next pass takes |
|---|---|---|---|---|
| first | an `Output` | `002-auto` | `002` | `002-auto` finished |
| second | a `Failed` error with the message `no` | `004-plain` | `002`, `004` | `004-plain` failed with `land failed: no` |
| third | an `Output` | none | `002`, `004` | none |
| fourth, after the test commits a new file on `main` | an `Output` | `002-auto` | `002`, `004`, `002` | `002-auto` finished |

`003-manual`, `005-stopped`, `006-waits` and `007-stacked` are never landed, and no change folder gains a `lane_failed` event.

#### Scenario: Land starts while starts are held
- **WHEN** a test runs a pass as in "Pass lands one auto change at a time" on that repository with an approved active change `011-b` in the checkout whose `.run/paused.md` holds starts until an hour after `now_ms`
- **THEN** the pass's `started` is `002-auto`, and the `land` feature is called once with `002`

#### Scenario: Land lane that panics
- **WHEN** a test runs a pass as in "Pass lands one auto change at a time" with a `land` feature that panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `002-auto` failed with a message holding `boom`, and the test's thread does not panic

#### Scenario: Pass with git off lands nothing
- **WHEN** a test runs a pass with a registered `land` feature on a scratch root that is no git repository and holds the archived change `001-a`
- **THEN** `started` is empty and the `land` feature is never called

### Requirement: Worktree rebuild
`rebuild_worktrees(root: &Path, config: &Config, home: &Path) -> Result<Vec<WorktreeRebuild>, PassError>`
in `osq-kernel-loop` SHALL rebuild the worktree of each `osq/` branch whose
folder is missing, as TypeScript's `recreateWorktrees` in
`src/core/vcs/worktree-recreate.ts` does when the watcher starts, as the
housekeeping ADR 031 section 2 names. With the config's `vcs.enabled` off,
or when rust-vcs `project_git_root` gives no root, it SHALL give none and
run no git command. Otherwise, with `<repo>` that root and every git step
through a `GitVcs` at `root` with the config's `timeouts`, it SHALL:

1. read rust-vcs `list_branches` with the prefix `osq/`, and
   `worktree_list`. A worktree entry is gone when its path is not a
   directory. A branch is missing when no worktree entry holds it as its
   branch, or the entry that does is gone. With no missing branch it SHALL
   give none and run no further git command;
2. when an entry is gone, run `worktree_prune` once and record
   `worktree-prune` for the root, as rust-approve "Worktree approval"
   records;
3. for each missing branch in the listed order, with `<folder>` the
   branch's name after `osq/` and `<worktree>` the path approve gives a
   change's worktree, the parent of rust-vcs `stacked_root` for the
   config's `vcs`, `<repo>` and `home`, joined with `<folder>`:
   - read rust-vcs `show` for the branch and
     `openspec/changes/<folder>/.run/approved`. When it gives none, or
     text rust-core `Seal::parse` refuses, the outcome is `NoSeal` and
     nothing is written, so a branch without an approved active change,
     such as an archived one, is never rebuilt;
   - otherwise create `<worktree>`'s parent folders, run `worktree_add`
     with `<worktree>` and the branch, record `worktree-add` for the root,
     and, when `vcs.prepare` is set, run it in `<worktree>` with
     rust-harnesses `run_verify` and the request rust-approve "Worktree
     approval" step 2 gives. The outcome is `Rebuilt`;
   - an error in that step gives the outcome `Failed` holding the error's
     display, or, for a prepare that exits other than 0 or cannot run,
     `prepare failed in worktree <worktree> on branch <branch>:`, a
     newline and its output or the error's display. Nothing is rolled
     back, and the branches after it are still handled.

An error in step 1 or 2 SHALL give `PassError::Vcs`. `WorktreeRebuild` and
`WorktreeOutcome` SHALL be public and derive `Debug`, `Clone`, `PartialEq`
and `Eq`. A `WorktreeRebuild` holds `folder: String`, `path: PathBuf`, the
`<worktree>`, and `outcome: WorktreeOutcome`, one of `Rebuilt`, `NoSeal`
and `Failed(String)`, and displays as:

- `Rebuilt`: `recreated worktree <path> for <folder>`;
- `NoSeal`: `worktree of <folder> not recreated: osq/<folder> holds no approved change`;
- `Failed`: `failed to recreate worktree <path> for <folder>: <message>`.

#### Scenario: Missing worktrees are rebuilt
- **WHEN** a test builds a git repository whose `osq.toml` holds `enabled = true`, an `author` and a `worktreeRoot` naming a scratch folder under `[vcs]`, with worktrees on `osq/001-a` and `osq/002-b` at `<worktreeRoot>/<the repository folder's name>/<folder>`, each with its change folder, `.run/approved` holding a seal included, committed on its branch, makes the row's edit, and runs `rebuild_worktrees`, then runs it again
- **THEN** the first run gives the row's outcomes in branch order, each rebuilt worktree's folder exists at the path it had, has `osq/<folder>` checked out and holds the change's `proposal.md`, `git worktree list` names each worktree once, and the second run gives the row's second result:

| Edit | Outcomes | Second run |
|---|---|---|
| none | none | none |
| remove the folder of `001-a`'s worktree | `001-a` `Rebuilt` | none |
| run `git worktree remove --force` on `001-a`'s worktree | `001-a` `Rebuilt` | none |
| remove the folders of both worktrees | `001-a` `Rebuilt`, `002-b` `Rebuilt` | none |
| remove both folders, and write a regular file at the path of `001-a`'s worktree | `001-a` `Failed` with a message that is not empty, `002-b` `Rebuilt` | `001-a` `Failed` |
| commit `approved` and a line break as `001-a`'s `.run/approved` on its branch, then remove its worktree's folder | `001-a` `NoSeal` | `001-a` `NoSeal` |
| in `001-a`'s worktree, commit the move of its change folder to `openspec/changes/archive/001-a`, then remove the worktree's folder | `001-a` `NoSeal` | `001-a` `NoSeal` |
| create the branch `osq/009-x` at `main` | `009-x` `NoSeal` | `009-x` `NoSeal` |

#### Scenario: Rebuild with git off
- **WHEN** a test runs `rebuild_worktrees` on a root that is no git repository, and on the repository of "Missing worktrees are rebuilt" with the folder of `001-a`'s worktree removed and `enabled = false` under `[vcs]` in `osq.toml`
- **THEN** each gives none, and in the repository the worktree's folder is still missing

#### Scenario: Prepare runs in a rebuilt worktree
- **WHEN** a test runs `rebuild_worktrees` on the repository of "Missing worktrees are rebuilt" with the folder of `001-a`'s worktree removed and the row's `prepare` under `[vcs]` in `osq.toml`
- **THEN** the outcome of `001-a` is the row's, and the worktree's folder exists:

| `prepare` | Outcome |
|---|---|
| `touch prepared.txt` | `Rebuilt`, and the worktree holds `prepared.txt` |
| `echo broken; exit 3` | `Failed` with a message that starts `prepare failed in worktree ` and holds ` on branch osq/001-a:` and `broken` |

#### Scenario: Rebuild lines
- **WHEN** a `WorktreeRebuild` for the folder `001-a` and the path `/w/001-a` is displayed with the row's outcome
- **THEN** it reads the row's text:

| Outcome | Text |
|---|---|
| `Rebuilt` | `recreated worktree /w/001-a for 001-a` |
| `NoSeal` | `worktree of 001-a not recreated: osq/001-a holds no approved change` |
| `Failed` holding `no` | `failed to recreate worktree /w/001-a for 001-a: no` |

### Requirement: Cut starts
In the schedule step, after the land start rust-loop "Land starts"
describes and whether or not the holds hold starts, a pass SHALL start a
cut lane for each stacked approval that rust-vcs `read_stack_cut` gives a
`Cut` or a `Halt`, so each one is cut into its worktree, or halted, as a
scheduled start (ADR 031 section 2), and its tasks then start in later
passes as any worktree change's do. With the config's `vcs.enabled` off, or
when rust-vcs `project_git_root` gives no root, it SHALL start none and run
no git command. Otherwise, with `<repo>` that root and the process's `HOME`,
empty when unset, it SHALL visit each folder directly under rust-vcs
`stacked_root` for the config's `vcs`, `<repo>` and `HOME`, in name order,
that holds `openspec/changes/<folder>/`, the stacked copy, and SHALL pass
over one whose stacked copy holds `.run/regressed/change.md` or whose cut
lane is live. For each other, it reads `read_stack_cut` through a `GitVcs`
at the root with the config's `timeouts`; a git error passes over that
folder for this pass.

A cut lane SHALL be one OS thread named `osq-cut-<folder>` that builds its
own features with the loop's `Registry`, runs the invocation of `approve`
with `<id>`, the folder's leading digits or the folder when it leads with
none, and `--cut` at the loop's root through `run_command`, once, and sends
exactly one `LaneReport` holding the folder, as a land lane does. The lane
is live until housekeeping takes its report, `wait_lanes` waits for it, and
housekeeping appends no `lane_failed` event for it, since its change is no
active change. The pass SHALL list the folders of the cut lanes it started
in the report's `started`, after the folders of the task lanes and the land
lane, in name order.

While `Loop::run` runs, a cut lane that finished SHALL send one signal through
the wake source's sender after its report, because the end of a cut changes no
watched file and the change that was cut can start. A cut lane that failed sends
none, so a cut that keeps failing is tried once per poll and not without a
pause.

#### Scenario: Pass cuts stacked approvals
- **WHEN** a test runs a pass of a `Loop` whose registered `approve` feature records its arguments and gives an `Output`, on a scratch git repository whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, whose branch `osq/001-a` holds `openspec/changes/archive/001-a/.run/approved` with `sha256:1\n`, and whose stacked approvals root holds the stacked copies below, then calls `wait_lanes` with 10 seconds and runs a second pass
- **THEN** the first pass's `started` is `002-b`, `004-d`, the `approve` calls are `002 --cut` and `004 --cut`, and the second pass takes both lanes as finished and, as the stacked copies are unchanged, starts them again:

| Stacked copy | `.run/stacked-on` | Other files |
|---|---|---|
| `002-b` | `001-a sha256:1\n` | none |
| `003-c` | `009-z sha256:9\n`, with branch `osq/009-z` holding `openspec/changes/009-z/.run/approved` with `sha256:9\n` | none |
| `004-d` | `001-a sha256:7\n` | none |
| `005-e` | `001-a sha256:1\n` | `.run/regressed/change.md` |
| `006-f` | none | none |

#### Scenario: No cuts with git off
- **WHEN** a test runs a pass of a `Loop` whose `approve` feature records its arguments, on a copy of the loop fixture that is no git repository, and on the repository of "Pass cuts stacked approvals" with `enabled = false` under `[vcs]`
- **THEN** each pass's `started` holds no stacked folder and `approve` is never called

#### Scenario: A live cut lane is not started twice
- **WHEN** a test runs two passes of the `Loop` of "Pass cuts stacked approvals" whose `approve` feature blocks until the test releases it, without calling `wait_lanes` between them
- **THEN** the first pass starts `002-b` and `004-d`, the second starts neither, and `approve` is called twice in all before the test releases it

#### Scenario: A finished cut wakes the loop
- **WHEN** a test runs `Loop::run` with a `Wake::new()` and an `approve` feature that gives an `Output`, on a scratch repository with git on and `[watch]` `pollSeconds = 30`, whose branch `osq/001-a` holds the archived `001-a` with the approval `sha256:1` and whose stacked copy `002-b` holds `.run/stacked-on` with `001-a sha256:1`, until a report takes a lane
- **THEN** the loop gets there in under 20 seconds

#### Scenario: A failed cut waits for the poll
- **WHEN** the same test's `approve` feature fails and `pollSeconds` is 2
- **THEN** the report that takes the lane comes at least one second after the first

### Requirement: Autopilot starts
In the schedule step, after the cut starts rust-loop "Cut starts"
describes, a pass SHALL start the autopilot lane, the scheduled planner
start of ADR 033 decision 4, when all of these hold: the config's
`autopilot.enabled` is true, rust-config `autopilot_blocker` gives `None`
for the config, the pass's holds have no `autopilot_stop` and do not hold
starts, and no autopilot lane is live. Otherwise it starts none.

The autopilot lane SHALL be one OS thread named `osq-autopilot` that builds
its own features with the loop's `Registry`, runs the invocation of
`queue` with the one argument `--autopilot` at the loop's root through
`run_command`, once, and sends exactly one `LaneReport` whose folder is
`autopilot`: `LaneOutcome::Finished` when the command gave an `Output`, and
`LaneOutcome::Failed` holding the `FeatureError`'s display when it gave an
error, or the panic's message when its body panicked. The lane is live
until housekeeping takes its report, and `wait_lanes` waits for it as for a
task lane. Housekeeping appends no `lane_failed` event for it, since it has
no change, and the pass report lists its report in `lanes` only when it is
`Failed`, so a step that started nothing writes no watch log line. The pass
never lists the lane in `started`.

#### Scenario: Pass runs the autopilot step
- **WHEN** a test runs a pass of a `Loop` whose registered `queue` feature records its arguments and gives an `Output`, on a scratch git repository with the row's `osq.toml` and files, where `<on>` is `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"\n[vcs]\nenabled = true`, then calls `wait_lanes` with 10 seconds and runs a second pass
- **THEN** the `queue` calls of the first pass are the row's, neither pass lists `autopilot` in `started`, and the second pass's `lanes` hold no `autopilot` report:

| `osq.toml` | Files | `queue` calls |
|---|---|---|
| `<on>` | none | one, with `--autopilot` |
| none | none | none |
| `[autopilot]\nenabled = true\n[vcs]\nenabled = true` | none | none |
| `[autopilot]\nenabled = true\n[planner]\nharness = "pi"\nmodel = "m"` | none | none |
| `<on>` | `openspec/.run/autopilot-stop.md` with `reason: halted`, `item: x`, `command: osq retry 001 1` and `at: 2026-11-04T10:00:00.000Z` | none |
| `<on>` | an approved active change `001-a` whose `.run/paused.md` holds starts until an hour after `now_ms` | none |

#### Scenario: Autopilot lane that fails
- **WHEN** a test runs a pass as in "Pass runs the autopilot step" with `<on>`, with a `queue` feature that gives a `Failed` error with the message `no`, and in a second case one that panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `autopilot` failed with `queue failed: no`, or with a message holding `boom`, no change folder gains a `lane_failed` event, and the test's thread does not panic

#### Scenario: A live autopilot lane is not started twice
- **WHEN** a test runs two passes as in "Pass runs the autopilot step" with `<on>`, with a `queue` feature that blocks until the test releases it, without calling `wait_lanes` between them
- **THEN** `queue` is called once in all before the test releases it

### Requirement: Bookkeeping out of git
Before it opens the lock file, `take_change_lock` SHALL write
`<change>/.run/.gitignore` when that path does not exist, holding these lines,
each followed by a newline:

- `/.gitignore`
- `/delivery.lock`
- `/delivered/`
- `.*.tmp`

So git never lists the change lock, a delivery cursor, or a temporary file of
rust-storage `write_durable` anywhere under `.run/`, nor the file itself. A
project needs no setup, and one set up by an earlier osq gets the file the next
time a change's lock is taken. An existing `.run/.gitignore` SHALL keep its
bytes. An error writing it SHALL return `ChangeLockError::Io` with `name` and
the error's display text.

A file git already tracks stays tracked, and osq keeps working with it. The
archive then drops it from git, because the archived folder's copy is ignored.

#### Scenario: Bookkeeping files git lists
- **WHEN** a test takes and drops the lock of the change `001-a` in a repository made by `git init`, then writes `.run/delivered/seen`, `.run/delivered/.seen.tmp`, `.run/.approved.tmp`, `.run/done/.1.tmp`, `.run/approved`, `.run/done/1` and `.run/events/change.jsonl` in it, and runs `git ls-files --others --exclude-standard .` in the change folder
- **THEN** git lists exactly `.run/approved`, `.run/done/1` and `.run/events/change.jsonl`, and `.run/.gitignore` holds `/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n`

#### Scenario: Existing run gitignore
- **WHEN** a change's `.run/.gitignore` holds `mine\n` and its lock is taken
- **THEN** the lock is `Held`, and the file still holds `mine\n`

#### Scenario: Run gitignore that cannot be written
- **WHEN** a change's `.run/.gitignore` is a symbolic link to a file in a folder that does not exist, and `take_change_lock` runs
- **THEN** it returns `ChangeLockError::Io` with `change` `001-a` and a message that is not empty, and there is no `.run/delivery.lock`

### Requirement: Change news
`ChangeNews` in `osq-kernel-loop` SHALL tell a reader outside the loop which
changes the files of a moment ago belong to, so a server can say what to read
again (ADR 034 section 8). The loop itself SHALL NOT use it: a wake signal
carries no data.

`ChangeNews::open(root: &Path, home: &Path, config: &Config, timing:
NewsTiming) -> Result<ChangeNews, WakeError>` SHALL watch, from then on:

- `<root>/openspec/`, recursively;
- when rust-vcs `project_git_root` finds a repository, the change folder of
  every other tree rust-storage `change_trees` gives for its worktrees and
  the folders of rust-vcs `stacked_root`, recursively. That is the first of
  `changes/<folder>`, `changes/archive/<folder>` and
  `changes/rejected/<folder>` that exists there, and nothing else of the tree;
- the file rust-vcs `tree_record_path` names, by watching its folder alone.

It is an `Iterator` of `Vec<u64>`. `next` SHALL wait for a file event, gather
every event of the next `timing.gather`, and give one item: the sorted ids of
the changes the paths belong to, each once, an id being the number the change
folder's name starts with. The item SHALL be empty when anything may have
changed: a path below `openspec` in no change folder, a change folder whose
name starts with no number, or the tree record. A path "Wake source" calls the
loop's own bookkeeping, and any other file beside the tree record, SHALL give
no news. Only an event that wakes the loop by its kind counts.

After each gathering, and whenever `timing.poll` passes with no event, it
SHALL look the trees up again. When the folders to watch differ, or one of
them was named by an event itself and so may have been removed and made
again, it SHALL watch the new ones and give the empty item instead of the
gathered one. When git cannot answer or a new folder cannot be watched, it
SHALL keep the watches it has; at the start it then watches the checkout
alone.

`stopper(&self) -> NewsStop` SHALL give a cloneable handle whose `stop(&self)`
ends the wait that runs, also while it gathers. That `next` and every later
one give `None`, and the watches are dropped. `watched(&self) ->
Vec<PathBuf>` SHALL give the recursively watched folders, `<root>/openspec`
first, and none after a stop. A folder that cannot be watched at the start
SHALL be the `WakeError` of "Wake source".

#### Scenario: News of a file
- **WHEN** a test opens the news of a project without git with a gathering time of 200 milliseconds, and then writes the row's existing files below `openspec/`
- **THEN** `next` gives the row's item, and when the row has two files no second item follows within half a second:

| Files | Item |
|---|---|
| `changes/001-a/tasks/1.md` | 1 |
| `changes/001-a/tasks/1.md`, `changes/001-a/tasks/2.md` | 1 |
| `changes/010-b/tasks/1.md`, `changes/001-a/tasks/1.md` | 1, 10 |
| `changes/archive/002-c/proposal.md` | 2 |
| `changes/rejected/003-d/proposal.md` | 3 |
| `changes/001-a/.run/events/1.jsonl` | 1 |
| `specs/core/spec.md` | empty |
| `queue.md` | empty |
| `changes/notes/a.md` | empty |
| `changes/001-a/tasks/1.md`, `specs/core/spec.md` | empty |

#### Scenario: No news of bookkeeping
- **WHEN** a test writes `.run/delivery.lock`, `.run/delivered/run` and `.run/output/1.jsonl` of the change `001-a`, waits half a second, and then writes its `proposal.md`
- **THEN** no item comes in that time, and the next one is 1

#### Scenario: News from a worktree
- **WHEN** a project with git on has the change `002-b` in its checkout and the approved change `001-a` in a worktree on `osq/001-a`, and a test writes in the worktree a file of `001-a`, then a file of its copy of `002-b`, then moves `001-a` to the worktree's `changes/archive/`, then writes a file of it there
- **THEN** `watched` is the checkout's `openspec` and then the worktree's `openspec/changes/001-a`, and the items are 1 for the first write, none for the second, the empty item for the move and 1 for the last write

#### Scenario: News after a folder is made again
- **WHEN** the news of a project with the approved change `001-a` in a worktree is open, the change's folder there is removed and made again with its `.run/approved` within the gathering time, and after the first item its `proposal.md` is written
- **THEN** the items are the empty one and then 1

#### Scenario: News of a stacked approval
- **WHEN** a project with git on has the change `003-c` in the folder `003-c` of its `stacked_root` and in no worktree, the news is opened, and a file of the change is written there
- **THEN** `watched` is the checkout's `openspec` and then that folder's `openspec/changes/003-c`, and the item is 3

#### Scenario: News follows the trees
- **WHEN** a worktree on `osq/001-a` with that change approved is added after the news of the project was opened, with the row's cause, and then a file of the change is written there, and then a file beside the tree record
- **THEN** the items are the empty one and then 1, and the last write gives none:

| Cause | Poll |
|---|---|
| a line is written to `.git/osq-trees.jsonl` | 60 seconds |
| none | 300 milliseconds |

#### Scenario: News stops
- **WHEN** a file of a change is written, `next` is called, and `stop` is called on another thread 50 milliseconds later, inside the gathering time
- **THEN** that `next` and the one after it give `None`, and `watched` is empty

#### Scenario: News without a project
- **WHEN** the news is opened for a root with no `openspec` folder
- **THEN** it gives a `WakeError` with the path `<root>/openspec`

### Requirement: Operation entry point
`run_operation(features: &[Box<dyn Feature>], call: &Call) -> OperationRun`
in `osq-kernel-loop` SHALL be the one way an app runs an operation, as ADR
034 section 2 says. It calls `call` on the first feature whose
`operations()` lists the call's operation, or gives
`FeatureError::unknown_operation` with its name, calls no feature and
delivers nothing. After an operation whose access is `Read` it SHALL deliver
nothing, since a read makes no event and may run many times a minute. After
any other, whatever the result, it delivers events for the call's `root` as
rust-loop "Event delivery" says. It does not judge who may call; the app
does that.

`OperationRun` SHALL be public, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `result: Result<Reply, FeatureError>`, and `failures` and
`warnings` as `CommandRun` does.

#### Scenario: Operations through the entry point
- **WHEN** `run_operation` runs the row's operation on a scratch root whose active change `001-a` has one undelivered `rejected` event, with the features `first`, which lists `read`, `plan`, `human` and `local`, each with the access of its name, and `second`, which lists `read` and `other`, both with `Read` access, and both of which react to `rejected`
- **THEN** it gives the row's result with no failures and no warnings, and the row's calls happen in order:

| Operation | Result | Calls |
|---|---|---|
| `read` | `first`'s reply | `first` answers |
| `plan` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `human` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `local` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `other` | `second`'s `Conflict` error | `second` answers |
| `nope` | `UnknownOperation` error displayed `unknown operation: nope` | none |

#### Scenario: Delivery reports of an operation
- **WHEN** a feature `sour`, whose `react` fails, answers an operation with `Plan` access on a root whose change `001-a` has a `change.jsonl` with the line `not json` and then one `rejected` line
- **THEN** the run holds the operation's reply, one failure that names `sour`, and one warning that byte 0 of `change.jsonl` was passed over

### Requirement: Printed run
`CommandRun::printed(self) -> Printed` SHALL give what osq prints for a run,
and SHALL be the one place that decides it, for the command line and for a
server that runs a command for another machine. An `Output` gives its text as
`stdout`, its lines on `stderr` and its code. An error gives no `stdout`, its
lines and then its display on `stderr`, and the code 1. The warnings and then
the failures follow on `stderr`, and a failure makes the code 1. Every line of
`stderr` ends with a newline.

#### Scenario: Printed runs
- **WHEN** a test prints a run with the row's result, warnings and failures
- **THEN** it gives the row's streams and code:

| Result | Warnings | Failures | `stdout` | `stderr` | Code |
|---|---|---|---|---|---|
| `out\n` with the code 3 and the lines `a` and `b` | none | none | `out\n` | `a\nb\n` | 3 |
| `out\n` with the code 0 | `w1`, `w2` | one | `out\n` | `w1\nw2\n`, the failure's display and `\n` | 1 |
| `land` fails with `no` after the line `a` | `w1`, `w2` | one | empty | `a\nland failed: no\nw1\nw2\n`, the failure's display and `\n` | 1 |
| the same | none | none | empty | `a\nland failed: no\n` | 1 |

### Requirement: Work on a database
`run_command` and `run_operation` SHALL call `check_state` of rust-storage
first. When it fails they give its message as the error of the command or
operation, call no feature and deliver nothing.

`Wake` and `ChangeNews` SHALL also watch `state_wake_folder` of rust-storage,
when there is one. A file there named after a change is news of that change, and
any other file is news of anything.

#### Scenario: A project whose database is missing
- **WHEN** a command and an operation run in a project with a database, and again after `osq.toml` names one that is missing
- **THEN** the first two run and the event of the change is delivered, and the last two give the message, with no feature called

#### Scenario: A database write wakes the loop
- **WHEN** a test moves a cursor and then approves a change in a project with a database
- **THEN** the cursor wakes nothing, and the approval gives `Woke::Signal`

#### Scenario: News of a database write
- **WHEN** a test approves the change `007-seven` and then the queue in a project with a database
- **THEN** the news is `[7]` and then empty, which means anything

#### Scenario: News after a move
- **WHEN** `osq.toml` names a database while the news of a project of files is read, and a change is approved
- **THEN** the news is empty and then the id of the change

### Requirement: Daily backup
After each delivery, which is after a command, after an operation that may write
and in each pass of the loop, the loop SHALL call `back_up_state` with the
`[state]` settings of `osq.toml`, a leading `~` of `backupDir` being the home
folder. One process does so once a day for each project. When it fails, the run
or pass SHALL have the warning `today's backup of the database failed: <why>` and
go on as without it.

#### Scenario: A backup after a command
- **WHEN** a project on a database with `keepBackups = 1` and `backupDir = "~/kept"` has a backup of an older day, a command runs, the new backup is removed and the command runs again
- **THEN** after the first run only the backup of today is there, after the second none, and neither has a warning

#### Scenario: A backup that fails
- **WHEN** a file is in the place of the backup folder, and an operation that may write runs and then a command
- **THEN** both work, and only the first has the warning
