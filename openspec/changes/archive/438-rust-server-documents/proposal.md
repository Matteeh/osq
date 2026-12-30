---
title: The Rust server gives the dashboard one change's page
depends_on: ["437"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The Rust server answers only `/api/inbox` today. The page a person uses most,
one change with its plan, tasks, review and next step, still comes from the
TypeScript server alone. After this change `osq serve` answers
`/api/changes/<id>` with the same document, so the dashboard's change page and
every later screen, action and MCP tool can stand on it.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-29. The
19 fixture documents equal TypeScript's. On 27 real changes of this project, 20
documents were the same; the other seven differ only in the last digit of a
summed cost or in the order of two files with unusual names. Each took about
0.06 seconds. 1,833 of 1,834 tests passed; the one failure named only
tags of 437, whose specs the copy lacked. The mutation check missed nothing.

## Non-goals

- The other documents: `/api/report`, `/api/graph`, `/api/system`, `/api/docs` and `/api/server`. They are the next queue items.
- The review's `notices` and `runsAfter`. No Rust code gives the notices yet, and `runsAfter` belongs to the approve feature. The dashboard works without both, and a queue item brings them before the server gets an Approve action.
- Actions, live updates, and serving the dashboard's own files.
- TypeScript osq.

## Surface

- Added: `osq serve` answers `/p/<project>/api/changes/<id or folder>`, with 404 for an unknown change and 409 for an id that several changes share.
- Changed: `osq show` and `osq status` say `planning (since <time>)` while a planner works on a change, and `running (paused until <time>)` while a usage limit holds it, as TypeScript osq does.

## Decisions

- ADR 022: the show feature owns the document, since it owns the facts; the storage kernel reads the records.
- ADR 023: the document is built from the model `show` already reads.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no format changes; nothing is written.
- ADR 026: the delta and living requirements come from the specs kernel's own parser.
- ADR 027: unchanged.
- ADR 028: `ShowFeature` stays a unit struct and offers its first operation.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: the path, statuses and JSON stay TypeScript's, proved by its own output; the operation is `Read`, and the server crate does not name it. New `.run` reads sit in storage.
- ADR 035: a change's page is work in progress, so it comes from the files on every call.

## Assumptions

- A summed cost may differ from TypeScript's in its last digit, and files of one scope are sorted by bytes. Neither shows on a page.
- `autoSteer` is always null. Rust osq does not steer a change on its own and never writes that record.
- `/api/inbox` needs nothing here; the server has answered it since 421.
- In two cases the next step differs from TypeScript's on purpose, as `osq show` does today: approvals that wait in a circle, and a stopped archive.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED Change document facts, Timestamp text, Pause end.
- `specs/rust-show/spec.md`: ADDED Change operation, Change document, Change document tasks, Change document review; MODIFIED Show status and next step.
- `specs/rust-cli/spec.md`: MODIFIED Served operations.

Tasks 2 and 3 share show's `lib.rs` and `clock.rs`. Tasks 3 and 4 share
`document.rs`, `json.rs`, `digest.rs`, `digest/section.rs` and
`tests/change_document.rs`.
