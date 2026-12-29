---
title: A Rust feature answers a call with JSON, and the inbox is the first to do so
depends_on: ["419"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-storage]
---
## Goal

The Rust server will answer requests by calling features. Today a feature can
only run a command and return text. This change adds the second thing a feature
can offer, an operation: a named call with JSON in and JSON out, and a level
that says who may use it through a server (ADR 034 sections 2 and 3).

The inbox is the first operation. Reading it gives what `osq --json` prints and
changes nothing, so a dashboard that refreshes never marks landed changes as
seen.

This is the half of the queue item `rust-server-core` that needs no server.
Change 420 puts HTTP in front of it.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

All three tasks were built in a throwaway clone on 2026-12-28, on top of 419.
The tests of the three crates passed and clippy was clean.
The mutation check found nothing either, but its parallel jobs shared one build folder,
which was found on 2026-12-29 to hide missed mutants. A task may therefore still meet
one; a new case in its own test file is then the way out, as AGENTS.md says.

## Non-goals

- The server, its settings and its command. That is change 420.
- An operation's mark for MCP. `rust-mcp` adds it, when something reads it.
- Giving existing commands an access level. All stay `Local`, which hides them
  from every server, until `rust-server-actions` offers them.
- Operations for the dashboard's other documents: `rust-server-documents`.

## Surface

None

## Decisions

- ADR 022: a feature still names no other feature and no transport. The new types are plain data in core.
- ADR 023: one new file per concern, `operation.rs` in core and in the loop, and `inbox.rs` in the inbox.
- ADR 024: each public item names its `Implements:`, and each new test its `Covers:`.
- ADR 025: no stored format changes. The operation reads the last-look cursor and never writes it.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: the trait gains the two methods its section 6 left for the server, with defaults, so no feature changes.
- ADR 029: no config key is added.
- ADR 030: an operation that may write delivers new events afterwards, as a command does. One that only reads delivers nothing.
- ADR 031: a write operation's delivery takes the change's lock as a command's does.
- ADR 032: everything stays synchronous; core and the loop gain no dependency.
- ADR 033: unchanged.
- ADR 034: this is section 2 and the levels of section 3. The verb an operation answers to is left out, because every operation with a path so far is a read.
- ADR 035: no feature reaches state in a new way.

## Assumptions

- An operation's document keeps its keys in byte order, as TypeScript's server writes them. `serde_json` does that as long as no crate turns on its `preserve_order` feature.
- Two features should never offer the same operation name. The first one in the registry answers; change 420 tests the whole registry for it.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-core/spec.md`: ADDED Access, Operations, Feature operations, Operation errors.
- `specs/rust-loop/spec.md`: ADDED Operation entry point.
- `specs/rust-inbox/spec.md`: ADDED Inbox operation.

No two tasks share a file.
