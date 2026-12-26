---
queue_item: rust-refused-commit-hides-edit
queue_hash: sha256:a9b548f6420ca8ab189b94bb1db0c44d1bfa499b939ee0d4c5cc23f6063abebb
planner: null
date: 2026-12-23
---

### Goal

When git refuses a commit, osq writes the old index file back. That gives the index a new modification time, and git can then take an edited file for an unchanged one. The edit is still on disk, but `git status` does not show it and a later commit leaves it out.

### Context

This is why the `osq-feature-manual` test `manual_keep_equals_typescripts` fails now and then. The logs of 386, 397 and 404 all show the `commit-fails` case missing ` M src/app.ts`, and 407 task 2 reported the same test. Nothing is wrong with the test.

git compares a file's size and its times in whole seconds with what the index recorded. It reads the content only when the index file is not newer than the file. The test edits `app = 1` to `app = 2`, the same size, within a second of the commit. When the restored index lands in the next second, git trusts the old entry. Shown by hand on 2026-12-23 with an index, a file and an edit all in one second: writing the index bytes back gives an empty status, and putting the index's modification time back too gives ` M a`.

The code is `keep_index` and `restore_index` in `crates/kernel/vcs/src/git/write.rs`, under rust-vcs "Refused commit restores the index". TypeScript's `src/core/vcs/git-vcs-commit.ts` does the same.

### Requirements

- After a refused commit the index file has the bytes and the modification time it had before the call.
- A test proves it without waiting for the clock: it sets the file's and the index's times to one fixed second, turns `core.trustctime` off in its own repository, and checks that status still names the edit.
- The manual feature's tests and goldens stay unchanged.

### Non-goals

- The same fix in TypeScript.
