---
title: The Changes list uses the shared design and shows what each change needs
depends_on: []
verify: pnpm verify
land: manual
try: pnpm build, then osq serve, and open Changes on a wide window and a phone, pick each filter, open a change and go back
features:
  reads: [status-inspection, cli-foundation, spec-lint-and-approve]
---
## Goal

The Changes list is the first dashboard screen on the components of ADR 036.
Today it is a wide table that says only `awaiting approval` or `in progress`,
so a halted change looks like a running one.

It becomes a list of the shared rows, in the words the change page uses
(`Waiting for you`, `Running`, `Halted`, `Ready to land`), with a step per
task, and it opens on the changes that are still open. For that, `/api/graph`
gets three optional fields. Adding them now means the Rust server copies the
right shape once, in `rust-server-documents`.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- The Change page, Home, the header and the navigation.
- Making `/api/graph` fast. It takes about 3.5 seconds on this repository today and about 0.3 more after this change.
- Any Rust.

## Surface

- Changed: the dashboard's Changes view, a filtered list instead of a table
- Added: `taskStates`, `nextStep` and `autoSteer` on each change in `/api/graph` (JSON fields)

## Decisions

- ADR 013: nothing changes in what the server binds or accepts.
- ADR 019: the Start planning button is not touched.
- ADR 020: the server derives every state; the row's words come from `list-model.ts` and `state-model.ts`, and the components only draw.
- ADR 034: `/api` stays the contract the Rust server copies; these fields join it before that work starts.
- ADR 036: the screen uses `ChangeRow` and `Segmented`. `ChangeRow` gains `href`, because opening a page is a link, not a button.

## Assumptions

- The list opens on `Open`. With 412 landed changes, showing all of them first hid the few that need someone.
- The tasks done, the costs and the date stay, in one line under the title. A cost is left out only when nothing ran, so a new change does not say `not reported` twice.
- The date is when osq archived the change, and the row now says `archived`. The old column called it `Landed`.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Open changes in the graph", "Changes list rows" and "Changes list filter"; removes "Changes list".

No file is shared by two tasks.
