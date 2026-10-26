---
title: osq doctor and the inbox report processes that outlived their run
depends_on: ["349"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-harnesses, rust-storage, rust-doctor, rust-inbox, rust-config]
---
## Goal

A test child that ignored SIGTERM ran from 2026-10-22 to 2026-10-24 at
95% CPU, orphaned under init, and was found only because the machine was
slow. This change makes such a process visible within one stale-lock
interval. Rust `osq doctor` prints a warning line naming each stray, its
age, working folder, command and the `kill` to stop it, and the Rust inbox
shows one card while strays exist. A stray is a process whose working folder
is an osq worktree, a change folder, the project's `target/tmp` or an
`osq-*` temporary folder, that is older than `timeouts.staleLockSeconds`,
and that no live osq run recorded, itself or through an ancestor.

## Verify

`sh scripts/verify-rust.sh` runs every Rust test. It proves:

- reading a fake `/proc`, and its absence;
- the stray rules table and the ancestor walk;
- the line texts and the recorded pids;
- doctor against a real `sleep` child, both as a stray and as a running task's child;
- the inbox card in text and JSON over a fake `/proc`.

## Non-goals

- Killing or reaping strays; doctor names the `kill` command, and the Rust watcher will reap later.
- Processes outside osq worktrees, change folders, `target/tmp` and `osq-*` temporary folders.
- The TypeScript doctor and inbox.
- New run markers: pids osq already records are enough for the ancestor walk.

## Surface

- Added: `[warn] stray-processes:` line in `osq-rs doctor`, printed only when strays exist or `/proc` is missing.
- Added: `stray-processes` needs-you item in `osq-rs inbox` and `osq-rs inbox --json`.

## Decisions

- ADR 022: process reading and the stray rules live in the harnesses kernel, which already owns process handling; recorded pids come from the storage kernel; doctor and inbox each call both and never each other.
- ADR 023: classification and text are pure functions over a `ProcessTable`; only `read_processes` and the storage reader do IO.
- ADR 024: every public item carries `Implements:` and every test `Covers:`; the doctor tests start real, bounded `sleep` children.
- ADR 025: TypeScript has no such check; the Rust texts are new and owe nothing to TypeScript's bytes.
- ADR 026: no spec reading changes.
- ADR 027: no scheduling change.
- ADR 028: `InboxFeature::with_proc_root` is a builder like `with_home`; `DoctorFeature` stays a unit struct and reads `/proc`.
- ADR 029: the stale age and worktree root come from `load_config`; no new key.
- ADR 030: no event is appended or read.

## Assumptions

- Agreed with the human: Rust only. The locations are the worktree root, `osq-*` temporary folders, `target/tmp` and change folders; "belongs to a run" is the ancestor walk over recorded pids. Doctor warns and prints nothing when there is no news; the inbox JSON gains a kind TypeScript lacks.
- Clock ticks per second are 100 (Linux `USER_HZ`), so no `sysconf` call and no new dependency.
- Existing doctor and inbox tests read the real `/proc`. A real stray older than 45 minutes on the machine would add a line to their output, which is the check working.
- This change depends on 349, which also edits `crates/features/doctor/src/`.
- A process another user owns has an unreadable `cwd` and is left out.

## Contract

### Requirement: Stray processes

See `specs/rust-harnesses/spec.md`, `specs/rust-storage/spec.md`,
`specs/rust-doctor/spec.md` and `specs/rust-inbox/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-harnesses/spec.md`: ADDED "Process table", "Stray processes" and "Stray check text".
- `specs/rust-storage/spec.md`: ADDED "Recorded osq pids".
- `specs/rust-doctor/spec.md`: ADDED "Doctor stray processes".
- `specs/rust-inbox/spec.md`: ADDED "Stray processes item".
- No file is shared between tasks. Tasks 3 and 4 depend on tasks 1 and 2.
