---
title: The state gate sees through split names, and two tests stop failing by chance
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads:
    - rust-inbox
    - rust-show
    - rust-loop
---
## Goal

Three small faults are left from 434 and the runs around it:

- The inbox reads `.run/archive-tried` by building `.run` from two pieces, which gets past the gate that keeps osq's state behind the storage kernel.
- `patch` misses a change of equal size made in the same clock tick as the last index write, because it copies git's index without its time. On 2026-12-29 that failed `patch_that_does_not_fit` in a change it had nothing to do with. The same fault could leave such a change out of a saved patch.
- The loop's pass tests write each record line in two parts, so two lanes can mix their lines. The same day that failed `pass_cuts_stacked_approvals`, which read `002 --cut004 --cut`.

A test that fails by chance halts whichever change is running, so each one is
fixed at its cause.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was tried on a throwaway copy on 2026-12-29. The new `patch` test
fails without the fix on every run and passes with it, the wider gate names the
inbox's file and no other, and `cargo mutants` missed nothing.

## Non-goals

- Finding every way to hide a name from the gate. It finds the file names, which any reader has to write.
- Moving more of the features' state reads behind storage. The accepted numbers stay as they are.
- The TypeScript `patch`, which copies the index the same way.

## Surface

None

## Decisions

- ADR 022: the inbox and show read the record through one storage function.
- ADR 023: one small function copies the index; no new types.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no event or marker format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: section 4's gate gets stricter, and its accepted numbers do not rise.
- ADR 035: one more state read goes through the storage kernel.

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

- `specs/rust-storage/spec.md`: ADDED Failed archive record.
- `specs/rust-linter/spec.md`: MODIFIED State names.
- `specs/rust-vcs/spec.md`: MODIFIED Patch and discard.
