---
title: The loop kernel tells a reader which changes a file event belongs to
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [web-inspection, rust-storage, rust-vcs]
---
## Goal

An open dashboard has to hear that something changed, and which changes it was.
Only the loop kernel may watch files (ADR 032), and its wake signal carries no data
on purpose. This change adds a second reader of file events there: it gathers them
for a moment, turns their paths into change ids, and follows the worktrees as changes
start and end. The Rust server will send what it gives as `/api/events` (ADR 034
section 8).

This is the half of the queue item `rust-server-events` that needs no server, so it
can run before 420 lands. The other half is a route and a setting.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

A prototype of this plan passed it: exit 0, and of 56 mutants 44 were caught, 12 did
not compile and none was missed.

## Non-goals

- `/api/events`, `serve.eventDebounceMs` and anything else in the server.
- What wakes the loop.

## Surface

None

## Decisions

- ADR 022: the news is in the loop kernel, and no feature or app is named.
- ADR 023: one file per concern below `news/`.
- ADR 024: each public item names its `Implements:`, and each new test its `Covers:`.
- ADR 025: no file format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature method is added.
- ADR 029: no config key is added; the caller gives the two times.
- ADR 030: unchanged. The news is not an event and is never stored.
- ADR 031: unchanged. No lock is taken.
- ADR 032: `notify` stays in this crate, and the wake signal stays without data.
- ADR 033: unchanged.
- ADR 034: this is the watcher of section 8. An empty item means anything.
- ADR 035: storage still says where changes are; the news only watches those folders.

## Assumptions

- Where TypeScript sends the ids and then an empty list when a worktree appeared, this gives the empty list alone. A browser reads everything again on it, so nothing is lost.
- TypeScript also tells of writes to osq's own bookkeeping and to the output files of a running task. No document shows those, so this leaves them out.

## Contract

The delta below holds the contract.

## Human steps

None

## Delta

- `specs/rust-loop/spec.md`: ADDED Change news.
