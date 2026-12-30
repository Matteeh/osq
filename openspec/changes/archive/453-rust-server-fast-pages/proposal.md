---
title: The dashboard's pages open quickly on a long history
depends_on: ["451"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The report, the graph and the docs answer within half a second on a project
with hundreds of archived changes, because the server no longer reads the same
unchanged files again for each request.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on 2026-12-30 on a copy of this repository, before 452
landed. Clippy and the workspace tests passed there, without the corpus tests
and the link gate, which needs this plan's deltas. Of 67 mutants on the changed
lines 50 were caught, 17 did not build and none was missed.

Measured on an idle machine with 450 changes, in seconds for the first request
and then the next ones. Each document was the same, byte for byte:

| Document | Before | After, first | After, next | Where the time went |
|---|---|---|---|---|
| `/api/graph` | 1.6 | 0.86 | 0.36 | 362 processes, most of them git, and every event file parsed |
| `/api/report` | 1.7 | 1.24 | 0.19 | 177 MB of event files, each parsed up to five times |
| `/api/docs` | 1.0 | 0.86 | 0.27 | every Rust source parsed for its tags |

## Non-goals

- Faster first answers after a start, beyond what falls out of this. The first request still reads everything once.
- One shared read of the event files. The state database of ADR 035 replaces these reads.
- Changes to a document or to `packages/ui`.
- A time limit in a test, which would fail on a busy machine.

## Surface

None

## Decisions

- ADR 003: the graph starts fewer git commands, all of them reads.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands share the readers, so both get faster and answer the same.
- ADR 016: the memo is in a kernel crate, and features reach it only through the kernels' readers.
- ADR 017: only Rust sources are parsed, as before.
- ADR 022: features still read through the storage and linter kernels.
- ADR 023: one small type, and one `static` beside each reader that uses it.
- ADR 024: the link graph has the same nodes and edges.
- ADR 025: no file changes its format, and none is written.
- ADR 026: parsing stays in the specs kernel.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting. The two seconds a file must rest are a property of file clocks, not a preference.
- ADR 030: events are read, and none is added.
- ADR 031: the loop uses the same readers and gets the same facts.
- ADR 032: the memo is a plain `Mutex`, with no async.
- ADR 033: autopilot is not touched.
- ADR 034: nothing that must survive a restart is in memory. The memo is a cache of the files.
- ADR 035: the files stay the truth until the import. The memos go when their readers do.

## Assumptions

- A file system that keeps change times, as every Linux and macOS one does. A program that writes a file cannot set its change time back.
- The memory the values take is small, about 90 MB for the whole server on this repository.
- A value of a file that was deleted stays in memory until the server restarts.

## Contract

The exact text is in the four delta specs.

## Human steps

None

## Delta

- `specs/rust-specs/spec.md`: the memo, and its name in the public API.
- `specs/rust-storage/spec.md`: the readers that remember.
- `specs/rust-linter/spec.md`: the code tags of the link graph.
- `specs/rust-show/spec.md`: the graph's git commands.

No two tasks share a file.
