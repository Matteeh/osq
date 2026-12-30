---
title: Home shows what needs you and where every change is in the loop
depends_on: []
verify: pnpm verify
land: manual
try: run osq serve in the project, then pnpm --filter @osq/ui dev in this change's worktree, open the address it prints on a wide and a narrow window, and follow a change from the picture to its page and back
features:
  reads: [status-inspection, cli-foundation, spec-lint-and-approve, metrics-and-reporting, watcher-and-harness, docs]
---
## Goal

Home answers "what needs me now?" at a glance. Today it is three plain lists in
the old look, and nothing in the dashboard shows where a change is on its way
from idea to landed.

Home gets the list of what needs a person first, and beside it one picture: the
loop Idea, Plan, Approve, Build, Check and Land, with every open change on the
step it is at. Changes that wait pile up on their step, so a step that holds the
work up is easy to see. It is the read-only first part of the Loop agreed on
2026-12-30, and the third dashboard screen on the components of ADR 036.

A small part makes the next screens quicker to build: the dashboard can run in
development against a real `osq serve`, with every edit showing at once.

## Verify

`pnpm verify`

It runs the typechecks, the build, every test and lint.

## Non-goals

- "Where it hurts" and "Set up". The first needs numbers the server does not send yet, and the second needs steps osq cannot run yet.
- New fields or routes on a server, and any Rust.
- The header and the navigation, and the words of the needs-you list.
- Ideas on the Idea step. No document holds the queue yet.
- Making `/api/graph` smaller or faster.

## Surface

- Changed: the dashboard's Home, its order and its look, with the loop on it
- Changed: a landed change on Home shows its archive time as `2026-12-30 16:54 UTC`
- Added: `pnpm --filter @osq/ui dev` (package script)
- Added: `OSQ_DEV_SERVER` (environment variable the script reads, by default `http://127.0.0.1:4173`)

## Decisions

- ADR 013: the server accepts what it accepted before. The development server sends only its own page's origin as the server's address, and leaves any other origin for the server to refuse.
- ADR 019: Start planning is not touched; a change the planner works on is drawn on Plan.
- ADR 020: the server derives every state. `loop-model.ts` only places a change's `nextStep` on a step, as `list-model.ts` turns it into words, and the components only draw.
- ADR 034: `/api` stays as it is, so Home works on the TypeScript and the Rust server.
- ADR 036: the picture is `LoopPicture` in `packages/design`, plain HTML and CSS with links, shown in the gallery. The landing page can use it later.

## Assumptions

- The loop is on Home and is not a page of its own, so the navigation does not grow.
- A step is crowded when more than three changes wait there for you.
- A change that waits for another change is drawn on Build, because it is approved and has not been checked.
- The picture arrives after the list. The graph is the slower document, about 2.7 seconds on this repository today, and the list does not wait for it.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Loop picture", "Loop on the home view" and "Dashboard development server"; changes "Dashboard home".

No file is shared by two tasks.
