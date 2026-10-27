## MODIFIED Requirements

### Requirement: Active sync
For an active change, `sync` SHALL take the default branch into
`osq/<folder>` as TypeScript's `syncWithDefaultBranch` does for an active
change. It SHALL run the steps of "Land sync" with the active folder
`openspec/changes/<folder>` in the worktree in place of the archived
folder, so the requirements base, the deltas and `.run/events/change.jsonl`
are the active folder's, with these differences:

- Between step 1 and step 2 it SHALL pick the tasks "Active sync verify"
  runs: each task rust-storage `read_now_facts` of the active folder gives
  that is `done` and neither `regressed` nor `manual`, in numeric order of
  its id, whose `tasks/<id>.md` rust-specs `read_task_file` reads with a
  `verify` that is not empty. A task whose file does not read is passed
  over. When rust-storage `read_done_scope` of the active folder gives a
  `DoneScope` for a picked task and rust-storage `task_scope_hash` of the
  worktree with the task file's `scope`, taken then, equals its
  `scope_hash`, the task is also kept for "Active sync recertification"
  with that `DoneScope`.
- Step 3 SHALL write the default branch's copies and stage them as it
  says, with the capabilities the active folder has a delta for, and SHALL
  not apply the active folder's deltas: no `merge_change` runs, and the
  living specs keep the default branch's text.
- Step 5 SHALL run "Active sync verify" and then "Active sync
  recertification" in place of "Land sync verify", before the `synced`
  event.
- Every stop, after "Land sync" undoes its own writes, SHALL also write
  back each file "Active sync recertification" wrote as it was before,
  removing one that was absent.

Every failure of the active sync, a stop or any other error, from step 1
on, SHALL then append to the active folder's `.run/events/change.jsonl` a
`sync_stopped` event, through rust-core's `Envelope` and `event_line`,
with the current time in ISO 8601 UTC to the millisecond and the data
`reason`, the stop's reason or `sync_failed` for any other error,
`message`, the failure's message, and `defaultBranch`, creating its
folder. That event SHALL not be staged or committed, and `sync` SHALL fail
with the failure's message. A refusal of "Sync command" appends nothing.

#### Scenario: Active sync equals TypeScript's
- **WHEN** a test runs `sync` with each row's `query` of `tests/fixtures/sync-message-golden/sync.json` whose name starts with `active-`, on a land repository built for the row as `tests/fixtures/sync-message-golden/print-sync-message-goldens.mjs.txt` builds it, with task 1's done marker written with rust-storage `task_scope_hash` as the script writes it with `computeTaskScopeHash`
- **THEN** the output, error, `tip`, `status`, `regressed` and `spec` equal the row's as "Sync equals TypeScript's" compares them; when the row has `changeEvents` and `taskEvents`, the lines the run added to the active folder's `.run/events/change.jsonl` and `.run/events/1.jsonl`, each parsed as JSON with its `timestamp` replaced by `<ts>` and a numeric `data.duration` by `<ms>`, equal them; and the active folder's `.run/done/1`, with a `recertified_at` line's value replaced by `<ts>`, equals the row's `done`; `<wt>` stands for the worktree's path:

| Row | Query | Result |
|---|---|---|
| `active-recert-001` | `1` | `Synced osq/001-alpha-orders with main\n`, task 1 recertified |
| `active-clean-001` | `001` | `Synced osq/001-alpha-orders with main\n`, task 1's marker kept |
| `active-current-001` | `1` | `osq/001-alpha-orders already has main\n` |
| `active-red-001` | `1` | `001-alpha-orders: verify of task 3 failed on osq/001-alpha-orders merged with main:\nbroken` |
| `active-code-conflict-001` | `1` | `001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them` |
| `active-spec-001` | `1` | `Synced osq/001-alpha-orders with main\n`, with `main`'s `orders` spec |
| `active-prepare-001` | `1` | `prepare failed in worktree <wt> on branch osq/001-alpha-orders:\nnope\n` |
| `active-running-001` | `1` | `001-alpha-orders has a task running; run osq sync 1 after it ends` |
| `active-dirty-001` | `1` | `<wt> has uncommitted changes: notes.txt; commit or discard them first` |
| `active-unapproved-001` | `1` | `No change "1" runs in an osq worktree` |
| `active-watcher-001` | `1` | `a watcher runs for this project (pid <pid>); it syncs 001-alpha-orders before the change's next attempt, or stop it and run osq sync 1 again` |

### Requirement: Land sync
After "Land refusals" pass for a change that has not landed, and before
"Land commit", `land` SHALL take the default branch into `osq/<folder>`
in the change's worktree, as TypeScript's `syncWithDefaultBranch` does
for an archived change, with a `GitVcs` at the worktree's path built as
"Land git limits" says. The archived folder is
`openspec/changes/archive/<folder>` in the worktree, and `<id>` is the
folder's text before its first `-`, or the whole name without one. When
the default branch is an ancestor of the worktree's HEAD, `land` SHALL
write nothing here. Otherwise it SHALL work in this order:

1. Before it writes anything, for each folder directly under the archived
   folder's `specs/` that holds a `spec.md`, in byte order of the folder
   names, it SHALL read the names rust-specs `parse_delta` gives under
   `modified`, then `removed`, then each rename's `from`. For each name it
   SHALL compare the requirement's `raw` text, from rust-specs
   `parse_living_spec` of `openspec/specs/<capability>/spec.md` read with
   the vcs kernel's `show`, at the requirements base and at the default
   branch, where a missing file or requirement counts as none. The
   requirements base is the trimmed text of the archived folder's
   `.run/requirements-base`, or of `.run/base` when that is absent or
   blank, and none when both are, and then the base side is none. When any
   of them differs, the sync SHALL stop with the reason
   `requirement_changed` and the message `<folder>: <default branch>
   changed requirements this change rewrites since it was approved:
   <capability>: <requirement>, ...; run osq plan <id> to revise the plan
   against <default branch>`, the pairs joined by `, `.
2. It SHALL keep the bytes of the archived folder's
   `.run/events/change.jsonl`, or note that it is absent, take `<n>` as
   `count_commits` from the worktree's HEAD to the default branch, and
   merge the default branch with `merge(<default branch>, false)`. A
   conflict at a path that is `openspec/specs` or under `openspec/specs/`,
   that is `openspec/changes/archive` or under `openspec/changes/archive/`,
   or whose file name is `Cargo.lock`, is resolved in step 3. When any
   other path conflicts, the sync SHALL stop with the reason
   `sync_conflict` and the message `<folder>: <paths joined by ", ">
   conflict with <default branch>; run osq plan <id>, and approving the revised plan reopens the tasks that own those files and every task after them`, naming only
   those other paths in the merge's order.
3. For each conflicting path under `openspec/changes/archive/`, it SHALL
   write the default branch's copy, read with `show`, or remove the file
   when the default branch has none. For each capability folder directly
   under the worktree's `openspec/specs/` and each capability the archived
   folder has a delta for, in byte order and once each, it SHALL write the
   default branch's copy of `openspec/specs/<capability>/spec.md`, or
   remove that file when the default branch has none, leaving a capability
   alone when the default branch has none and the file does not exist. It
   SHALL stage every path this writes or removes. It SHALL then apply the
   archived folder's deltas with rust-specs `merge_change` over the
   worktree's `openspec/specs/`, as archive does: it writes each merged
   text to `openspec/specs/<capability>/spec.md`, creating folders, or, for
   a capability the change empties, removes that file and the
   capability's `osq.yml`; and it stages each delta capability's
   `openspec/specs/<capability>/spec.md`. A `MergeChangeError` SHALL stop
   with the reason `sync_failed` and its display. Then, for each
   conflicting path whose file name is `Cargo.lock`, in byte order, it
   SHALL write the default branch's copy, or remove the file when it has
   none, run `cargo update --workspace --offline` in the lock file's folder
   in the worktree, and stage the lock file. A command that does not exit 0
   SHALL stop with the reason `sync_failed` and the message `<folder>:
   rebuilding <lock file> failed on osq/<folder> merged with <default
   branch>:`, a newline, and the command's output tail.
4. When `vcs.prepare` is set, it SHALL run it in the worktree. A command
   that does not exit 0 SHALL stop with the reason `sync_failed` and the
   message `prepare failed in worktree <worktree> on branch osq/<folder>:`,
   a newline, and the command's whole output, where `<worktree>` is the
   worktree's path as `worktree_list` gives it.
5. It SHALL run "Land sync verify", then append to the archived folder's
   `.run/events/change.jsonl` a `synced` event, through rust-core's
   `Envelope` and `event_line`, with the current time in ISO 8601 UTC to
   the millisecond and the data `defaultBranch`, `commits` `<n>`, and
   `duration`, the whole milliseconds from the merge's start to this
   step, and stage that file.
6. It SHALL commit the index with `commit(&[], message, author)`, with
   `vcs.author` as the author and the message `osq: <id> sync <default
   branch>`, a blank line, and `Osq-Change: <folder>`. A `VcsError` SHALL
   stop with the reason `sync_failed` and its display.

A `VcsError` from any other git read or write after the merge starts SHALL
stop with the reason `sync_failed` and its display. Every stop after the
merge starts SHALL first run `merge_abort`, ignoring its error, then write
the kept bytes of `.run/events/change.jsonl` back, or remove the file when
it was absent, so the worktree's HEAD and its tracked files are as they
were. A `VcsError` before the merge starts fails as "Land settings" says.

Each command this requirement runs SHALL go through rust-harnesses
`run_verify` as "Land after-land command" runs its command, with the
worktree or the lock file's folder as the working folder, and a start
error counts as exit code 1 with its display as the output. A command's
output tail is its last `limits.cardOutputLines` lines after its
trailing blank lines are dropped, joined by newlines.

A stop SHALL fail `land` with `FeatureError::failed` for the command
`land` and the stop's message, after "Land stop record" when it records
the stop. After a sync commit, "Land commit"'s tip and "Land message"'s
`Osq-Head` SHALL be that commit, read again from the worktree.

In the scenarios, the orders spec with the requirement `<R>` is `# orders Specification\n\n## Purpose\nOrders.\n\n## Requirements\n\n### Requirement: <R>\nThe system SHALL <r>.\n\n#### Scenario: <R> works\n- **WHEN** <r>\n- **THEN** <r>\n`, with `<r>` the name in lowercase.

#### Scenario: Sync before the land
- **WHEN** `land` runs with the query `1` on a land repository holding the row's change, after `main` gained the row's commit
- **THEN** it lands the change: its output begins `Landed <folder> as `, the land commit's tree equals the tree of the branch's tip, the branch's tip is a commit whose first parent is the tip before `land` ran, whose second parent is the old tip of `main`, and whose message is `osq: 001 sync main\n\nOsq-Change: <folder>\n`, the land commit's message holds `Osq-Head: <that commit>`, the archived folder's `.run/events/change.jsonl` on the branch ends with a `synced` event whose `defaultBranch` is `main` and whose `commits` is 1, and the row's check holds on the branch:

| Change | `main`'s commit | Check |
|---|---|---|
| the fixture change | adds `other.txt` holding `other\n` | `other.txt` holds `other\n` and `src/one.txt` holds `two\n` |
| the worktree change `001-alpha-orders` whose branch's commit also adds `openspec/specs/orders/spec.md` holding the orders spec with the requirement `Alpha`, and whose archived folder holds `proposal.md` holding `---\ntitle: A\n---\n## Verify\n\nx\n` and `specs/orders/spec.md` holding `## ADDED Requirements\n\n### Requirement: Alpha\nThe system SHALL alpha.\n\n#### Scenario: Alpha works\n- **WHEN** alpha\n- **THEN** alpha\n` | adds `openspec/specs/orders/spec.md` holding the orders spec with the requirement `Beta` | `openspec/specs/orders/spec.md` holds `### Requirement: Alpha` once and `### Requirement: Beta` once, and no line starting `<<<<<<<`, `=======` or `>>>>>>>` |
| the worktree change `001-alpha-orders` whose branch's commit also adds `openspec/changes/archive/000-base/notes.md` holding `branch\n`, with the fixture change's archived files | adds `openspec/changes/archive/000-base/notes.md` holding `main\n` | `openspec/changes/archive/000-base/notes.md` holds `main\n` |

#### Scenario: Sync rebuilds a conflicting lock file
- **WHEN** `main` holds a Cargo workspace whose root `Cargo.toml` is `[workspace]\nmembers = ["crates/*"]\nresolver = "2"\n`, with the crate `crates/base` and its `Cargo.lock`, the fixture change's branch then adds the crate `crates/alpha` and its rebuilt `Cargo.lock`, `main` then adds the crate `crates/beta` and its rebuilt `Cargo.lock`, so the merge conflicts only in `Cargo.lock`, and `land` runs with the query `1`
- **THEN** it lands the change, and on the branch's tip `Cargo.lock` names `alpha`, `base` and `beta`, holds no line starting `<<<<<<<`, and `cargo metadata --offline --locked --format-version 1` exits 0 in the worktree

#### Scenario: Sync stops
- **WHEN** `land` runs with the query `1` on a land repository holding the fixture change, after `main` gained the row's commit, with the row's settings
- **THEN** it gives a `Failed` error for the command `land` whose message is the row's, where `<wt>` is the worktree's path; `main` and the checkout's HEAD are where they were; the worktree's status is empty; and the branch's tip is the row's tip, where `<old>` is the tip before `land` ran:

| `main`'s commit | Settings | Message | Tip |
|---|---|---|---|
| writes `src/one.txt` holding `main\n` | none | `001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them` | the stop record's commit |
| writes `src/one.txt` holding `main\n`, and adds `sub/Cargo.lock` holding `main\n` while the branch held `sub/Cargo.lock` holding `branch\n` | none | `001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them` | the stop record's commit |
| adds `sub/Cargo.toml` holding `[package\n` and `sub/Cargo.lock` holding `main\n` while the branch held `sub/Cargo.lock` holding `branch\n` | none | starts `001-alpha-orders: rebuilding sub/Cargo.lock failed on osq/001-alpha-orders merged with main:\n` | `<old>` |
| adds `other.txt` | `prepare = "echo nope; exit 1"` under `[vcs]` | `prepare failed in worktree <wt> on branch osq/001-alpha-orders:\nnope\n` | `<old>` |
| adds `other.txt` | a `pre-commit` hook that exits 1, set with the checkout's local `core.hooksPath` | the display of the sync commit's `VcsError`, which starts `git ` and holds ` failed: ` | `<old>` |

#### Scenario: Requirement changed since approval
- **WHEN** `main` holds the orders spec with the requirement `Order totals` at commit `B`, the worktree change `001-alpha-orders` cut from `B` holds an archived folder with `.run/base` holding `B` and `specs/orders/spec.md` holding `## MODIFIED Requirements\n\n### Requirement: Order totals\nThe system SHALL total orders twice.\n\n#### Scenario: Order totals works\n- **WHEN** order totals\n- **THEN** order totals\n`, `main` then gains commit `C` that changes the text of `Order totals`, and `land` runs with the query `1`, with the row's `.run/requirements-base` committed in the archived folder
- **THEN** `land` gives the row's result:

| `.run/requirements-base` | Result |
|---|---|
| none | `Failed` with `001-alpha-orders: main changed requirements this change rewrites since it was approved: orders: Order totals; run osq plan 001 to revise the plan against main`, the branch's tip the stop record's commit with reason `requirement_changed` |
| `C` | output that begins `Landed 001-alpha-orders as ` |

#### Scenario: Sync stop tail from the config
- **WHEN** `land` runs with the query `1` on a land repository holding the worktree change `001-alpha-orders`, whose archived folder holds the fixture change's files with `proposal.md` holding `---\ntitle: A\nverify: echo one; echo two; echo three; exit 1\n---\n## Verify\n\nx\n`, after `main` gained a commit that adds `other.txt`, and whose `osq.toml` also holds `cardOutputLines = 2` under `[limits]`
- **THEN** it gives a `Failed` error for the command `land` whose message ends with `:\ntwo\nthree`, written with `\n` escapes

### Requirement: Sync command
`sync <id>` SHALL take the default branch into a change's branch without
landing it, as TypeScript's `syncChange` does for a change in an osq
worktree, failing with the first message in this order and writing nothing
before step 8:

1. It SHALL read the root's settings as "Land settings" says, and fail
   with `osq sync needs vcs.enabled and git` when `vcs.enabled` is false
   or `GitVcs` at the root gives no repository `root`.
2. The worktree changes are those "Land lookup" defines. The change SHALL
   be the first worktree change matching the query, as "Land lookup"
   matches, whose worktree holds `openspec/changes/archive/<folder>`; its
   change folder is that archived folder. With none, it SHALL be the first
   matching worktree change whose worktree holds an entry
   `openspec/changes/<folder>/.run/approved`, of any kind, as TypeScript's
   `holdsChange` finds one; its change folder is the active folder
   `openspec/changes/<folder>`. With neither, `sync` SHALL fail with `No
   change "<query>" runs in an osq worktree`, with the query as given.
3. It SHALL read rust-storage `read_watch_state` of the root and the
   folder the `HOME` environment variable names, or the empty path when it
   is unset. When it gives a service record, or else a watcher record, it
   SHALL fail with `a watcher runs for this project (pid <pid>); it syncs
   <folder> before the change's next attempt, or stop it and run osq sync
   <query> again`, with that record's pid and the query as given.
4. When rust-storage `read_now_facts` of the change folder in the worktree
   gives a task that is `running` and neither `regressed`, `done` nor
   `dead`, it SHALL fail with `<folder> has a task running; run osq sync
   <query> after it ends`, with the query as given.
5. When rust-storage `read_land_facts` of the change folder in the
   worktree gives a `stacked_on` that is not empty, it SHALL fail with
   `<folder> is stacked on <names joined by ", ">; Rust sync does not sync
   stacked changes yet`.
6. It SHALL read `status` with a `GitVcs` at the worktree's path built as
   "Land git limits" says. Each entry's `path`, and its `from` when it has
   one, counts unless it is `<change>/tasks.md` or starts with
   `<change>/.run/`, where `<change>` is the change folder's path relative
   to the worktree. When any path counts, it SHALL fail with `<worktree>
   has uncommitted changes: <the counted paths, without repeats, in byte
   order, joined by ", ">; commit or discard them first`, where
   `<worktree>` is the worktree's path as `worktree_list` gives it.
7. The default branch SHALL be the one "Land settings" names.
8. For an archived change it SHALL run "Land sync", with "Land sync
   verify" in its step 5, on the worktree exactly as `land` runs it, except
   that no stop SHALL write the record "Land stop record" names: a stop
   undoes its own writes as "Land sync" says and fails `sync` with the
   stop's message. For an active change it SHALL run "Active sync". When
   the sync writes nothing because the default branch is an ancestor of the
   worktree's HEAD, the output SHALL be `osq/<folder> already has <default
   branch>` and a newline; when it commits, the output SHALL be `Synced
   osq/<folder> with <default branch>` and a newline.

`sync` SHALL never write the checkout, the default branch, or another
worktree, and SHALL not run "Land commit". TypeScript's progress line on
stderr is not part of the output.

A test of a row whose name holds `watcher` runs `sync` in a child test
process whose `HOME` is a scratch folder, as `spawn_home_child` in
`crates/features/show/tests/status_command.rs` runs one, with
`watcher.json` in rust-storage `watch_state_dir` of the checkout and that
folder holding the record the script writes with the child's own pid, and
`<pid>` in the row stands for that pid.

#### Scenario: Sync equals TypeScript's
- **WHEN** a test runs `sync` with each row's `query` of `tests/fixtures/sync-message-golden/sync.json` whose name does not start with `active-`, on a land repository built for the row as `tests/fixtures/sync-message-golden/print-sync-message-goldens.mjs.txt` builds it, with each commit message the script gives
- **THEN** a row with `exit` 0 gives output text equal to its `stdout`, and a row with `exit` 1 gives a `Failed` error for the command `sync` whose message is its `error`; and after the run the full message of `osq/001-alpha-orders`'s tip, as `git log -1 --format=%B` prints it, equals the row's `tip`, the worktree's `git status --porcelain --untracked-files=all` equals its `status`, the archived folder holds `.run/regressed/change.md` exactly when `regressed` is true, and the worktree's `openspec/specs/orders/spec.md` equals the row's `spec` when the row has one; `<wt>` stands for the worktree's path:

| Row | Query | Result |
|---|---|---|
| `clean-001` | `1` | `Synced osq/001-alpha-orders with main\n` |
| `current-001` | `1` | `osq/001-alpha-orders already has main\n` |
| `spec-conflict-001` | `1` | `Synced osq/001-alpha-orders with main\n`, with the merged `orders` spec |
| `code-conflict-001` | `1` | `001-alpha-orders: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them`, with no record |
| `vcs-off-001` | `1` | `osq sync needs vcs.enabled and git` |
| `dirty-001` | `1` | `<wt> has uncommitted changes: notes.txt; commit or discard them first` |
| `run-dirt-001` | `001` | `Synced osq/001-alpha-orders with main\n` |
| `renamed-001` | `1` | `<wt> has uncommitted changes: moved.txt, notes.txt; commit or discard them first` |
| `tasks-dirt-001` | `1` | `Synced osq/001-alpha-orders with main\n` |
| `missing-2` | `2` | `No change "2" runs in an osq worktree` |
| `watcher-archived-001` | `1` | `a watcher runs for this project (pid <pid>); it syncs 001-alpha-orders before the change's next attempt, or stop it and run osq sync 1 again` |

#### Scenario: Sync refusals Rust adds
- **WHEN** `sync` runs with the query `1` on a land repository holding the row's change after `main` gained a commit that writes `other.txt` holding `other\n`
- **THEN** it gives a `Failed` error for the command `sync` with the row's message, and the change's branch tip and worktree status are what they were before `sync` ran:

| Change | Message |
|---|---|
| the fixture change, whose archived folder also holds `.run/stacked-on` holding `000-base sha256:x\n000-more sha256:y\n`, committed | `001-alpha-orders is stacked on 000-base, 000-more; Rust sync does not sync stacked changes yet` |
| `001-alpha-orders`, whose worktree holds it under `openspec/changes/001-alpha-orders` with `proposal.md`, `.run/approved` and `.run/stacked-on` holding `000-base sha256:x\n`, committed, and not under the archive | `001-alpha-orders is stacked on 000-base; Rust sync does not sync stacked changes yet` |
