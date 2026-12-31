---
title: Home and the change page speak plainly
verify: pnpm verify
features:
  reads: []
---
## Goal

Home's three lists still show what a terminal shows: `awaiting approval`,
`osq land 40`, `archived 2026-12-30 21:07 UTC`. The change page says `Grey` and
`Amber`, `All 4 gates passed`, and `Done` right after a change was approved,
while its building has only begun. Somebody who has not used osq before does not
know what that asks of them.

Home's lists become the rows of the changes list: the number, the state in the
same words as on every other screen, the title, and one line that says what
happened or what to do. Times read `today 21:07`, in the viewer's own time zone.
The change page says what a notice asks of you, what a tap did, and what landing
will do.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- The words of the CLI, whose output other tools read.
- Actions on Home itself. A press opens the change, which has the buttons.
- A clock that counts while a task runs. The numbers come from the server.

## Surface

- Changed: the rows of Home, and the words on the change page

## Decisions

- ADR 010 and ADR 020: the rows come from `rows-model.ts`; the components only draw them.
- ADR 013 and ADR 019: unchanged. The page reads the same documents and posts the same taps.
- ADR 034: unchanged.
- ADR 036: Home drops its own rows and uses `ChangeRow`, which learns to be text when there is nothing to open. The gallery shows that state.

## Assumptions

- Nobody copies the command from Home. The change page has the button, and `osq` in a terminal still lists the commands.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: Home's rows, the labels, the times, and the words for notices, taps and landing.
