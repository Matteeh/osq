---
title: The planner remembers what you said about a plan
depends_on: ["457"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-server, rust-lint]
---
## Goal

A person can already send a note to the planner of a change that waits for
approval. But each run starts a new planner that has not seen the notes before
it, and nobody can read what it answered.

Now the planner is told the whole conversation, and answers in plain words
when it is done. The change page shows both sides: it asks for
`/api/changes/<change>/talk` since 464.

It also fixes a failure this uncovered: two processes that wrote the same file
at the same moment took each other's temporary file, and one of them died.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- A planner that keeps running between messages. Each message is one run.
- Another planner harness in Rust than pi.
- Talking about a change that is approved, or about an idea that is no change yet.
- The TypeScript planner.

## Surface

- Added: `/api/changes/<change>/talk` (read operation)
- Added: `plan_asked` (event type)

## Decisions

- ADR 022: reading the conversation stays in the storage kernel; the plan feature uses it.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: the note is an event line in the planner's own stream, not a new file.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: the operation is offered by the plan feature, so no server code changes.
- ADR 029: unchanged.
- ADR 030: durable writes keep their promise, now also with two writers. No feature reacts to `plan_asked`.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: autopilot starts planners without a note, so their prompt stays the same.
- ADR 034: `talk` is a new read operation and the existing documents keep their form.
- ADR 035: the conversation is events, which the state database can read.

## Assumptions

- The planner's last text of a run is its answer. A planner that ends with something else shows that instead.
- The whole conversation goes into each prompt. Conversations about one plan are short, so there is no limit.

## Contract

The exact text is in `specs/`.

## Human steps

### After landing

- Name a planner in `osq.toml` to use the conversation in a project, such as `[planner]` with `harness = "pi"` and a `model`. Without one the change page says that no planner is set up.

## Delta

- `specs/rust-core/spec.md`: the `plan_asked` event.
- `specs/rust-storage/spec.md`: durable writes with two writers; the new `read_planner_talk`.
- `specs/rust-plan/spec.md`: what a planner run is told and records; the `talk` operation.
- `specs/rust-cli/spec.md`: `talk` in the list of served operations.

No two tasks share a file.
