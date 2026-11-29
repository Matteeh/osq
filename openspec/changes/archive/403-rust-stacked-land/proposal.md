---
title: "Rust land, sync and message handle stacked changes"
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [version-control, rust-vcs, rust-loop, rust-storage]
---
## Goal

Rust `land`, `sync` and `message` refuse any change with
`.run/stacked-on`: "Rust land does not land stacked changes yet".
TypeScript lands stacks with a bridge commit (change 165): when a landed
change's tip shares history with the change being synced, the sync merges
a commit that holds the default branch's tree and has that tip as an extra
parent. Git then takes the landed tip as the merge base, so only the
change's own edits can conflict. The default branch stays one
single-parent commit per change.

This change:

- adds `sync_bridge` to the sync kernel and merges it wherever a sync
  merges the default branch, so `land` and `sync` both use it;
- drops the three refusals;
- replaces the land refusal with a narrower one. `land` refuses only while
  the change's branch still holds the archive of a `stacked_on` base that
  has not landed, because landing it first would squash the base's work
  into this change's commit.

The land schedule already lands a stack in order: rust-loop "Land
candidates" makes a change wait on every `stacked_on` folder that has not
landed.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests build stacks in scratch git repositories and land them through the
land feature.

## Non-goals

- Cutting stacked approvals. That is `rust-stacked-cut`.
- A stack whose base was rejected after the cut still waits in the land schedule, since "Land candidates" waits on every `stacked_on` folder. That is unchanged here.

## Surface

- Removed: the refusals `Rust land does not land stacked changes yet`, `Rust sync does not sync stacked changes yet` and `Rust message does not build stacked changes' messages yet`.
- Added: the land refusal `<folder> is stacked on <base>, which has not landed; land <base> first`.
- Added: the bridge commit `osq: <id> bridge <default branch>` in Rust syncs.

## Decisions

- ADR 003: main stays linear. The bridge is only a parent of the sync commit on the change's branch, no ref names it, and the land commit keeps one parent.
- ADR 022: the bridge lives in the sync kernel, which `land` and `sync` both call.
- ADR 023: `sync_bridge` is one small function over the vcs port.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: the bridge's message and trailer are TypeScript's.
- ADR 026: unchanged; no OpenSpec CLI runs.
- ADR 027: unchanged.
- ADR 028: no new command or flag.
- ADR 029: the author is `vcs.author`, as for every osq commit.
- ADR 030: no new event.
- ADR 031: the land schedule is unchanged; it already waits on stacked bases.
- ADR 032: unchanged.
- ADR 033: unchanged.

## Assumptions

- The new refusal departs from TypeScript, which lets `osq land` squash a stacked change before its base. Rust refuses it until the base lands, since nothing could land the base cleanly afterwards.
- This change runs after 402. Both write in Rust, but they share no file, so the watcher may run them side by side.

## Contract

The deltas below hold the contract:

- rust-sync: the bridge.
- rust-land: the three commands without the stacked refusals, and the new land refusal.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-sync/spec.md`: ADDED "Sync bridge".
- `specs/rust-land/spec.md`: MODIFIED "Land refusals" (its scenarios are kept, its stacked row changes, and "Three-change stack lands in order" and "Stack landed out of order" are added), "Sync command" and "Message command" (their scenarios are kept, with the stacked rows now syncing and printing the message).

No file is shared between tasks.
