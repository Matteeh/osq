---
title: The dashboard's docs page works from the Rust server
depends_on: ["442", "443"]
verify: sh scripts/verify-rust.sh
creates:
  - name: rust-docs
    group: rust
features:
  reads: []
---
## Goal

The docs page is the last page of the dashboard that only the TypeScript
server can fill. After this change the Rust server answers `/api/docs` too, so
every page works from `osq serve`.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30, on top
of 442 and a trial of 443. All 1,888 tests that are no corpus tests passed. The
mutation check missed two mutants in the crate; a test now catches one, and the
other is equivalent, as task 1 says. On this whole repository the document
equals TypeScript's in everything but the code maps, and takes 0.8 seconds
instead of 28.

## Non-goals

- `/api/server`. The dashboard asks for it only when it runs on a server of its own, so it comes with `osq server start` in `rust-server-ui`.
- `/api/system`, which no page loads.
- `osq docs` as a command. It stays with `osq-ts`.
- Code maps from TypeScript's `@scenario` tags.
- New fields or new screens.

## Surface

- Added: `GET /api/docs` on `osq serve`.

## Decisions

- ADR 022: a new feature crate owns the page, because it joins facts of three kernel crates and no feature may use another.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line, and the page shows those same links.
- ADR 025: nothing is written to disk.
- ADR 026: the specs come from the specs kernel's parser.
- ADR 027: unchanged.
- ADR 028: the feature is a unit struct with an operation and no command.
- ADR 029: no new key.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: the server names no feature; the operation reaches it through the registry.
- ADR 035: unchanged; the changes and their times come from the storage kernel's readers.

## Assumptions

- `codeMap` differs from TypeScript on purpose. TypeScript reads `@scenario` tags; Rust reads `Implements:` and `Covers:` tags. In this repository 29 Rust capabilities gain a code map and `traceability` loses its own.
- The page lists 5 recent changes. TypeScript reads that number from `docs.recentChanges`, which this repository does not set.
- A change that is archived but not landed is missing from the list until it lands.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-docs/spec.md`: a new capability.
- `specs/rust-cli/spec.md`: "Feature registry" and "Served operations" name the new feature and its operation.

Both tasks write `crates/features/docs/src/docs/capability.rs` and `mod.rs`: task 2 fills in the code map.
