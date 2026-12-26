---
title: "ADR 035 decides how osq's own state moves from files in git to a database"
depends_on: ["409"]
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-storage, rust-loop, rust-config, rust-specs, cli-foundation, watcher-and-harness, spec-lint-and-approve]
---
## Goal

osq keeps its events, markers, results and old plans as files committed to the
project's git repository. That does not scale, and ADR 034 left the move to a
database to an ADR of its own. This change accepts that ADR, 035, before any
code is written for it. It decides:

- SQLite, one file per project, outside the clone;
- what moves (events, markers, results, approved and archived plans) and what
  stays in git (code, living specs, decisions, config and the queue);
- plan files as working copies that people and agents still edit;
- the event log as the record, with state updated in the same transaction;
- the order of the move: storage door, export, database, import, cut-over, so
  the way back exists before the way forward;
- backups, now that a push no longer saves osq's history;
- teams sharing through a server, and which parts of earlier ADRs it replaces.

The ADR text is written in this change folder as
`adr/035-rust-state-database.md`, so the human reviews the decision itself at
approve. The task copies it into `decisions/`, links it from the index and adds
its row to the Rust ADR test.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test, corpus
tests included. The specs kernel's live decisions corpus and the link gates
corpus read `decisions/`, so they prove ADR 035 parses, validates and leaves no
broken link. The `check` runs `tests/rust-adrs.test.ts`, which proves ADR 035
is accepted for group `rust`, names its check, and is linked from the index
exactly once.

## Non-goals

- Any code, dependency, stored format or config key. Later items add them.
- Moving anything out of git now. Files stay the truth until a project's import
  has passed.
- Postgres, or several machines writing one project's state.
- Changing the text of the ADRs it partly replaces.

## Surface

- Added: ADR 035, osq's state in a database (`decisions/035-rust-state-database.md`), and its line in `decisions/README.md`.

## Decisions

- ADR 022: the new ADR replaces its section 4, files as the truth, from a project's cut-over on. The layers stay.
- ADR 023: no Rust code changes.
- ADR 024: the new ADR applies to `group:rust` and names `tests/rust-adrs.test.ts` in its `checks`; its Enforcement section names the item that will enforce each other rule.
- ADR 025: no stored format changes here. The event format and approval hash live on inside the database, and today's layout becomes the export format.
- ADR 026: the specs kernel's decision corpus validates the new ADR in Rust, and living specs stay files.
- ADR 027: scheduling does not change.
- ADR 028: the Feature trait does not change.
- ADR 029: the backup keys go in `osq.toml` with the item that adds them.
- ADR 030: delivery stays at least once; a reader's place becomes an event number after the cut-over.
- ADR 031: one writer per change stays; the lock becomes a row after the cut-over.
- ADR 032: the loop still wakes on a file, and nothing below the server becomes async.
- ADR 033: autopilot does not change.
- ADR 034: this is the ADR its section 4 promised, and it rests on the storage door that section sets up.

## Assumptions

- Approving this change accepts ADR 035 as written in `adr/035-rust-state-database.md`. Edit that file before approving if any decision should read differently.
- The human decided that osq's own state leaves git for a database, that code stays in git, that the server comes first and that local use stays supported.
- These choices are the planner's, so read them first: SQLite before Postgres; the file under `~/.osq/projects/`; a project id in `osq.toml`; one clone at a time owning the state; the queue staying a file; archived plans moving too; the backup defaults; and no syncing between two machines without a server.
- The largest loss: pushing no longer backs up osq's history. Someone who works alone and sets no `backupDir` has it on one disk. ADR 035 answers with automatic backups and a doctor warning.
- Sizes and file counts were measured in this repository on 2026-12-23, and the read model timing is the one ADR 034 uses.
- Of the items the Enforcement table names, only `rust-storage-door` is queued. `rust-state-export`, `rust-state-database`, `rust-state-import` and `rust-state-cutover` are not.
- ADR 035's `checks` names only `tests/rust-adrs.test.ts`, because a check file must exist when the ADR is accepted.
- Once ADR 035 is in `decisions/`, every Rust change's lint asks for an `ADR 035:` line under Decisions, also for changes planned before it.

## Contract

The delta below holds the contract: rust-core "Rust rebuild decisions" with
the ADR 035 row.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 035 and its row, scenarios kept).

The change folder holds `adr/035-rust-state-database.md`, which task 1 copies
byte for byte. No file is shared between tasks.
