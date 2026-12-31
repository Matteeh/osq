---
title: Every screen says times and costs the way a person does
verify: pnpm verify
features:
  reads: []
---
## Goal

Home says a task has run `for 665s`, while the report says `11 min` for the same
time. The changes list ends its rows with `planning not reported · execution
$1.25 · archived 2026-12-20`, and a change that is `Ready to land` says `not
landed` once more. A person has to work these out before they help.

Every screen says a stretch of time in the words of the report: `42 sec`,
`11 min`, `2 h 5 min`. A row of the changes list gives one cost, `cost $1.30`,
and says `at least` when some of it was never reported. It says when the change
finished as Home does: `finished yesterday 10:07`.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- The words of the CLI, whose output other tools read.
- The split between planning and building cost. The change page and the report have it.

## Surface

- Changed: times on every screen, and the last part of a row in the changes list

## Decisions

- ADR 010 and ADR 020: the words come from the model files; the components only draw them.
- ADR 013, ADR 019, ADR 034 and ADR 036: unchanged. No new part, and the same row.

## Assumptions

- A minute rounded to the nearest is good enough for a running task, as it is in the report. 12 and a half minutes reads `13 min`.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: the times on Home and the change page, and the note of a row in the changes list.
