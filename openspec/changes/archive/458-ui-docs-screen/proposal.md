---
title: The docs are easy to search and pleasant to read
depends_on: [454]
verify: pnpm verify
features:
  reads: [docs, cli-foundation]
---
## Goal

The Docs screen lists everything in one long column of links, and shows a
decision as raw Markdown. You cannot search it, and a decision is hard to
read.

The new one starts with a search field that looks through every capability,
requirement and decision. A decision is drawn as a page: headings, lists,
tables and code. A capability shows what it is for, and each requirement opens
to its sentence, its scenarios and the code behind them.

The piece that draws written text is shared, so the planner chat and the
landing page can use it later.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- Links from one decision's text to another.
- Opening a found requirement directly: the result opens its capability's page, which has its own search field.
- `osq docs`, `/api/docs` and the addresses of the pages.

## Surface

- Changed: the dashboard's `Docs` screen
- Added: `Prose` in `packages/design`

## Decisions

- ADR 013: the server is not touched.
- ADR 019: Start planning is not touched.
- ADR 020: the logic is in `docs-model.ts`, the screen has no fetch, timer or listener, and its rules are in one CSS file.
- ADR 034: `/api` stays as it is.
- ADR 036: a native search field, lists, tables and `details`, no Markdown package, and the new piece is in the gallery.

## Assumptions

- osq's decisions use only a small part of Markdown. All 36 were drawn this way with no word lost.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: removes "Docs view" and adds "Written text" and "Docs screen".
