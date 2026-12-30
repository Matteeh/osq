---
title: The System screen shows every part of the software and where to look
depends_on: [458]
verify: pnpm verify
features:
  reads: [docs, traceability, cli-foundation]
---
## Goal

The dashboard shows changes, but not the software they change. To see which
parts there are, you read a long list in Docs, and nothing says which part is
being worked on or goes wrong most.

The new System screen shows every part as a box, by group. You pick one of four
views, and each box says one thing in it: which changes are writing it now,
whether a decision holds for it, how many of its scenarios have no test, and how
many of its tasks needed another try. A press on a box opens its docs page.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- Lines between the parts. A map of them was the Graph screen, and it was removed because it helped nobody.
- Text a person has to keep up to date. The map holds only what osq already knows.
- Parts across more than one project.

## Surface

- Added: the dashboard screen `#/system`, and `System` in the menu

## Decisions

- ADR 013: the page only reads; no server code changes.
- ADR 019: Start planning is not touched.
- ADR 020: the logic is in `system-model.ts`, the screen has no fetch or timer, and its rules are in one CSS file.
- ADR 034: `/api` stays as it is.
- ADR 036: links, a native select field and the shared picker; a marked box also has bold words, so nothing hangs on colour.

## Assumptions

- A test that does not name its scenario may still cover it, so the screen says "no test names" and not "untested".
- With fewer than ten tasks a share says nothing, so such a part is never marked in Trouble.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "System map", and adds its address and menu entry to "Typed UI data boundary" and "Dashboard frame".
