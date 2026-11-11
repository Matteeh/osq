---
title: Rust osq archive runs the change's verifies and check before it archives
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-harnesses, rust-specs, rust-storage, rust-config, rust-loop, rust-run, rust-sync, watcher-and-harness]
---
## Goal

Rust `osq archive` archives any approved change whose tasks are all done,
without running anything, so a change that went red after its last task
reaches the archive. TypeScript's watcher runs every task's verify, the
proposal's verify and its check on the final tree first. Rust `osq archive`
should run the same commands, record each run as TypeScript does, and on a
red, timed-out or unrunnable command stop, put the living specs back and
leave the change where it is, so the Rust loop can later archive by itself.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The archive feature's new
`archive_verify.rs` and `verify_missing_paths.rs` prove each row of
rust-archive "Archive verify" and "Missing verify paths" on scratch copies
of the fixture with a local `node verify.cjs`, and the existing goldens
prove a green archive still leaves TypeScript's files apart from the verify
records.

## Non-goals

- The validator gate at archive or land.
- The mutation check: the commands get no `OSQ_DIFF`, so `scripts/verify-rust.sh` prints that it did not run it, as it does at land.
- TypeScript's scope recertification audit before the archive's verifies.
- Recording the archive's verify processes for the loop's reaper.
- Archiving from the loop; `rust-archive-on-done` does that.
- TypeScript's watcher and archiver.

## Surface

- Changed: Rust `osq archive` runs each task's `verify`, the proposal's `verify` and its `check` before it moves the change, and writes `.run/logs/<target>-<n>.log` and `verify_ran` events for them.
- Changed: Rust `osq archive` fails with `<folder>: verify of task <id> failed`, `<folder>: change verify failed` or `<folder>: check failed`, and with `... names missing paths: <paths>`, leaving a `verify_red` or `verify_path_missing` regression in the change folder.

## Decisions

- ADR 006: the archive's verify is a gate that blocks; nothing turns it off.
- ADR 007: each command runs through rust-harnesses `run_verify` with the verify role's environment and never sees the model key.
- ADR 022: the archive feature calls the harnesses and loop kernels and no other feature; the excerpt and named-path rules it shares with the run feature are written again in its own crate.
- ADR 023: the commands, the records and the stop are small named functions in a `verify` module the orchestrator calls once.
- ADR 024: new code is tagged `Implements: rust-archive/archive-verify` or `rust-archive/missing-verify-paths`, and each test names its `Covers:` scenario.
- ADR 025: logs, `verify_ran` events, regressed markers and `regressed` events keep TypeScript's format.
- ADR 026: the merge before the verifies is still the specs kernel's `merge_change`.
- ADR 027: no scheduling changes.
- ADR 028: `archive` keeps its command shape and error type.
- ADR 029: no new config key; the timeout and grace are `timeouts.verifyTimeoutSeconds` and `timeouts.harnessKillGracePeriodMs`.
- ADR 030: no reaction; the verifies are a gate inside the archive step.
- ADR 031: the gate lives in the archive feature, not in loop code.
- ADR 032: the commands run synchronously on the caller's thread.

## Assumptions

- Every command runs after the living specs are written, where TypeScript runs the task verifies before them and only the proposal's verify and check after. The order of the commands is TypeScript's. This keeps a failed living-spec write from leaving verify records behind, and every command sees the tree the archive is about to seal.
- TypeScript only logs a stopped archive; the Rust error texts in Surface are new.
- The verifies are not recorded with `run_verify_recorded`: the loop's reaper stops a recorded verify whose change holds no run lock (rust-loop "Stray groups"), and an archive holds none. A verify whose osq dies mid-archive is therefore left to end on its own until a later item gives the archive a lock the reaper knows.
- A stopped archive leaves a regressed marker, so the change reads as regressed until `osq retry` clears it, as after a TypeScript archive stop; this change does not touch retry.
- For a worktree change the commands run in the worktree, after the sync 361 added.
- 383 has landed and no approved change scopes `crates/features/archive/**`.

## Contract

The delta below holds the contract: rust-archive "Archive verify" and
"Missing verify paths" (added), and "Archive parity", "Archive move" and
"Worktree archive" (modified: their scenarios leave the verify records out
of the comparison with TypeScript's goldens).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-archive/spec.md`: ADDED "Archive verify" and "Missing verify paths"; MODIFIED "Archive parity", "Archive move" and "Worktree archive".

Two tasks. Task 2 extends files task 1 creates:
`crates/features/archive/src/verify.rs` and files under
`crates/features/archive/src/verify/`. Both tasks scope them, so the watcher
recertifies task 1 by itself.
