## MODIFIED Requirements

### Requirement: Land refusals
After the lookup finds the change, and before it reports a landed change
or writes anything, `land` SHALL refuse, writing nothing, in this order,
as TypeScript's `landChange` and `buildSquashMessage` refuse:

- When the change has not landed and, for a folder `<base>` of its land
  facts' `stacked_on`, in order, the branch `osq/<folder>` holds
  `openspec/changes/archive/<base>` and the default branch does not, as
  the vcs kernel's `path_exists` reads them: `<folder> is stacked on
  <base>, which has not landed; land <base> first`, for the first such
  `<base>`. A change stacked on one that has landed, or that was cut from
  the default branch, lands as any other change does, its sync merging the
  bridge rust-sync "Sync bridge" gives.
- When the checkout's HEAD branch is not the default branch: `osq land
  runs on <default branch>; the checkout is on <branch>`, or `the checkout
  is on a detached HEAD` when HEAD names no branch.
- When the change has a worktree and its archived folder there,
  `openspec/changes/archive/<folder>`, holds `.run/regressed/change.md`
  whose frontmatter `reason`, trimmed, is `commit_failed`, as TypeScript's
  `assertLandableWorktree` reads it: `<folder>'s archive commit failed; fix
  the cause, then run osq retry <id> change`, where `<id>` is the folder's
  text before its first `-`, or the whole name without one.
- When the change has a worktree and its `status` lists any entry: `<path>
  has uncommitted changes: <paths joined by ", ">; commit or discard them
  first`, where `<path>` is the worktree's path as `worktree_list` gives it.
- When the change has not landed, its land facts hold an `archived_at`
  and at least one capability, and another worktree change `<other>` that
  has an archived folder has not landed, has `openspec/changes/archive/<other>/.run/approved`
  on the branch `osq/<other>`, as the vcs kernel's `show` reads it, has an
  `archived_at` earlier than this change's, compared as text, and shares
  a capability with this change: `<other> archived before <folder> and
  also writes <shared capabilities joined by ", ">; land it first`, for the
  first such change in worktree order. A change stacked on this change,
  one whose `stacked_on` names this change or names a change that is itself
  stacked on this change, read from the worktree changes' archived
  folders, SHALL not be compared.

Uncommitted changes in the checkout SHALL NOT refuse a land; "Land commit"
stops only for those in files the land writes.

#### Scenario: Refusals before the land
- **WHEN** `land` runs with the query `1` on a land repository holding the fixture change, with the row's state
- **THEN** it gives a `Failed` error for the command `land` with the row's message, where `<wt>` is the fixture change's worktree path, and `main` is at the commit it was at before `land` ran:

| State | Message |
|---|---|
| the fixture change's archived folder also holds `.run/stacked-on` holding `000-base sha256:x\n000-more sha256:y\n`, and its branch also holds `openspec/changes/archive/000-more/proposal.md`, committed | `001-alpha-orders is stacked on 000-more, which has not landed; land 000-more first` |
| the checkout is on a new branch `feature` cut from `main` | `osq land runs on main; the checkout is on feature` |
| the checkout's HEAD is detached at `main` | `osq land runs on main; the checkout is on a detached HEAD` |
| the fixture change's worktree has an untracked `notes.txt` | `<wt> has uncommitted changes: notes.txt; commit or discard them first` |
| the worktree change `002-beta-orders`, whose archived folder holds `specs/orders/spec.md`, `specs/billing/spec.md`, `.run/approved` and an `archived` event at `2026-10-20T12:00:00.000Z` | `002-beta-orders archived before 001-alpha-orders and also writes orders; land it first` |

#### Scenario: Refusals for a landed change
- **WHEN** `land` runs with the query `1` on a land repository holding the fixture change after `main` gained a commit that adds `openspec/changes/archive/001-alpha-orders/proposal.md`, with the row's state
- **THEN** it gives a `Failed` error for the command `land` with the row's message, or the row's output, written with `\n` escapes:

| State | Result |
|---|---|
| the checkout is on a new branch `feature` cut from `main` | `osq land runs on main; the checkout is on feature` |
| the fixture change's worktree has an untracked `notes.txt` | `<wt> has uncommitted changes: notes.txt; commit or discard them first`, where `<wt>` is its worktree path |
| the fixture change's archived folder also holds `.run/stacked-on` holding `000-base sha256:x\n`, committed on its branch | output `001-alpha-orders has already landed; nothing to clean up\n` |

#### Scenario: Earlier changes that do not refuse
- **WHEN** `land` runs with the query `1` on a land repository holding the fixture change and the row's other worktree changes, each with an archived folder whose files the row gives
- **THEN** it lands `001-alpha-orders`: its output begins `Landed 001-alpha-orders as `

| Other changes |
|---|
| `002-beta-orders` holding `specs/billing/spec.md`, `.run/approved` and an `archived` event at `2026-10-20T12:00:00.000Z` |
| `002-beta-orders` holding `specs/orders/spec.md`, `.run/approved` and an `archived` event at `2026-10-20T14:00:00.000Z` |
| `002-beta-orders` holding `specs/orders/spec.md`, `.run/approved` and no `.run/events/change.jsonl` |
| `002-beta-orders` holding `specs/orders/spec.md` and an `archived` event at `2026-10-20T12:00:00.000Z`, with no `.run/approved` |
| `002-beta-orders` holding `specs/orders/spec.md`, `.run/approved` and an `archived` event at `2026-10-20T12:00:00.000Z`, after `main` gained a commit that adds `openspec/changes/archive/002-beta-orders/proposal.md` and the fixture change's branch merged that commit |
| `002-beta-orders` holding `specs/orders/spec.md`, `.run/approved`, an `archived` event at `2026-10-20T12:00:00.000Z` and `.run/stacked-on` holding `001-alpha-orders sha256:x\n` |
| `002-beta-orders` holding `specs/billing/spec.md`, `.run/approved`, an `archived` event at `2026-10-20T14:00:00.000Z` and `.run/stacked-on` holding `001-alpha-orders sha256:x\n`, and `003-gamma-orders` holding `specs/orders/spec.md`, `.run/approved`, an `archived` event at `2026-10-20T12:00:00.000Z` and `.run/stacked-on` holding `002-beta-orders sha256:y\n` |
| `002-beta-orders` holding `specs/orders/spec.md`, `.run/approved` and an `archived` event at `2026-10-20T12:00:00.000Z`, with the fixture change's `.run/events/change.jsonl` removed on its branch |

#### Scenario: Land on a failed archive commit
- **WHEN** `land` runs with the query `1` on a land repository holding the fixture change whose archived folder in its worktree also holds, uncommitted, `.run/regressed/change.md` holding the row's text
- **THEN** it gives a `Failed` error for the command `land` with the row's message, where `<wt>` is the fixture change's worktree path, `main` is at the commit it was at before `land` ran, and the worktree's files and `git status --porcelain` are as they were before:

| Marker | Message |
|---|---|
| `---\nreason: commit_failed\n---\nrefused by hook\n` | `001-alpha-orders's archive commit failed; fix the cause, then run osq retry 001 change` |
| `---\nreason:  commit_failed \n---\n` | `001-alpha-orders's archive commit failed; fix the cause, then run osq retry 001 change` |
| `---\nreason: sync_conflict\n---\nconflict\n` | `<wt> has uncommitted changes: openspec/changes/archive/001-alpha-orders/.run/regressed/change.md; commit or discard them first` |

#### Scenario: Three-change stack lands in order
- **WHEN** a test builds a land repository whose `main` holds `src/one.txt` with `one\n`, cuts `osq/001-a` from `main`, `osq/002-b` from `osq/001-a`'s tip and `osq/003-c` from `osq/002-b`'s tip, each in its worktree with a commit that writes the line `a\n`, `b\n` or `c\n` to `src/one.txt` and a commit archiving its change, `002-b` and `003-c` with `.run/stacked-on` naming the change below them, and runs `land` with `1`, `2` and `3` in that order
- **THEN** each land succeeds, `src/one.txt` on `main` holds `c\n`, `main` gained exactly three commits, each with one parent, and the sync commit on `osq/002-b` has as its second parent a commit whose subject is `osq: 002 bridge main`

#### Scenario: Stack landed out of order
- **WHEN** a test builds the repository of "Three-change stack lands in order" and runs `land` with `2` before `1` has landed
- **THEN** it fails with `002-b is stacked on 001-a, which has not landed; land 001-a first`, and `main` is at the commit it was at before

### Requirement: Sync command
`sync <id>` SHALL take the default branch into a change's branch without
landing it, as TypeScript's `syncChange` does for a change in an osq
worktree, failing with the first message in this order and writing nothing
before step 7:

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
5. It SHALL read `status` with a `GitVcs` at the worktree's path built as
   "Land git limits" says. Each entry's `path`, and its `from` when it has
   one, counts unless it is `<change>/tasks.md` or starts with
   `<change>/.run/`, where `<change>` is the change folder's path relative
   to the worktree. When any path counts, it SHALL fail with `<worktree>
   has uncommitted changes: <the counted paths, without repeats, in byte
   order, joined by ", ">; commit or discard them first`, where
   `<worktree>` is the worktree's path as `worktree_list` gives it.
6. The default branch SHALL be the one "Land settings" names.
7. For an archived change it SHALL run "Land sync", with "Land sync
   verify" in its step 5, on the worktree exactly as `land` runs it, except
   that no stop SHALL write the record "Land stop record" names: a stop
   undoes its own writes as "Land sync" says and fails `sync` with the
   stop's message. For an active change it SHALL run "Active sync". When
   the sync writes nothing because the default branch is an ancestor of the
   worktree's HEAD, the output SHALL be `osq/<folder> already has <default
   branch>` and a newline; when it commits, the output SHALL be `Synced
   osq/<folder> with <default branch>` and a newline.

A change stacked on another syncs as any other change does, its sync
merging the bridge rust-sync "Sync bridge" gives.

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
- **THEN** it syncs as for any other change: its output is `Synced osq/001-alpha-orders with main` and a newline, and the branch's tip is a sync commit whose second parent is `main`'s tip:

| Change |
|---|
| the fixture change, whose archived folder also holds `.run/stacked-on` holding `000-base sha256:x\n000-more sha256:y\n`, committed |

### Requirement: Message command
`message <id>` SHALL print the message "Land message" builds for an
archived change in an osq worktree, as TypeScript's `messageCommand`
prints it on stdout, and write nothing and run no git write. It SHALL fail
with the first message in this order:

1. It SHALL read the root's settings as "Land settings" says, and fail
   with `osq message needs vcs.enabled and git` when `vcs.enabled` is
   false or `GitVcs` at the root gives no repository `root`.
2. Among the worktree changes "Land lookup" defines that match the query,
   as "Land lookup" matches, it SHALL fail with `<folder> has not archived
   on osq/<folder>` for the first whose worktree holds
   `openspec/changes/<folder>`. Otherwise the change SHALL be the first
   whose worktree holds `openspec/changes/archive/<folder>`, and with none
   it SHALL fail with `No archived change "<query>" in an osq worktree`,
   with the query as given.

A change stacked on another gets its message as any other change does.

The output SHALL be the message "Land message" builds from those facts,
with the worktree change's `worktree_list` head as `Osq-Head`. Whether the
change has landed does not matter. TypeScript's `Branch: osq/<folder>`
line on stderr is not part of the output.

#### Scenario: Message equals TypeScript's
- **WHEN** a test runs `message` with each row's `query` of `tests/fixtures/sync-message-golden/message.json`, on a land repository built for the row as `tests/fixtures/sync-message-golden/print-sync-message-goldens.mjs.txt` builds it
- **THEN** a row with `exit` 0 gives output text equal to its `stdout` with `<head>` replaced by the tip `osq/<folder>` had before the run, and a row with `exit` 1 gives a `Failed` error for the command `message` whose message is its `error`; no row changes a branch or the worktree's status:

| Row | Query | Result |
|---|---|---|
| `fixture-001` | `1` | the fixture change's message, equal to `tests/fixtures/land-message.txt` |
| `bare-001` | `001` | `osq: 001 \n\n\n\n\nOsq-Change: 001\nOsq-Head: <head>\n` |
| `vcs-off-001` | `1` | `osq message needs vcs.enabled and git` |
| `active-001` | `1` | `001-alpha-orders has not archived on osq/001-alpha-orders` |
| `missing-2` | `2` | `No archived change "2" in an osq worktree` |

#### Scenario: Message for a stacked change
- **WHEN** `message` runs with the query `1` on a land repository holding the fixture change, whose archived folder also holds `.run/stacked-on` holding `000-base sha256:x\n`, committed
- **THEN** its output text is the bytes of `tests/fixtures/land-message.txt` with `<head>` replaced by the tip `osq/001-alpha-orders` had before the run, as for the change without `.run/stacked-on`
