---
title: The report fits on one screen and says how the work is going
depends_on: [450]
verify: pnpm verify
land: manual
features:
  reads: [docs, metrics-and-reporting, cli-foundation, spec-lint-and-approve, status-inspection, watcher-and-harness]
---
## Goal

The Report screen draws one bar for every change ever made. On this project it
is 53,000 pixels tall, and nobody can see from it how the work is going.

The new one shows, in about one screen on a computer: the last 30 changes next
to the 30 before them, how many finish each week, why work stopped, which
changes cost the most and which parts change the most. Everything else is one
press away.

The three new pieces that draw numbers are shared, so later screens and the
landing page can use them.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- New numbers from the server. The screen uses only fields both servers send.
- How long a change waits at each step. osq does not record it since approvals moved to Rust; that comes with "Where it hurts".
- `osq report` and `/api/report`.

## Surface

- Changed: the dashboard's `Report` screen
- Removed: its tables about scope sizes, acceptance lines and scope regressions; `osq report` still prints them
- Added: `Figures`, `Bars` and `Columns` in `packages/design`

## Decisions

- ADR 013: the server is not touched.
- ADR 019: Start planning is not touched.
- ADR 020: the logic is in `report-model.ts` and `words.ts`, the screen reads no clock, and its few rules are in one CSS file.
- ADR 034: `/api` stays as it is.
- ADR 036: plain lists and `details`, no chart library, every value as text, one color, and the new pieces are in the gallery.

## Assumptions

- 30 changes is a good group to compare, and eight weeks is enough to look back.
- The tables about scope sizes and scope regressions are not missed in the browser.
- The agent time of the last changes says `not recorded`, because the Rust watcher records it for only some of them. It fills in by itself when it does.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: removes "Delivery report visualization" and adds "Drawn numbers", "Report numbers" and "Report screen".
