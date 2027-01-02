---
title: A new change can start without a terminal
verify: sh scripts/verify-rust.sh
depends_on: [496]
features:
  reads: [rust-storage]
---
## Goal

A person who uses osq from a phone or a browser can read, approve and land a
change, but cannot start one. They must open a terminal, write a brief file and
run `osq plan <name> --brief <file>`.

This change adds the operation `start_change`, which takes a title and a brief
and writes the same folder that command writes. The server gives it a route, and
AI clients get it as a tool. The dashboard's form comes in the next change.

The server could only run the five taps of a change that exists. It now serves
any operation that writes, with the same token and proof as a tap. Later changes,
such as own steps in Set up, need no new code in the server.

A title with a colon, such as `Gateway: first route`, gave a proposal whose
title does not read. It is now written in quotes, for the command too.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- The form in the dashboard.
- Starting the planner. The tap `plan` of the new change does that.
- Forwarding `plan --brief` from another machine.
- Quoting the title of a queue item.

## Surface

- Added: `GET` and `POST /api/new-change` on `osq serve` and `osq server`
- Added: the MCP tool `start_change`
- Changed: `osq plan <name> --brief <file>` writes a title in quotes when it needs them

## Decisions

- ADR 007: unchanged.
- ADR 017: unchanged.
- ADR 019: a tap may write a new change's folder in the checkout, as the command does.
- ADR 022: the folder is written in the plan feature, and the server only translates.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: no stored format changes.
- ADR 026: the folder is the one the command writes. The quotes are new.
- ADR 027: unchanged.
- ADR 028: the operation uses the `Feature` trait as it is.
- ADR 029: no setting is added.
- ADR 030: no event is added.
- ADR 031: unchanged.
- ADR 032: the call runs on a blocking thread and holds the project's turn.
- ADR 033: unchanged.
- ADR 034: a feature gets its route and tool by listing an operation, as section 2 says. Access `Plan` and `Human` stay behind a person's proof.
- ADR 035: unchanged.

## Assumptions

- A second change with the title of an open one is a mistake, such as a form sent twice, so it is refused. A finished change's title may be used again.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

The deltas are in `specs/`.
