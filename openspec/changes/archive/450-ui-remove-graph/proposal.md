---
title: The dashboard no longer has the Graph screen
depends_on: [449]
verify: pnpm verify
land: manual
features:
  reads: [docs, metrics-and-reporting, cli-foundation, spec-lint-and-approve, status-inspection, watcher-and-harness]
---
## Goal

The Graph screen did not do its job. On a real project it draws hundreds of
crossing lines, and nobody can read an answer from them. The loop on Home now
shows the work in progress, and a System map made for reading comes later.

The screen, its address and its menu entry go, with about 1,000 lines of code.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- The document `/api/graph`. Home, the changes list and the report read it.
- `osq graph` and the system graph it prints.
- The System map.
- The line about `#/graph` in the README. A human edits that file directly.

## Surface

- Removed: the dashboard's `Graph` screen and its menu entry
- Changed: the old address `#/graph` opens Home

## Decisions

- ADR 013: the server is not touched.
- ADR 019: Start planning is not touched.
- ADR 020: one screen folder goes, and no logic moves.
- ADR 034: `/api` stays as it is, `/api/graph` included.
- ADR 036: nothing in `packages/design` changes.

## Assumptions

- Nobody needs a capability's whole spec text in the browser. Docs shows each capability's purpose, requirements and scenario names.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: removes "Capability archive graph visualization" and "Capability groups in the graph", adds "Capability group in the graph document", and changes "Typed UI data boundary", "Dashboard frame" and "Docs view". "Dashboard frame" starts from the text 449 adds.
