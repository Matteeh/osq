---
title: Two Rust tests stop failing by chance on a busy machine
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Two tests race a shell script they start. `stopping_a_recorded_group` sends `TERM`
to a script that ignores it, sometimes before the script has said so, and
`service_start` sometimes reads a record that the script has created and not yet
written. Both fail only on a busy machine, which is where osq runs three changes at
once. Each failure costs a task an attempt, and after the switch to Rust no failed
verify is run a second time.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

Both fixes were tried in a throwaway clone on 2026-12-29. With 0.3 seconds put before
the trap, the test as it is today fails with the error seen on the busy machine, and
the fixed one passes.

## Non-goals

- Longer limits, or running a failed test again.
- The rare failure of `patch_apply.rs`, whose cause is not known.

## Surface

None

## Decisions

- ADR 022: tests stay in the crate they test.
- ADR 023: no file is added.
- ADR 024: both tests keep their `Covers:` lines.
- ADR 025: no format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: the group stop itself does not change, only how its test waits.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: unchanged.

## Assumptions

None

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-harnesses/spec.md`: MODIFIED Process group stop.
- `specs/rust-watch/spec.md`: MODIFIED Background start.
