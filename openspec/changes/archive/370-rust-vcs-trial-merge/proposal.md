---
title: The Rust vcs kernel trial-merges two commits without writing
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [version-control, rust-loop, rust-run]
---
## Goal

The loop finds conflicts by a trial merge each pass (ADR 031 section 4), as
the TypeScript watcher does since 354. Rust needs the vcs port for it
first, so the loop's pass skeleton and the run gate can call it. The Rust
vcs port gains a commit lookup and a trial merge in both git forms, writing
nothing, and Rust `osq doctor`'s git line names the form, as TypeScript's
does.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints, every Rust test and the mutation check on the lines this change
touches. Its tests merge real scratch repositories with the system git and
drive both forms through a committed fake git.

## Non-goals

- Running trial merges in run or the loop; rust-loop-pass-skeleton does that.
- Which conflicts count; the caller decides, as TypeScript's `findTrialConflict` does.

## Surface

- Changed: Rust `osq doctor`'s `[ok] git:` line ends `; trial merges use git merge-tree --write-tree` or `; trial merges use the older git merge-tree form`, as TypeScript's does.

## Decisions

- ADR 003: the trial merge only reads; neither form writes a branch, ref, index or worktree, and tests prove it.
- ADR 022: the port lives in the vcs kernel; doctor reads the form through the kernel's public function, and no feature calls another.
- ADR 023: the form choice and the two output parsers are small pure functions apart from the one that runs git.
- ADR 024: each new public item carries `Implements:` tags, and each test names its scenario.
- ADR 025: no file formats change.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: doctor's command shape is unchanged.
- ADR 029: git's timeouts come from the `GitVcs` as for every other read.
- ADR 030: no feature events change.
- ADR 031: this is the port section 4's housekeeping step will call.
- ADR 032: the trial merge is a synchronous child process in git's own process group, as every git call is since 364.

## Assumptions

- Only `GitVcs` implements `Vcs`, so adding two trait methods touches no other crate.
- This machine's git is 2.34.1, so the scratch-repository rows exercise the older form here, and the fake git covers both forms, so the write-tree parser is proven on any machine; the parsers follow TypeScript's `git-vcs-trial.ts` line by line.

## Contract

The deltas below hold the contract: rust-vcs "Trial merge", and the git line
in rust-doctor "Doctor git checks" with the `<git>` placeholder of the two
doctor scenarios that use it.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-vcs/spec.md`: ADDED "Trial merge".
- `specs/rust-doctor/spec.md`: MODIFIED "Doctor pi checks", "Doctor change checks" and "Doctor git checks"; only the `<git>` placeholder text and case 4 of the git line change.

No two tasks share a file.
