---
title: A change has one page that says what it needs and what you can do, drawn with the shared design
depends_on: []
verify: pnpm verify
land: manual
try: pnpm build, then osq serve, and open a change that waits for you on a wide window and a phone, open its red notices, press Plan again and close it, then open a halted and a landed change
features:
  reads: [status-inspection, cli-foundation, spec-lint-and-approve, metrics-and-reporting, watcher-and-harness, docs]
---
## Goal

The Change page is the second dashboard screen on the components of ADR 036,
after the Changes list. Today it still has the old colours and its own CSS,
its buttons sit far down the page, and it says some things twice.

It becomes one page in the layout agreed in `docs/designs/change-page.html`:
the change's number, state and title, one block that says what the change
needs now, the details one press away, and a bar with the buttons that stays
at the bottom of the screen. The landing page can later show this same page
as its live demo.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- The header, the navigation, Home and the other screens. They keep their look through "Look of screens not moved yet" until each one moves.
- The landing page and its demo.
- New fields or routes on the server, and any Rust.

## Surface

- Changed: the dashboard's Change page, its order, its look and where its buttons are
- Changed: `Reject` is in a `More actions` menu and opens a panel that asks for the reason
- Changed: `Plan it` and `Plan again` open the hand-off text in a panel

## Decisions

- ADR 013: the page sends the same actions through the same client; nothing changes in what the server binds or accepts.
- ADR 019: Start planning sends the same request; its button moves into the planning panel.
- ADR 020: the server derives every state. The page's words come from `page-model.ts`, `state-model.ts`, `task-model.ts` and `land-model.ts`, and the components only draw.
- ADR 034: `/api` stays as it is, so the Rust server has nothing new to copy.
- ADR 036: the page uses the shared components. `OpenNotice`, `Raw` and `ActionBar` join them, and `TaskList` can carry a note and more under a task.

## Assumptions

- Approve stays disabled until every red notice has been opened, and a line above the button says which ones are left. Amber and grey notices never hold it.
- A flag from the approval digest is listed under `Worth checking` unless a notice with the same id already says it, so nothing from the old digest is lost.
- The reason a task stopped is said in words, with osq's own code after it in brackets.
- The `Tasks` detail starts open only while a change is running, blocked or halted.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Change page in order", "Change page buttons", "Approving on the change page", "Task lines on the change page", "Look of screens not moved yet" and "Shared pieces of a change page"; changes "Change evidence visualization", "Honest dashboard labels", "Dashboard status palette and hierarchy", "Land view", "Change page hand-off" and "Change page while planning"; removes "Change actions", "Approve review view", "Notice block view", "Change page layout" and "Dashboard look", which the added ones replace.

`tests/ui-look.test.tsx` is in both scopes through a glob; only task 1 changes it.
