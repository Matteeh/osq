---
title: Rust osq archive merges the default branch before it archives a worktree change
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-sync, rust-storage, rust-vcs, rust-config, rust-run, watcher-and-harness]
---
## Goal

A change archived on a stale branch merges its spec deltas over living specs
the default branch has since changed, and the conflict shows up only at
land. The TypeScript watcher syncs before it archives ("Watcher sync"). Rust
`osq archive` should too: for a worktree change, after its gates pass and
before it merges any delta, it takes the default branch in through the sync
kernel, reads the change again after a merge, and on a stop records a halt
in the change folder and archives nothing.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The archive feature's new
`archive_sync.rs` proves each row of rust-archive "Archive sync" in scratch
repositories, and the existing goldens prove an archive whose default branch
has not moved writes exactly what it wrote before.

## Non-goals

- Syncing before a task; `rust-run-sync-before-spawn` does that.
- A worktree branch and cleanliness check before archive.
- Progress lines while the sync runs.
- TypeScript's watcher and archiver.

## Surface

- Changed: Rust `osq archive` on a worktree change commits `osq: <id> sync <default branch>` on the change's branch when the default branch moved, and on a sync stop fails with the stop's message and leaves a `sync_conflict`, `requirement_changed`, `sync_verify_red` or `sync_failed` halt in the change folder.

## Decisions

- ADR 003: the sync commit is osq's own write through the sync kernel.
- ADR 022: the archive feature calls the sync kernel, as land and approve do, and reads stacked-on folders through rust-storage `read_land_facts`; it calls no other feature.
- ADR 023: the sync step is one small named function in its own module, called from the orchestrator.
- ADR 024: the new behaviour is tagged `Implements: rust-archive/archive-sync`, and each test names its `Covers:` scenario.
- ADR 025: the halt marker and `regressed` event keep TypeScript's format.
- ADR 026: the merge after the sync is the specs kernel's `merge_change` over the synced living specs, as today.
- ADR 027: no scheduling changes.
- ADR 028: `archive` keeps its command shape and error type.
- ADR 029: no new config key.
- ADR 030: no reaction; the sync is a gate inside the archive step.
- ADR 031: the sync is a gate in the archive feature, not loop code.

## Assumptions

- `archive` fails with the stop's own message, which says what to do (such as `run osq plan <id>`), rather than run's `spec <id> halted (<reason>)`; TypeScript's watcher only logs the halt.
- The stacked check is the one 360 gives `run`: `.run/stacked-on` folders the default branch does not hold under `openspec/changes/archive/`.
- 357, which is running, scopes `crates/features/archive/src/**`, so approving this change stacks it on 357 or waits for it to land.
- The existing worktree tests cut the branch from `main`'s tip and never move `main`, so their syncs merge nothing and their goldens stay as they are.

## Contract

The delta below holds the contract: rust-archive "Archive sync" (added).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-archive/spec.md`: ADDED "Archive sync".

One task; no file is shared.
