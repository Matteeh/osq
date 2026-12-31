---
title: osq can say what runs on each step of the loop
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-config, rust-server]
---
## Goal

A person wants to see which agents, scripts and checks work on a change, and
where. Today that is spread over `osq.toml` and the code, and a setting can be
there without anything running it: the validator, the focused tests and the
mutation command of `osq.toml` do nothing since osq runs in Rust.

One new read operation, `/api/setup`, lists every part of the loop in the order
the work goes: who does it, whether it runs, with which model or command, which
setting changes it and which stops come from it. The dashboard draws it next.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- Changing a setting from the dashboard, and adding steps of your own. Both
  need a decision first.
- Running the validator, the focused tests or the mutation command.
- The dashboard's own screen, which is change 475.

## Surface

- Added: `/api/setup` (read operation)

## Decisions

- ADR 022: the doctor feature already reads the settings; no other feature is needed.
- ADR 023: one small file per stage of the loop.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: nothing is written.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: the operation is offered by the doctor feature, so no server code changes.
- ADR 029: settings come from `load_config`.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: autopilot counts as running only without a blocker.
- ADR 034: `/api/setup` is new and the existing documents keep their form.
- ADR 035: unchanged; no state is read.

## Assumptions

- Commands of `osq.toml` are shown as written. The file is in git, so they hold no secret.
- The names and notes are written here and not in the dashboard, so a step a project adds later can be shown the same way.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/rust-doctor/spec.md`: the `setup` operation.
- `specs/rust-cli/spec.md`: `setup` in the list of served operations.
