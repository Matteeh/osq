---
title: Home says which step of the loop is slow and where work stops
depends_on: [458, 461]
verify: pnpm verify
features:
  reads: [metrics-and-reporting, cli-foundation, rust-report]
---
## Goal

The loop on Home shows where each change is, but not where changes lose time.

Now each step says how long it usually takes and how often work stopped there,
and one line above the loop names the worst of both. On this project it reads:
"The slowest step is Approve: usually 1 h 8 min. Work stops most in Check: 14
times."

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- Advice on what to do about it.
- The time a change waits between its approval and its first task.
- `/api/steps` itself: change 457 adds it to the Rust server.

## Surface

- Changed: the loop on the dashboard's `Home`

## Decisions

- ADR 013: the page only reads; no server code changes.
- ADR 019: Start planning is not touched.
- ADR 020: the logic is in `pace-model.ts`, and only `data.ts` fetches.
- ADR 034: `/api/steps` is a new read operation of the Rust server. The TypeScript server answers 404, and Home then looks as it does today.
- ADR 036: every number is written in words, and the loop in the gallery shows it.

## Assumptions

- The middle change of the last 60 says best what is usual; one that waited a whole night does not move it.
- The numbers may be as old as the last time Home was opened. They hardly move from one change to the next, and the document takes about a second to make.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Where it hurts on the loop" and changes "Loop on the home view", which now asks for the step times last.
