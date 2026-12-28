---
title: Rust osq records an archive and keeps its own bookkeeping out of git
depends_on: ["415"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core, rust-storage, rust-retry, rust-vcs]
---
## Goal

A trial of Rust osq on a copy of this project, on 2026-12-28, showed two
problems with how it archives a change:

1. It never says that the change was archived. osq's own corpus tests expect
   that event, so after the first archive by Rust osq the verify of every later
   change fails. The inbox's "Landed since last look" stays empty too.
2. It commits its own lock, cursors and temporary files with the change. When
   one of them disappears while git adds the files, the archive commit fails.
   In the trial that happened both times.

After this change the archive writes the event TypeScript writes, in the same
commit as the archive, and git no longer sees osq's bookkeeping.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

## Non-goals

- Moving osq's state out of the change folder, which ADR 035 covers.
- Removing bookkeeping files that earlier commits hold. They leave git when their change archives.
- A crash between the archive's move and its commit, which leaves the archive uncommitted as today.
- The TypeScript osq, which writes the event already and none of these files.

## Surface

None

## Decisions

- ADR 022: the archive feature writes its own event, and the loop kernel, which owns the lock and the cursors, keeps them out of git.
- ADR 023: each part is one small private function next to the code it serves.
- ADR 024: each new test names its `Covers:`.
- ADR 025: the event is the one TypeScript writes and rust-core reads today; no stored format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added.
- ADR 030: a cursor stays a durable file of the machine that delivers. A copy without it starts from the first event, and handlers are safe to rerun.
- ADR 031: `.run/delivery.lock` keeps its place and its meaning.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: no server work.
- ADR 035: these files leave git now and move to the database later.

## Assumptions

- Cursors no longer travel with a branch. On another machine osq reads a running change's events from the start again, which ADR 030 already requires to be safe.
- osq writes a small `.gitignore` into each change's `.run/` folder instead of changing the project's own `.gitignore`. It ignores itself, so it never shows up in git.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-archive/spec.md`: MODIFIED "Archive move" (the event; one scenario added), "Archive parity", "Worktree archive" and "Archive verify" (their comparisons take the event into account).
- `specs/rust-loop/spec.md`: ADDED "Bookkeeping out of git".
- `specs/rust-cli/spec.md`: ADDED "Archive records through the loop"; MODIFIED "Steered approval through the CLI" and "Default-branch approval through the CLI" (the new file is left out of the comparison with TypeScript).

The tasks share no file. Task 3 follows tasks 1 and 2 because its end-to-end
test needs both.

On 2026-12-28 all of this was built in a throwaway clone. Seven existing tests
broke, all of them in the files tasks 1 and 2 may change, and passed after the
edits the tasks describe. The end-to-end test passed in all three cases, and
cargo-mutants missed none of 5 mutants.
