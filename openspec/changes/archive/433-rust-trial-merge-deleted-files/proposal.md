---
title: A file that only one side deleted no longer counts as a conflict on older git
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

With git older than 2.38, osq's trial merge calls every file that one side
deleted a conflict, even when the other side never touched it. So a landed change
that deletes files stops every change still in progress. On 2026-12-29 432 deleted
13 files on `main`, and the watcher stopped 420 with `sync_conflict`, naming all 13.

A deleted file is a conflict only when the other side changed it.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The fix was tried on a throwaway copy on 2026-12-29 with git 2.34.1. Both tests fail
on the code as it is today and pass on the fixed code, and `cargo mutants` missed
nothing in `trial.rs`.

## Non-goals

- Renames. The older `git merge-tree` does not follow them, so a file that one side renames and the other changes stays a conflict there, although git's own merge may join them.
- The form for git 2.38 and later, which was right already.
- The TypeScript trial merge, which the watcher no longer uses.

## Surface

None

## Decisions

- ADR 022: the fix stays in the vcs kernel crate.
- ADR 023: one small pure function decides whether the side that kept the file changed it.
- ADR 024: the new test carries its `Covers:` line.
- ADR 025: no format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: the pass still records each conflict; it only finds fewer false ones.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: only the kernel reaches git, as before.
- ADR 035: unchanged.

## Assumptions

None

## Contract

The delta below holds the contract.

## Human steps

None

## Delta

- `specs/rust-vcs/spec.md`: MODIFIED Trial merge.
