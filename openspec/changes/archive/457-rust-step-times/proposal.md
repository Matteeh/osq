---
title: osq knows how long a change waits and how long agents work
depends_on: ["453"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-server, rust-loop]
---
## Goal

A person wants to see where a change loses time. Since osq runs in Rust, it
does not write down when a person approved, it finds no working time for its
own runs, and only git knows when a change landed.

Now approving writes down when it happened and when the plan was last edited.
Agents' working time also comes from the start and exit of their runs, which
fills in the tasks Rust already ran. And one new read operation, `/api/steps`,
gives the dashboard the times of the newest finished changes: planned,
approved, started, built, finished and landed, with every stop in between.

A time nobody wrote down stays empty.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- Bringing back the approval times that were never written.
- The TypeScript commands, and the meaning of `landed` in `/api/graph`.
- Anything in the dashboard. Home already asks for `/api/steps` since 459 and shows its times as soon as the server answers.

## Surface

- Added: `/api/steps` (read operation)
- Added: `planEditedAt` on the `approved` event

## Decisions

- ADR 022: the time readers stay in the storage and vcs kernels; the report feature only joins them.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: the approval time is an event line, not a new marker file; the new field has a camelCase name.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: the operation is offered by the report feature, so no server code changes.
- ADR 029: unchanged.
- ADR 030: a first approval clears no stop, so its event has no targets and no feature reacts to it.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: `/api/steps` is new and the existing documents keep their form. It reads the newest 60 changes, so it stays quick on a long history.
- ADR 035: approvals become events here, which the state database can read; no other marker changes.

## Assumptions

- The brief leaves the read operation to a dashboard change. It is here because Home already waits for it since 459, and it is the only way to see that the times are right.
- The time a plan was last edited is taken from its files. A copy or a checkout of the plan just before approving makes the wait look shorter.
- A change approved again keeps only its newest time in an old TypeScript manifest. When that time is after the first start, it counts as not known.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/rust-core/spec.md`: the `approved` event also records a first approval.
- `specs/rust-storage/spec.md`: approval and working times come from events; the new `read_step_times`.
- `specs/rust-approve/spec.md`: the first approval writes its time.
- `specs/rust-vcs/spec.md`: when each change landed.
- `specs/rust-report/spec.md`: the `steps` operation.
- `specs/rust-cli/spec.md`: `steps` in the list of served operations.

No two tasks share a file.
