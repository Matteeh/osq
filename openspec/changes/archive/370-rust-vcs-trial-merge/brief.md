---
queue_item: rust-vcs-trial-merge
queue_hash: sha256:dec2bbcbeec7c0bfa0caf34e4853c9548dd22ef8b2f8ec308b5c212906d78d77
planner: null
date: 2026-11-03
---

### Goal

The loop finds conflicts by a trial merge each pass (ADR 031, `trial-merge-each-cycle`). Rust needs the vcs port for it first, so the loop and the run gate can call it.

### Context

As of 2026-10-26:

- 354 (TypeScript, planned) adds `commitOf(ref)` and `trialMerge(ours, theirs)` to the `Vcs` port in `src/core/vcs/git-vcs-trial.ts`, with `git merge-tree --write-tree --name-only` on git 2.38 or later and the older three-argument form otherwise, and a doctor suffix naming the form. Its version-control delta spec holds the scenarios.
- The Rust vcs kernel (`crates/kernel/vcs`) has `GitVcs` with timeouts (257) and the `Vcs` trait.

### Requirements

- The Rust vcs port gains a commit lookup and a trial merge that returns clean or the conflicted paths, in both git forms, writing no branch, index or worktree.
- The form is chosen from `git --version`, read at most once per `GitVcs`.
- Rust `osq doctor`'s git line names the form, as 354 has TypeScript name it.
- Tests prove clean, conflicted, removed-on-one-side, both forms (a fake git for the newer one), and that HEAD, index, status and branch tips are unchanged.

### Non-goals

- Running trial merges in run or the loop.
- Which conflicts count; the caller decides.
