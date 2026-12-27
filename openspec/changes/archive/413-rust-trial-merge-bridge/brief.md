---
queue_item: rust-trial-merge-bridge
queue_hash: sha256:040ea710556649cc265fcfa5ff5a6894916c4a5b9dcf1e3a1fb1904eafe6ab5d
planner: null
date: 2026-12-27
---

### Goal

A change that was built on another one stops with a false conflict when the other lands while it runs. The human then has to edit the plan and approve it again.

### Context

On 2026-12-23, 407 ran on top of 406. 406 landed, and before 407's task 5 the watcher stopped 407 with `sync_conflict` at `crates/features/run/src/feature/start.rs`. Main held exactly 406's version of that file. A land is one new commit, so git does not know that main already holds 406's work, and a plain merge sees 406's lines on both sides. The real sync solves this with rust-sync `sync_bridge`, which merges a commit that has the landed branch as a parent. With that commit the merge of 407 was clean.

Three places merge with the plain default branch instead: TypeScript's `findTrialConflict` in `src/core/vcs/trial-merge.ts`, and in Rust `find_conflicts` in `crates/kernel/loop/src/pass_input.rs` and `crates/features/retry/src/retry/conflict.rs`. A trial merge between two changes has the same problem when both were built on a change that has landed since.

### Requirements

- Every trial merge in Rust with the default branch merges what the sync would merge, so a landed dependency's own lines never conflict.
- Edits on the default branch that really conflict with the change still count.
- A trial merge moves no branch and changes no working tree.
- The plan says whether TypeScript needs the fix as well, given how close the switch is.

### Non-goals

- Changing how a land or a sync merges.
