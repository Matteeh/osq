---
title: Rust osq run checks done tasks' files before a spawn with one scope-audit gate
depends_on: ["360"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core, rust-specs, rust-vcs, rust-config, rust-sync, watcher-and-harness, metrics-and-reporting]
---
## Goal

Before a task spawns, osq must know that no done task's files changed
without a known writer. TypeScript has two paths for this, the watcher's
scope audit with automatic recertification and the sync's own
recertification, and in change 326 they stepped on each other. ADR 031
section 8 decides one gate for Rust, from the Loop design brief's Q7.

Rust `osq run` has no such check, and its done markers record only a time,
so there is nothing to check against. This change makes the Rust done
marker record the task's scope as TypeScript's does, then adds the gate:
before every attempt it labels each changed file of each done task with its
writer (a later done task, a manual edit record, or a sync), runs the task's
verify, and recertifies the task once when every writer is known and the
verify passes. An unknown writer or a red verify regresses the task as
TypeScript does, so `osq retry` handles it.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The storage kernel's new
`done_marker_write.rs` proves the marker reads back, the run feature's
`run_outcomes.rs` proves a done task records its scope, and the new
`run_done_audit.rs` proves each writer row, an unknown writer, a red verify,
a clean tree and an active regression.

## Non-goals

- Fixing TypeScript's two paths; a TypeScript queue item does that.
- The archive's checks, and the sync kernel's own recertification, which
  stays as it is.
- Measured file hashes and `file_changed` events as evidence: Rust run
  records neither yet.
- Recording `build_stamp` and `project_commit` in the Rust done marker.

## Surface

- Changed: the Rust done marker `.run/done/<n>` holds frontmatter with `scope_resolver`, `scope_hash`, `exit_code` and `scope_files` above its time.
- Changed: Rust `osq run` can fail with `task <n> of <folder> regressed (scope_regression)` and writes `recertification` events with the writer labels `<task number>`, `manual` and `sync`.

## Decisions

- ADR 008: the `recertifications` table reads the new events' `attribution` as it reads TypeScript's.
- ADR 022: the run feature reads done markers, manual records and scope hashes through rust-storage and the default branch through rust-vcs; it calls no other feature.
- ADR 023: the gate is a module of small named functions, the labelling a pure leaf, called once from `after_lock`.
- ADR 024: the new behaviour is tagged `Implements: rust-run/done-task-audit` and `Implements: rust-storage/done-marker-write`, and each test names its `Covers:` scenario.
- ADR 025: the done marker, the `regressed` marker and both events keep TypeScript's formats, so TypeScript readers and `osq retry` read them.
- ADR 026: no OpenSpec code changes.
- ADR 027: no scheduling changes.
- ADR 028: `run` keeps its command shape and error type.
- ADR 029: the verify timeout and output limits come from the loaded config.
- ADR 030: no reaction; the audit is a gate inside the run step.
- ADR 031: this is section 8's one scope-audit gate.

## Assumptions

- A later done task is credited with a file when its scope covers the file and its own done marker recorded the file's current hash. That is sound because the gate runs before every attempt: an edit between two tasks is caught before the second one starts. TypeScript also reads `file_changed` events and measured hash chains; Rust run records neither.
- A manual edit record counts for every done task whose file it lists, whatever its `kept_at`; a sync counts when the file equals the default branch's version and the change has synced once.
- A Rust done marker without `build_stamp` and `project_commit` reads the same to every TypeScript reader I found (`readDoneMarker` needs only `scope_hash`).
- 357, which is running, scopes `crates/features/run/src/**`, so this change stacks behind 357 and 360 or waits for them.

## Contract

The deltas below hold the contract: rust-storage "Done marker write", and
rust-run "Done task audit" (added) and "Done record" (modified).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED "Done marker write".
- `specs/rust-run/spec.md`: ADDED "Done task audit"; MODIFIED "Done record" (scenario kept).

`crates/features/run/src/feature/run.rs` is shared: task 1 passes the task
file to the done record, and task 2, ordered after it, calls the gate.
