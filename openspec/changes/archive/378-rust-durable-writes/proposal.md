---
title: Rust appends events and writes markers through one storage helper each
depends_on: [375]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-run, rust-approve, rust-retry, rust-archive, rust-sync, rust-vcs, rust-loop]
---
## Goal

ADR 030's delivery relies on each event line arriving in one write, and on
markers surviving a crash. Today thirteen places in the Rust code open an
event log or record file to append on their own, and only the delivery
cursor uses `write_durable`. This change gives the storage kernel one line
appender, `append_line`, that writes a whole line in one `write` call and
syncs it, moves every append to it, writes every marker through
`write_durable`, and adds a linter gate so a new direct append fails verify.

It runs after 375, which adds the loop's `conflict_found` and `lane_failed`
appends, so those move too.

## Verify

`sh scripts/verify-rust.sh`

It runs every Rust test, including each feature's goldens, which prove the
files each command writes are unchanged byte for byte, the new appender
tests, and the new corpus test that finds no append outside storage, then
cargo-mutants on the changed lines.

## Non-goals

- Changing any event format or marker text.
- TypeScript's writers.
- The running lock `running/<task>.pid`, which keeps its exclusive create; rust-loop-supervise rewrites the running record.
- Rollbacks that put back an earlier file after a failed commit.
- Logs, patches, spec files and `tasks.md` ticks, which are not markers.

## Surface

None

## Decisions

- ADR 030: every event line is appended whole in one `write` and synced, and every marker is replaced with `write_durable`.
- ADR 022: the vcs kernel gains a dependency on the storage kernel for its tree record; both are kernels, and storage depends on no vcs code, so no cycle forms. No feature calls another.
- ADR 023: each writer keeps its own small function and only its last step changes.
- ADR 024: the new public items end with `Implements:` tags and every new test names `Covers:`; changed functions keep their tags.
- ADR 025: every file keeps its bytes.
- ADR 026: no OpenSpec change.
- ADR 027: no scheduling change.
- ADR 028: no feature's commands or results change.
- ADR 029: no config change.
- ADR 031: the loop's appends from 375 move to the appender.
- ADR 032: lanes may append to one file from several threads; the appender keeps their lines whole.

## Assumptions

- 375 writes its two appends in the loop kernel's `pass_input` and `pass` modules, as its plan says; task 8's scope names those folders. If an executor put one elsewhere, the gate in task 9 names the file.
- `sync_data` after each append costs little at osq's event rates; each task writes tens of lines a minute at most.
- Today's writers that ignore a failed append, such as the vcs tree record, keep ignoring it.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED "Line append" and "Marker writes".
- `specs/rust-linter/spec.md`: ADDED "Append calls", "Workspace append calls" and "Appends go through storage".

No two tasks share a file. Tasks 2 to 8 change one crate each and keep its tests unchanged.
