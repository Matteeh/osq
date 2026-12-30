---
title: osq status and the inbox stay fast however large the archive is
depends_on: ["435"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq status` takes over 3 seconds with 428 archived changes, and more for every
change that lands. For each one it starts up to three git processes and reads
all its files again. After this change it lists the landed folders with one git
call and reads one file of each, so it answers in about 0.1 seconds. The inbox
stops reading the whole archive in full too.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code change was tried on a throwaway copy of this repository on 2026-12-29,
with 428 archived changes:

| Command | Before | After |
|---|---|---|
| `osq status` | 3.4 to 3.8 s, 1,183 git processes | 0.08 to 0.10 s, 6 git processes |
| `osq inbox` and the bare `osq` | 2.3 to 2.7 s | 0.23 to 0.25 s |

The text and the JSON were the same but for the seconds a running task had run.
The new count test fails on the old code, with 29 git processes for 12 landed
changes and 9 for 2.

## Non-goals

- Changing what the commands show, but for a damaged landed change (see Surface).
- The speed of `osq land`, `osq archive`, `osq show` or the watcher.
- TypeScript osq.

## Surface

- Changed: `osq status`, `osq inbox` and the bare `osq` answer even when a landed change they do not list has a damaged file. Today one damaged line in any archived change makes the inbox fail, and an unreadable proposal also makes status fail.

## Decisions

- ADR 022: the archive reading is in the storage kernel, the folder listing in the vcs kernel, and each feature calls them.
- ADR 023: the choice of what to list stays in pure functions over the records.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no format changes; the facts come from the event log, which stays the source.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: only storage names `.run` files; show, doctor and inbox ask it.
- ADR 035: unchanged; the server calls the same functions, so it gets the same speed.

## Assumptions

- The brief asks that the facts come from the read model or are not read at all. This plan reads one file of each archived change instead, because the read model holds only the date of an archive and no time for a validator run, and a table for them would cost more than the 0.1 seconds it could save. The time still grows a little with each change: the event files of all 428 total 130 MB.
- An archived folder that the default branch holds has landed, as `osq status` decides today.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED Archived events; MODIFIED Validator failing record.
- `specs/rust-vcs/spec.md`: MODIFIED Repository state reads.
- `specs/rust-show/spec.md`: MODIFIED Status command.
- `specs/rust-inbox/spec.md`: MODIFIED Inbox trees, Landed items.
- `specs/rust-doctor/spec.md`: MODIFIED Doctor validator checks.
- `specs/rust-cli/spec.md`: ADDED Overview commands.

Tasks 1 and 2 share the inbox's `read.rs`, `inbox.rs` and `groups/validator.rs`.
