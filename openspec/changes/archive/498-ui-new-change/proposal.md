---
title: A change can start from the dashboard
depends_on: ["497"]
verify: pnpm verify
features:
  reads: []
---
## Goal

The dashboard shows, approves and lands changes, but a new one starts in a
terminal. A new project therefore opens on an empty page with nothing to press.

Every page now has a `New change` button. It opens a form with a name and the
question what should be different. `Start planning` makes the change, starts the
planner and opens the change's page. Home says so while a project has no
changes.

On 2027-01-02 an empty test project got a finished plan this way in about 20
seconds, with Claude as the planner.

It also fixes a page that stayed empty. When the project changed while a
change's page was being read, the page said `No change is selected` until the
next refresh.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- Picking an item from the queue.
- Files or pictures with the brief.
- The form on the TypeScript server. It says there that osq needs an update.
- Keeping an unsent draft when the browser page is closed.

## Surface

- Added: the page `#/new` and the button `New change` on every page
- Added: a note on Home of a project without changes
- Added: `ButtonLink` in the design system
- Changed: `Refresh` is a plain text button, so the bar has one main button

## Decisions

- ADR 010 and ADR 020: what is sent and when is in `new-client.ts`; the form only draws it.
- ADR 013 and ADR 019: the browser posts to the server with its token, and the planner starts with the tap that exists.
- ADR 034: a server without the route gives a clear message.
- ADR 036: the form uses the shared fields, button and notice. A link that looks like a button is new, because a button may not be a link.

## Assumptions

- One form is enough. A person who wants to change the brief later talks with the planner on the change's page.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: the new change form, its button and the address `#/new`.
