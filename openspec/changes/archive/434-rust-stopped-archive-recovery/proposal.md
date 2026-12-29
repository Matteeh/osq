---
title: osq finishes an archive that was stopped halfway, and says when a change is stuck
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads:
    - rust-loop
---
## Goal

An archive writes the living specs, runs the verifies and then moves the change.
When osq stops during the verifies, the change keeps `.run/archive-specs.json`, and
every later try refuses because of it. The watcher stops there whenever a landing
installs a new osq build. On 2026-12-29 that stopped 422, and `osq status` said
`running` for two and a half hours while nothing ran.

Archive now puts the living specs back itself and archives the change again. A done
change whose archive failed without a marker is named in `osq show`, `osq status`
and `osq inbox`, with the command to run.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was tried on a throwaway copy on 2026-12-29. Killing osq during an
archive's verify left the change stuck with today's build and archived it on the
next command with the new one. `cargo mutants` missed nothing.

## Non-goals

- Making the watcher wait for an archive before it restarts for a new build. A crash can stop an archive too, so it has to recover anyway, and the cost is one more verify run.
- An archive stopped in the moment between removing its record and committing the moved folder. No verify runs there, and it needs its own design.
- The TypeScript archiver, which already recovers this way.
- The TypeScript dashboard, which does not read the new inbox item.

## Surface

- Added: the needs-you kind `archive-stopped` in `osq inbox --json`, and its line in `osq inbox`.
- Changed: `osq show` and `osq status` give a done change with a failed archive the next step `blocked` with `osq archive <id>` instead of `running`.
- Changed: `osq archive` waits for the change's lock as other commands do, and refuses a change another writer holds.

## Decisions

- ADR 022: each feature reads `.run/archive-tried` itself, since a feature never depends on another.
- ADR 023: no new types beyond what tells the archive's three states apart.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no event or marker format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: `osq-feature-archive` uses the loop kernel, a layer below it, for the change lock.
- ADR 029: the wait for the lock comes from the config's `timeouts`.
- ADR 030: a reaction still runs under the lock delivery holds and takes none itself.
- ADR 031: `osq archive` takes the change's one lock, as section 3 asks of every writer.
- ADR 032: a loop that ends for a new build may stop an archive, and the next loop finishes it.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: unchanged.

## Assumptions

None

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-archive/spec.md`: MODIFIED Archive record, Archive sync; ADDED Archive lock, Archive recovery.
- `specs/rust-show/spec.md`: MODIFIED Show status and next step.
- `specs/rust-inbox/spec.md`: MODIFIED Needs-you order, Inbox JSON; ADDED Archive stopped items.
