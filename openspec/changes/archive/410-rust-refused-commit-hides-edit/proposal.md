---
title: A refused commit never hides an edit from git
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-manual, version-control]
---
## Goal

When git refuses a commit, osq writes the old index file back. The file then
has a new modification time, and git can take an edited file for an unchanged
one. The edit is still on disk, but `git status` does not show it, and a later
commit leaves it out.

git compares a file's size and its times, in whole seconds, with what the
index recorded. It reads the content only when the index file is not newer
than that recorded time. An edit that keeps the size, made in the same second
as the last commit, is therefore found only while the index keeps its old
time.

This also makes the `osq-feature-manual` test `manual_keep_equals_typescripts`
fail now and then: 386, 397 and 404 each lost a verify run to its
`commit-fails` case.

After this change a refused commit puts the index file's time back along with
its bytes.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. The new test sets
the times itself, so it proves the fix without waiting for the clock.

## Non-goals

- The same fix in TypeScript, which the switch replaces.
- Changing the manual feature, its tests or its goldens.
- Other writes to the index, which git makes itself.

## Surface

None

## Decisions

- ADR 022: the fix stays in the vcs kernel, the only place that writes the index file.
- ADR 023: keeping and restoring the index stay small private functions in `git/write.rs`.
- ADR 024: the new test names its `Covers:`.
- ADR 025: no stored format changes. The index is git's own file.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added.
- ADR 030: no reaction is added.
- ADR 031: unchanged. The loop does not commit differently.
- ADR 032: no process or thread is added.
- ADR 033: unchanged.
- ADR 034: no server work. The fix is in a kernel crate, the layer that reaches git.

## Assumptions

- A time that cannot be put back is passed over in silence, as a failed write of the bytes is today, so the caller still gets git's own error.
- Checked by hand on 2026-12-23 in a scratch copy: the new test fails on today's code with an empty status, passes with the time put back, and the vcs and manual tests pass with it.

## Contract

The delta below holds the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-vcs/spec.md`: MODIFIED "Commit writes": a refused commit keeps the index file's time. Its scenarios are kept and "Refused commit keeps the index's time" is added.

There is one task, so no file is shared.
