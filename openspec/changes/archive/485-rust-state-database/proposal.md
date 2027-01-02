---
title: A project can keep its state in a database
depends_on: ["484"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A project whose `osq.toml` names a database keeps what osq records about its
changes in SQLite, and every reader and writer of that state answers as with
files. This is step 3 of ADR 035 section 6. No project uses it yet: no command
makes a database, and commits come in the next change.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-31. Clippy is clean and
all 2,071 tests of the workspace pass, 15 of them new. Of 179 mutants, 9 were
missed at first, and the tests the tasks ask for now catch them.

## Non-goals

- Commits. With a database, a commit that only carries state has nothing to commit, which the next change handles.
- A command that moves a project, and backups.
- Speed. Reads cost what they cost with files until the tables of the read model are kept current.

## Surface

`osq.toml` accepts `[state] database`. No help or document names it until a command makes one.

## Decisions

- ADR 003: nothing changes for a project of files, and one with a database is allowed by ADR 035.
- ADR 006: nothing here asks a model.
- ADR 007: the database lies outside every worktree.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the door is in the storage kernel, which features and kernels may use.
- ADR 017: no language is touched.
- ADR 022: crates depend on the storage kernel, as before.
- ADR 023: the calls are methods on the type that already names a change.
- ADR 024: no link rule changes.
- ADR 025: the event line and every text are stored byte for byte.
- ADR 026: `osq.toml` is parsed with the `toml` crate the config kernel uses.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: `[state]` is one more table, with no default that changes a project.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: a write touches a small file, and the poll still covers a lost wake-up.
- ADR 033: autopilot keeps its rules.
- ADR 034: only the storage kernel holds SQL.
- ADR 035: section 6 step 3, with tests on both ways to keep state.

## Assumptions

- ADR 035 section 5 speaks of a place in the log as an event number, and of texts stored by hash. Here a place stays a byte offset, so a cursor means the same with files and with a database, and a text is stored as it is. The ADR gets a note when a project moves.
- Plan files stay in git for now, which ADR 035 section 2 moves later.
- A test needs a home folder of its own for a database, so it runs itself again with another `HOME`, as `crates/features/land/tests/active_sync.rs` does.

## Contract

The exact text is in the 3 delta specs.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: the setting.
- `specs/rust-storage/spec.md`: the database behind the module that opens state, the check, the import and the files that wake.
- `specs/rust-loop/spec.md`: the check before a command, and waking on a write.

Tasks 2 and 3 share `files.rs` and `lib.rs` of storage, and run one after the other.
