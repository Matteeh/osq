---
title: Every dashboard screen sits in one frame that works on a phone and survives a broken screen
depends_on: [445]
verify: pnpm verify
land: manual
try: run osq serve in the project, then pnpm --filter @osq/ui dev in this change's worktree, open the address it prints on a wide and a narrow window, and go through every menu entry
features:
  reads: [status-inspection, cli-foundation, docs, metrics-and-reporting]
---
## Goal

Home, the changes list and the change page have the new look, but the header
around them is the old one. On a phone it wraps over several lines, it does not
say that something needs you, and one error while drawing a screen leaves a
blank page.

Every screen now sits in the shared `AppShell`: a bar with the menu on a wide
window and a menu at the bottom on a phone, with the number of things that need
you on Home. A screen that fails says so in its own place, and the menu and the
other screens keep working. Each later screen is built inside this frame.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- What the Report, Graph and Docs screens show. Only the space around them changes, and the report's wide tables scroll inside their own part.
- A project switcher, search, settings or a sign-in in the bar.
- New fields or routes on a server, and any Rust.
- Returning to the same scroll position with the browser's Back button.
- The landing page.

## Surface

- Changed: the dashboard's header and menu, with the menu at the bottom on a phone
- Changed: the title is `osq` instead of `osq dashboard`, and the browser tab names the open page
- Changed: a change's page marks `Changes` in the menu
- Added: the number of things that need you, on Home in the menu
- Added: `This screen could not be shown`, with the error and `Try again`, instead of a blank page

## Decisions

- ADR 013: the server is not touched, and it answers what it answered before.
- ADR 019: Start planning is not touched.
- ADR 020: which entry, title and documents a route has is in `frame/frame-model.ts`, and the components only draw. The tab title and the scroll to the top are set in `main.tsx`, outside every screen folder.
- ADR 034: `/api` stays as it is, so the frame works on the TypeScript and the Rust server.
- ADR 036: the frame is `AppShell` in `packages/design`, plain HTML and CSS. A menu entry opens a page, so it is a link.

## Assumptions

- The menu keeps its five entries and their order.
- The window scrolls, not a box inside it, so the keyboard and a phone's address bar work as on any page.
- The number on Home counts the list under "Needs you", and shows once the inbox has been read.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "App shell" and "Dashboard frame".

No file is shared by two tasks.
