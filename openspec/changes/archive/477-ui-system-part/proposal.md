---
title: Every part of the system has a page that says what could break
depends_on: ["475"]
verify: pnpm verify
features:
  reads: [rust-docs]
---
## Goal

A press on a part of the System map opens its docs, a list of rules. That does
not answer what a person asks before they change something: what could break if
I touch this?

Each part gets a page of its own. It shows which parts use it, which ones use it
only through another, and what it uses itself, each one press away. It also
shows the work going on there, how often its tasks needed another try and which
scenarios no test names. Its docs are one link further.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint.

## Non-goals

- The server's document of uses, which is change 476. Until it lands, the page says that the server cannot tell.
- Uses between TypeScript parts. The page says that osq cannot tell.
- The story of a part in steps, and groups of parts written by hand. Both need a decision on where they are written.

## Surface

- Added: the page `#/system/<name>`
- Changed: a part of the System map opens that page instead of its docs

## Decisions

- ADR 013: the links are read from the same address as the other documents.
- ADR 019: unchanged.
- ADR 020: the lists and sentences come from `part-model.ts`; the components only draw them. The page stays in the folder of the system screen.
- ADR 034: a server without `/api/links` is no error.
- ADR 036: links and native `<details>` only. The arrows are decoration; the headings say who uses whom.

## Assumptions

- The links are read once when a page opens. They change only when a crate gets a new dependency.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/web-inspection/spec.md`: the page of a part, its address and its place in the menu.
