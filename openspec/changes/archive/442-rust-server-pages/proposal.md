---
title: The Rust server gives the dashboard its report and its list of changes
depends_on: ["438", "440", "441"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The dashboard loads `/api/report`, `/api/graph` and `/api/inbox` together
whenever a page refreshes. The Rust server answers only the inbox, so no page
can refresh from it. After this change it answers all three. With the change
page of 438, that covers every page but the docs page.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30, on top
of the finished 441. All 1,899 tests passed, and every fixture document equals
TypeScript's. The mutation check found two misses in 243 mutants; after a new
scenario and a small rewrite, both files passed with none. On this project's
437 changes and 39 capabilities, all 2,593 edges were the same, and the only
values that differed are the ones "Assumptions" lists. The report took 1.8
seconds and the graph 0.9, where TypeScript took 22 and 4.4.

## Non-goals

- `/api/docs` and `/api/server`. The queue item `rust-server-docs` brings them. The brief named report and system as the first two, but no page of the dashboard loads `/api/system`, while every refresh needs the graph.
- The parts of TypeScript's report that no page shows: `approvalFlags`, `cycle`, `fileChanges`, `mutation`, `queue`, `traceability`, `history.flakyTests`, `history.inboxWait`, and inside `planning` the members `byChange`, `comparison` and `cost.bySource`.
- New lines in the text of `osq report`.
- A smaller graph document. It holds the full text of every capability spec, as today, 3.75 MB for this project.
- TypeScript osq.

## Surface

- Added: `osq serve` answers `/p/<project>/api/report` and `/p/<project>/api/graph`.
- Added: `osq report --json` has the members `durations`, `planning` and `tokens`.

## Decisions

- ADR 022: the report feature owns the report and the show feature the graph; the storage kernel reads the records both sum.
- ADR 023: the graph uses the facts and next step `show` already reads.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no format changes; nothing is written.
- ADR 026: proposals and sidecars are read by the specs kernel's own parser.
- ADR 027: unchanged.
- ADR 028: both features stay unit structs and offer operations.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: paths and JSON stay TypeScript's, proved by its own output; both operations are `Read`, and the server crate names neither.
- ADR 035: both documents come from the files on every call. History moves to the read model when that is needed for speed; the report takes 1.8 seconds here, TypeScript's 22.

## Assumptions

- Four values differ from TypeScript's on purpose. Tokens of one model are summed over a change's tasks, where TypeScript keeps only the last task's. The validator's time is not task time. A change that does not read keeps its node, where TypeScript fails the whole document. An archived change that `main` lacks gets its `osq land` step even when its folder is in the checkout.
- `autoSteer` is always null, as in the change page's document.
- Edges are ordered by bytes. No page depends on their order.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

- Land 440 and 441.

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED Stream activity, Planning sessions, Change times.
- `specs/rust-report/spec.md`: ADDED Report operation, Report usage; MODIFIED Report summary.
- `specs/rust-show/spec.md`: ADDED Graph operation, Graph document, Graph changes, Graph activity; MODIFIED Change operation.
- `specs/rust-cli/spec.md`: MODIFIED Served operations.

Tasks 2 and 3 share `crates/apps/cli/tests/serve_cli.rs`. `fixtures/` holds the
goldens TypeScript printed, the scripts that printed them, and one script for
each new fixture project that writes its files.
