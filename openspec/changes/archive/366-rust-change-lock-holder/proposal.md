---
title: The Rust change lock records its holder, and a busy change makes a command wait or refuse by who holds it
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core]
---
## Goal

ADR 031 section 3 gives each change one writer at a time. Today the loop
kernel's delivery lock on `.run/delivery.lock` only says "taken": a command
that finds a change busy cannot tell a two-second write from a forty-minute
task. This change turns that lock into the one change lock every writer
takes, and makes it say who holds it.

The holder writes a one-line record into the lock file: its kind (`task`,
`verify` or `command`), its pid and since when. The loop and reaction
delivery skip a busy change, as delivery does today. A command waits up to
`timeouts.changeLockWaitSeconds` (30 s by default) behind another command,
and refuses at once behind a running task or verify. The refusal names the
holder, how long it has held the lock and what to do. The lock itself is
the truth; a record left by a dead process never blocks anything.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test. The
config kernel's timeout tests prove the two new keys, and the loop kernel's
change lock and delivery tests prove every holder kind, a free lock, a stale
record, the wait ending both ways, the refusal texts, and delivery
unchanged.

## Non-goals

- Making any feature command take the lock; each command adopts it in its
  own item.
- The loop pass that skips a busy change; the pass skeleton item adds it.
- TypeScript's locks.

## Surface

- Added: `timeouts.changeLockWaitSeconds` (config key, default 30).
- Added: `timeouts.changeLockRetryMs` (config key, default 100).
- Changed: `.run/delivery.lock` holds a one-line JSON holder record while a writer holds it.

## Decisions

- ADR 022: the lock lives in the loop kernel, which every feature may use; no feature depends on another.
- ADR 023: the lock's leaves (record text, age text, refusal text) are pure functions; one orchestrator does the file IO.
- ADR 024: each public item ends its doc with `Implements:` and each test names `Covers:`.
- ADR 025: the lock file keeps its path; the record is new content in a Rust-only file that TypeScript never reads.
- ADR 026: no OpenSpec parsing changes.
- ADR 027: the schedule rule is untouched; a busy change is the loop's skip, not a new state.
- ADR 028: the Feature trait is untouched.
- ADR 029: the wait and the retry interval come from `[timeouts]`, read by the config kernel with typed errors.
- ADR 030: delivery keeps its behaviour: a held lock skips quietly, and only the lock's owner changes.
- ADR 031: this is section 3's lock: first come, first served, a record of the holder, waits by holder kind, and a loop that never waits.

## Assumptions

- The lock file stays `.run/delivery.lock`, so the CLI tests that already skip it in tree comparisons need no change. Renaming it to a general name can come with the first command that adopts it.
- A record that is empty or unreadable while the lock is held counts as a command and is waited on, since a holder may be between taking the lock and writing its record.
- The age is the asker's `since` minus the holder's, so tests fix both times and need no clock.
- The refusal names `osq show <change folder>`; Rust show accepts a full folder name through core's change matching.
- On Windows a held lock may block reading its record; the record then reads as no holder, and the command waits and then refuses with the no-holder text.
- The wait and the retry interval go in `[timeouts]` beside `staleLockSeconds`, since every wait limit lives there; a separate table would add a top-level name for two keys. The retry interval is a config key too, since no number may sit in code.

## Contract

The deltas below hold the contract: rust-loop "Change lock", "Change lock
holder record" and "Change lock refusal" are added and "Delivery lock" is
modified; rust-config "Timeouts and concurrency" gains the two keys.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: MODIFIED "Timeouts and concurrency" (two change lock keys, scenarios kept and extended).
- `specs/rust-loop/spec.md`: ADDED "Change lock", "Change lock holder record", "Change lock refusal"; MODIFIED "Delivery lock" (takes the change lock, scenarios kept).

No file is shared between tasks.
