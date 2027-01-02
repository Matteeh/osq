---
status: accepted
applies_to: [group:rust]
rule: osq's state lives in one database per project behind the storage kernel. Code, specs and decisions stay in git, and plan files are working copies.
checks:
  - tests/rust-adrs.test.ts
  - crates/kernel/linter/tests/state_names_corpus.rs
  - crates/kernel/storage/tests/state_database.rs
  - crates/kernel/storage/tests/state_import.rs
  - crates/kernel/storage/tests/state_backup.rs
  - crates/kernel/storage/tests/state_owner.rs
  - crates/kernel/storage/tests/committed_records.rs
  - crates/kernel/vcs/tests/state_outside_git.rs
  - crates/features/export/tests/import_feature.rs
---
# 035. osq's state in a database

Date: 2026-12-23

Amended 2027-01-02 (change 494): the last section says what the first version does, and what is still a goal.

## Status

Accepted by Mathias on approving change 411, rust-database-adr. It is the
decision ADR 034 section 4 promised.

**It takes effect for a project when that project's import has passed**
(section 6). Until then committed files are its only truth, exactly as ADR 003,
022 and 025 say. From then on the database is. There is never a moment with
both.

Scope: this ADR governs every capability in group `rust`, the Rust crates, not
the TypeScript code under `src/`.

## Context

osq keeps everything it knows in files that it commits to the project's git
repository. That made it easy to start, and git gave history, backup and
sharing for free. It does not scale:

- 11,008 of this repository's 15,876 tracked files are archived changes. 6,643
  of them, 198 MB, are osq's own records, of which 171 MB are event logs. The
  proposals, tasks and spec changes are 4,365 files and 16 MB.
- Every change adds to what every clone, every worktree and every search
  carries, for good.
- Facts that belong together, such as an approval and its event, are separate
  files with no transaction around them.
- A question about history reads the whole archive first, which takes 1.3 to
  2.3 seconds for 399 changes.

Most people are expected to use osq through a server. The local version stays
supported, and real use will show what is worth keeping. Where the two want
different things, the server decides the design, within three promises:

1. **osq works fully on one machine**, offline, with no server and no setup.
2. **A plain clone makes sense without osq.** The code, the specs and the
   decisions are all in it.
3. **History is never locked in.** It can be exported at any time, and moved to
   a server without losing anything.

## Decision

### 1. SQLite, one file per project

The database is SQLite, through the `rusqlite` the storage kernel already
bundles. There is nothing to install, start or configure.

Postgres comes when several machines must write the state of one project. It
needs its own ADR, because it is the first time a user has to run something.
What is kept ready for it is that only the storage kernel holds SQL (ADR 034),
that its functions take a project and a change id, and that they return plain
values. No common database layer is built before that second database exists.

### 2. What moves, and what stays in git

| What | Where it lives |
| --- | --- |
| Code | git |
| Living specs, `openspec/specs/` | git |
| Decisions, `decisions/` | git |
| Config: `osq.toml`, `AGENTS.md`, `PLANNER.md`, the OpenSpec schema | git |
| The queue, `openspec/queue.md` | git, as a file people edit |
| Events | database |
| Approvals, done, dead, regressed, pauses, locks and every other marker | database |
| Results, dead patches, validator findings, records of manual edits | database |
| Approved and archived plans: brief, proposal, tasks, spec changes | database |
| Drafts of a plan | files, as working copies (section 4) |
| Verify logs | files next to the database, never in git, as today |

Living specs stay because they describe the code and are reviewed with it, and
because they grow with the product and not with the number of changes: 402
changes have left 38 of them, 2.7 MB. An archived plan is a record of work that
is finished, and it grows with every change, so it moves.

**The reason for a change stays in git too.** A land commit already carries the
change's goal, its verified tasks, the approval's hash, who approved it and the
model (ADR 003). Someone with only a clone can still ask `git log` why a line
is there.

### 3. Where the file is

`~/.osq/projects/<project id>/osq.db`. The id is a random one that the import
or `osq init` writes to `osq.toml`, so it is in every clone.

- The file is outside the clone, so deleting a clone and cloning again does not
  delete the project's history.
- It is outside every worktree, so an agent never has it in front of it. This
  is tidiness and not security: an agent runs as the same user (ADR 007).
- One clone on a machine owns the state at a time, and the database records
  which. A command that would write from another clone refuses and names the
  owner. When the owner's folder is gone, the next clone takes over. A checkout
  next to an osq server on the same machine forwards its commands to the server
  (ADR 014) and does not open the file.

`~/.osq` is no longer only things that can be rebuilt. `~/.osq/projects/` is
the truth and is never cleaned up by osq. Everything else under `~/.osq` keeps
ADR 025's rule.

### 4. People and agents keep working on files

A plan is written, read and edited as a folder,
`openspec/changes/<id>-<slug>/`, with the files it has today. That folder is a
**working copy**:

- A draft is only files. `osq approve` reads it, seals it with the same hash as
  today, and stores the exact text it sealed.
- From approval on, the stored text is the plan. osq writes it into the
  change's worktree for the executor and the planner. An edit there counts only
  when it comes back through `osq approve`, and osq refuses to run a plan whose
  files differ from the sealed text, as today.
- An agent writes `.run/results/<n>.md` as today, and osq reads it in when the
  agent exits.
- osq keeps these folders out of git. A change's branch holds only commits of
  its code and specs, and a land adds no change folder to the default branch.

Reading history needs no files. `osq show`, `osq query`, the dashboard and MCP
answer from the database, and `osq show <id> --files <folder>` writes a change
out for anyone who wants to read it in an editor.

### 5. The event log is the record

- `events` is a table that is only added to. Each row has the project, the
  change, a number that rises by one, and the event's line exactly as ADR 025
  defines it. New events follow ADR 025's rules, so old ones stay readable.
- State such as "task 3 is done" is a table that is updated in the same
  transaction as the event that causes it. It can be thrown away and built
  again from the events, and a test does that. A fact no event says is not
  allowed to exist (ADR 034 section 4).
- The tables `osq query` reads are such tables too. They are current after
  every event, so the separate read model and its rebuild go away.
- A reader's place in the log is an event number, not a byte offset. Delivery
  stays at least once (ADR 030).
- A change's lock is a row with the process that holds it, taken in a
  transaction. A dead holder is recognised as today (ADR 031).
- The loop still wakes on a file: storage touches one small file next to the
  database after each write. The poll still covers a lost wake-up (ADR 032).
- Plan texts and results are stored once per content, by hash.

The program that opens the database brings its tables up to date, in one
transaction and after a backup. A database written by a newer osq is refused
with a message that says so, and is not touched.

### 6. The import, and the way back

The order of work makes the way back exist before the way forward:

1. **Every feature reads and writes state through storage**, one after another
   (`rust-storage-door` and its followers). Nothing changes on disk.
2. **Export.** `osq export <folder>` writes a project's state as plain files in
   today's layout.
3. **The database** is a second way storage can keep state, tested by running
   storage's tests on both.
4. **Import.** `osq import` reads a project's files into a new database.
5. **Cut-over**, project by project, this one first.

An import runs only while no change is approved or running. Drafts are files
either way. It then checks itself, and any difference stops it with nothing
changed:

- exporting the new database gives back every imported file **byte for byte**;
- every table built from the events equals what the files' markers say;
- the counts of changes, tasks and events are printed for the human.

Only after that does osq record in `osq.toml` that the project's state is in
the database, and remove the imported files from the tree, in one ordinary
commit that a human starts. Their past stays in git, because osq never rewrites
history (ADR 003). An old clone therefore does not get smaller, but it stops
growing.

**Going back** is `osq export` into the repository, changes made since the
cut-over included, and removing the setting. It needs no backup and loses
nothing.

The cut-over waits until nothing needs the files any more:

- the TypeScript CLI and server read them, so both must be out of use;
- this repository's corpus tests read the archive, so they first move to a
  fixed copy of it.

### 7. Backup and export

Git no longer backs up osq's history when someone pushes. Two things replace
it:

- **Backups are automatic.** osq copies the database through SQLite's own
  backup, which is safe while it is in use, once a day when something changed
  and before every table upgrade. It keeps a number of them set in config.
  `[state] backupDir` points them at another disk or a synced folder, and
  `osq doctor` warns while they are on the same disk as the database.
- **Export is a plain, documented format**: the layout of ADR 025, which people
  and other tools read without osq. It is the format for leaving osq and for
  moving to a server, and not only for backup.

### 8. Teams share through a server

A project's state has one home: one machine, or one server. A clone no longer
carries it.

- A team points its `osq` at a server, as ADR 014 describes. Everyone then sees
  the same queue, runs and history at the same moment, which a shared git
  branch never gave them.
- Someone without the server still has the code, the specs, the decisions and
  the land commits. They do not see runs or archived plans.
- Moving from a machine to a server is an export and an import into a project
  that has no changes there yet. Two histories are never merged, because their
  change numbers and approvals would collide.

There is no syncing between two machines without a server.

### 9. What this replaces

From a project's cut-over on:

| ADR | Replaced | Still holds |
| --- | --- | --- |
| 003 | That files are the only state. Commits that only carry records, the change folder on the branch, and the folder in the land commit | Agents never run git, history is never rewritten, one land commit per change with its trailers, and only the human's command writes main |
| 022 | Section 4, that files and git are the truth and SQLite is a read model | The layers, and that features never call each other and share only events and storage |
| 025 | Section 1, today's files as the store. Section 5 for `~/.osq/projects/`. Section 6, that a format change is a change in the repository | The event format and its rules, the approval hash, and `osq.toml` |
| 030, 031, 032 | That a cursor counts bytes, that a lock is a file, and that writes to the change folders wake the loop | At-least-once delivery, one writer per change, no async below the server, and file wake-ups with a poll |

ADR 014 holds in full: every command keeps working locally, with no server.

## Enforcement

`tests/rust-adrs.test.ts` proves ADR 035 is accepted for group `rust`, names its
checks and is linked from the index once.

`crates/kernel/linter/tests/state_names_corpus.rs` proves that the number of
files that reach state around storage never grows.

These tests prove what the first version does:

| Rule | Proved by |
| --- | --- |
| Files and database behave the same | `crates/kernel/storage/tests/state_database.rs`, random writes on both |
| A record and its event are written together | the same file |
| A database of another version, or a missing one, is refused | the same file |
| An import gives back every file byte for byte, and a failed one changes nothing | `crates/kernel/storage/tests/state_import.rs` and `crates/features/export/tests/import_feature.rs` |
| A backup of every day that changed something | `crates/kernel/storage/tests/state_backup.rs` |
| One clone on a machine owns the state | `crates/kernel/storage/tests/state_owner.rs` |
| Git gets no state when a database keeps it | `crates/kernel/vcs/tests/state_outside_git.rs` and `crates/kernel/storage/tests/committed_records.rs` |

Not enforced yet. Each adds its tests to this ADR's `checks`:

| Rule | Enforced by |
| --- | --- |
| State equals a fold over the events | the change that builds the state tables (see the amendment) |
| An upgrade of the tables makes a backup first | the change that adds the second table version |
| After the cut-over no osq record is tracked by git | `rust-state-cutover`, a linter gate on tracked files |

## Consequences

- A clone, a worktree and a search hold the product and not osq's paperwork.
- An approval, its event and its state change together or not at all.
- History pages and `osq query` answer from tables that are already current.
- A pull request no longer shows the plan next to the code. The land commit has
  the goal and tasks, and the server's change page has the rest.
- Someone who works alone and never sets `backupDir` has their history on one
  disk. Today a push protects it. This is the largest thing given up, and the
  reason for the doctor warning.
- Two people cannot share osq's state through git. A team needs a server.
- Reading a past plan needs `osq`, or an export.
- Tools that expect OpenSpec's `openspec/changes/archive/` find it only in an
  export.
- Until the cut-over, storage keeps state in two ways, and both need care. That
  period should be short, so no new features go into the file version.

## Rejected

- **Keeping files in git, and only trimming them.** Deleting old event logs
  helps for a while and loses history. Transactions, locks and several machines
  stay out of reach.
- **State in a branch or repository of its own.** It keeps a free backup and
  empties the main branch. It is still git as a database, with a commit and
  possible merge conflict for each write.
- **A SQLite file committed to the repository.** Git cannot merge it, and each
  commit stores it whole.
- **The database inside the clone, or in its `.git` folder.** It would move
  with the clone, but deleting a clone is an everyday act and would delete all
  history without a word.
- **Postgres from the start.** Everyone who tries osq alone would have to run a
  database server first.
- **A hosted or replicated SQLite, such as Turso or LiteFS.** It solves several
  machines before anyone has them, and ties osq to one vendor's client.
- **A key-value store such as `redb`.** Reports, `osq query` and the dashboard
  need questions across changes, which SQL answers.
- **Moving the living specs and decisions as well.** They are reviewed with the
  code, every agent reads them as files, and a clone without them would break
  the second promise.
- **Leaving archived plans as files.** They are only 16 MB, but 4,365 files, and
  they grow with every change. A plan in one place and its results in another
  would also split each change in two.
- **Writing to files and database together for a while.** When the two differ,
  someone has to decide who is right. The byte-for-byte check and the export
  give the same safety without a second truth.
- **Merging two machines' histories.** Change numbers, approvals and locks
  would need rules for every kind of conflict. A server is the simple answer.

## Amendment, 2027-01-02

The first version of the database is built. It is smaller than this decision,
so that each step could be checked against the files. Nothing above is dropped.
Until a later change builds a part, this table says what is true:

| Section | The decision | The first version |
| --- | --- | --- |
| 2, 4 | Approved and archived plans are in the database, and a land adds no change folder | Only what is in `.run/` moves. Proposals, tasks and spec changes stay in git, on the change's branch and in the land commit |
| 3 | The import or `osq init` writes the id to `osq.toml` | `osq import` prints the two lines, and a human adds them |
| 3 | A command that would write from another clone is refused | Every command is refused there, because the two would also show different things |
| 4 | Runs refuse a plan whose files differ from the sealed text | As today, by the hash in the approval |
| 5 | State is a set of tables built from the events | A record is kept as the text its file had, next to the events |
| 5 | The tables `osq query` reads are current after every event | The read model stays, and reads again each change that was written to |
| 5 | A reader's place is an event number | It is still a byte offset. Each event also has its number |
| 5 | A change's lock is a row | It is still a lock on the file `.run/delivery.lock` |
| 5 | Plan texts and results are stored once, by hash | Results are stored as they are |
| 6 | osq sets `osq.toml` and removes the files after an import | A human does both, in one ordinary commit |

So the database alone makes no page faster. That comes with the tables that are
always current. What the first version gives is a git history without osq's
records, and a record and its event that are written together.
